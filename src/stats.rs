//! Container statistics: pure functions over bollard's structures, and the window of samples. No Docker client
//! and no terminal here, so it is all testable. Every field of bollard is an `Option`: a missing one counts as 0.

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::{Duration, Instant};

use bollard::models::{ContainerBlkioStats, ContainerCpuStats, ContainerMemoryStats, ContainerStatsResponse};

use crate::model::{Snapshot, human_size};

/// Samples kept for the sparklines (the window covers `history` × the interval; 60 × 5 s by default is 5 minutes).
pub const WINDOW: usize = 60;

/// CPU percentage between the previous sample (`precpu`) and the current one, where 100 is one whole core.
/// `None` when there is nothing to compare (the first sample has no previous one) or the counters went backwards.
pub fn cpu_percent(cpu: &ContainerCpuStats, precpu: &ContainerCpuStats) -> Option<f64> {
    let total = |s: &ContainerCpuStats| s.cpu_usage.as_ref().and_then(|u| u.total_usage).unwrap_or(0);
    let system = |s: &ContainerCpuStats| s.system_cpu_usage.unwrap_or(0);
    // The first sample comes with an empty previous one: the delta would be the whole uptime of the host.
    if system(precpu) == 0 {
        return None;
    }
    let cpu_delta = total(cpu).checked_sub(total(precpu))?;
    let system_delta = system(cpu).checked_sub(system(precpu)).filter(|d| *d > 0)?;
    // Old daemons do not report `online_cpus`: the per-core list has one entry per core.
    let cpus = cpu
        .online_cpus
        .filter(|n| *n > 0)
        .map(u64::from)
        .or_else(|| cpu.cpu_usage.as_ref().and_then(|u| u.percpu_usage.as_ref()).map(|p| p.len() as u64))
        .filter(|n| *n > 0)
        .unwrap_or(1);
    Some(cpu_delta as f64 / system_delta as f64 * cpus as f64 * 100.0)
}

/// Memory in use and its limit. The page cache is not counted, as `docker stats` does: cgroup v1 reports it in
/// `total_inactive_file` (or `cache` on old kernels) and cgroup v2 in `inactive_file`.
pub fn memory(memory: &ContainerMemoryStats) -> (u64, Option<u64>) {
    let usage = memory.usage.unwrap_or(0);
    let cache = memory
        .stats
        .as_ref()
        .and_then(|s| ["total_inactive_file", "inactive_file", "cache"].iter().find_map(|k| s.get(*k)))
        .copied()
        .unwrap_or(0);
    (usage.saturating_sub(cache), memory.limit.filter(|l| *l > 0))
}

/// Bytes received and sent, added up over every interface.
pub fn network(networks: Option<&HashMap<String, bollard::models::ContainerNetworkStats>>) -> (u64, u64) {
    networks
        .into_iter()
        .flat_map(|n| n.values())
        .fold((0, 0), |(rx, tx), n| (rx + n.rx_bytes.unwrap_or(0), tx + n.tx_bytes.unwrap_or(0)))
}

/// Bytes read and written on block devices. v1 spells the operation `Read`, v2 `read`.
pub fn disk(blkio: Option<&ContainerBlkioStats>) -> (u64, u64) {
    let entries = blkio.and_then(|b| b.io_service_bytes_recursive.as_ref()).into_iter().flatten();
    entries.fold((0, 0), |(read, write), e| {
        let value = e.value.unwrap_or(0);
        match e.op.as_deref().map(str::to_ascii_lowercase).as_deref() {
            Some("read") => (read + value, write),
            Some("write") => (read, write + value),
            _ => (read, write),
        }
    })
}

/// What one answer of the stats stream says.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sample {
    /// `None` on the first sample.
    pub cpu: Option<f64>,
    pub memory: u64,
    pub memory_limit: Option<u64>,
    pub rx: u64,
    pub tx: u64,
    pub read: u64,
    pub write: u64,
}

impl Sample {
    /// A one-shot answer (`stream = false`, `one_shot = true`). The daemon does not always fill `precpu_stats`
    /// then, so the previous answer of the same container supplies the counters the CPU percentage needs. The
    /// first answer has no previous one: its CPU is `None` until the next reading, exactly as with a stream.
    pub fn from_one_shot(r: &ContainerStatsResponse, previous: Option<&ContainerCpuStats>) -> Self {
        Self::with_precpu(r, previous)
    }

    fn with_precpu(r: &ContainerStatsResponse, precpu: Option<&ContainerCpuStats>) -> Self {
        let empty = ContainerCpuStats::default();
        let (memory, memory_limit) = r.memory_stats.as_ref().map_or_default(self::memory);
        let (rx, tx) = network(r.networks.as_ref());
        let (read, write) = disk(r.blkio_stats.as_ref());
        Self {
            cpu: cpu_percent(r.cpu_stats.as_ref().unwrap_or(&empty), precpu.unwrap_or(&empty)),
            memory,
            memory_limit,
            rx,
            tx,
            read,
            write,
        }
    }
}

/// The last samples, `WINDOW` by default (configurable).
#[derive(Debug)]
pub struct History {
    /// Each sample with the instant it arrived, which the rates of network and disk need.
    samples: VecDeque<(Instant, Sample)>,
    window: usize,
}

impl Default for History {
    fn default() -> Self {
        Self::with_window(WINDOW)
    }
}

impl History {
    pub fn with_window(window: usize) -> Self {
        Self { samples: VecDeque::new(), window }
    }

    pub fn push(&mut self, sample: Sample) {
        self.push_at(sample, Instant::now());
    }

    pub fn push_at(&mut self, sample: Sample, at: Instant) {
        if self.samples.len() >= self.window {
            self.samples.pop_front();
        }
        self.samples.push_back((at, sample));
    }

    pub fn last(&self) -> Option<&Sample> {
        self.samples.back().map(|(_, s)| s)
    }

    /// Bytes per second of a counter, one value per sample. The first sample has nothing to compare with: 0.
    fn rate_series(&self, counter: impl Fn(&Sample) -> u64) -> Vec<u64> {
        let mut previous: Option<(Instant, u64)> = None;
        self.samples
            .iter()
            .map(|(at, sample)| {
                let value = counter(sample);
                let rate = previous.map_or(0, |(before, old)| rate(old, value, at.saturating_duration_since(before)));
                previous = Some((*at, value));
                rate
            })
            .collect()
    }

    pub fn rx_series(&self) -> Vec<u64> {
        self.rate_series(|s| s.rx)
    }

    pub fn tx_series(&self) -> Vec<u64> {
        self.rate_series(|s| s.tx)
    }

    pub fn read_series(&self) -> Vec<u64> {
        self.rate_series(|s| s.read)
    }

    pub fn write_series(&self) -> Vec<u64> {
        self.rate_series(|s| s.write)
    }

    /// CPU in tenths of a percent, for a sparkline (they take integers). A missing value is a zero.
    pub fn cpu_series(&self) -> Vec<u64> {
        self.samples.iter().map(|(_, s)| (s.cpu.unwrap_or(0.0).max(0.0) * 10.0).round() as u64).collect()
    }

    pub fn memory_series(&self) -> Vec<u64> {
        self.samples.iter().map(|(_, s)| s.memory).collect()
    }
}

/// Bytes per second between two readings of a cumulative counter. A counter that went backwards (the container was
/// restarted) or no time between the readings gives 0, not a nonsense spike.
pub fn rate(previous: u64, current: u64, elapsed: Duration) -> u64 {
    let secs = elapsed.as_secs_f64();
    match current.checked_sub(previous) {
        Some(delta) if secs > 0.0 => (delta as f64 / secs).round() as u64,
        _ => 0,
    }
}

/// The top of a graph that shares its scale among several series: the highest value, and never 0 (an idle
/// container draws a flat line at the bottom instead of dividing by nothing).
pub fn scale_max(series: &[&[u64]]) -> u64 {
    series.iter().flat_map(|s| s.iter().copied()).max().unwrap_or(0).max(1)
}

/// How often the scheduler looks at which containers are due.
pub const TICK: Duration = Duration::from_millis(500);

/// Queries started in one tick even when few are due: with few containers everything goes out at once, with
/// hundreds the first reading is spread over about one interval instead of hitting the daemon in a single instant.
const MIN_BATCH: usize = 10;

/// Narrowest table (inside its border) that still shows the statistics columns; below it they are hidden.
pub const TABLE_MIN_WIDTH: u16 = 110;

/// The statistics columns of the containers table, after the ordinary ones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stat {
    Cpu,
    Memory,
    Rx,
    Tx,
}

impl Stat {
    pub const ALL: [Stat; 4] = [Stat::Cpu, Stat::Memory, Stat::Rx, Stat::Tx];

    pub fn title_key(self) -> &'static str {
        match self {
            Stat::Cpu => "col-cpu",
            Stat::Memory => "col-memory",
            Stat::Rx => "col-rx",
            Stat::Tx => "col-tx",
        }
    }
}

/// The text of one cell of a running container: the last sample, or `…` while the first one has not arrived.
pub fn cell(history: Option<&History>, stat: Stat) -> String {
    cell_of(history.and_then(History::last), stat)
}

/// The text of a cell for one sample. `None` means the first one has not arrived yet, which is not the same as a
/// sample whose CPU is still unknown (that one shows `-`).
pub fn cell_of(sample: Option<&Sample>, stat: Stat) -> String {
    let Some(sample) = sample else { return "-".to_owned() };
    match stat {
        Stat::Cpu => sample.cpu.map_or_else(|| "-".to_owned(), |cpu| format!("{cpu:.1}%")),
        Stat::Memory => match sample.memory_limit {
            Some(limit) => format!("{} / {}", human_size(sample.memory), human_size(limit)),
            None => human_size(sample.memory),
        },
        Stat::Rx => human_size(sample.rx),
        Stat::Tx => human_size(sample.tx),
    }
}

/// What a column is sorted by: `None` (no data) goes before every number.
fn sort_value(history: Option<&History>, stat: Stat) -> Option<u64> {
    let last = history.and_then(History::last)?;
    match stat {
        Stat::Cpu => last.cpu.map(|cpu| (cpu.max(0.0) * 10.0).round() as u64),
        Stat::Memory => Some(last.memory),
        Stat::Rx => Some(last.rx),
        Stat::Tx => Some(last.tx),
    }
}

/// Orders the ids by a statistic. Stable, so ties keep the order they came in.
pub fn sort_by_stat(
    mut ids: Vec<String>,
    histories: &HashMap<String, History>,
    stat: Stat,
    descending: bool,
) -> Vec<String> {
    // Comparing in place (not reversing afterwards) keeps the ties in their original order also when descending.
    ids.sort_by(|a, b| {
        let (a, b) = (sort_value(histories.get(a), stat), sort_value(histories.get(b), stat));
        if descending { b.cmp(&a) } else { a.cmp(&b) }
    });
    ids
}

/// The running containers among `ids` (the whole table, not only the rows on screen, so that sorting by CPU or
/// memory has data for all of them).
pub fn running_ids(snapshot: &Snapshot, ids: &[String]) -> Vec<String> {
    let running: HashSet<&str> = snapshot.containers.iter().filter(|c| c.running).map(|c| c.id.as_str()).collect();
    ids.iter().filter(|id| running.contains(id.as_str())).cloned().collect()
}

/// Whether a container is due for a new reading: never read, or `interval` has passed since the last one.
pub fn due(now: Instant, last: Option<Instant>, interval: Duration) -> bool {
    last.is_none_or(|last| now.saturating_duration_since(last) >= interval)
}

/// The containers to query now, never more than a share of the table per tick, so the load is spread over the
/// interval. Never-read ones go first (in table order, which puts the visible rows first), then the most overdue.
/// Those with a query still running are skipped.
pub fn due_batch(
    now: Instant,
    last: &HashMap<String, Instant>,
    wanted: &[String],
    in_flight: &HashSet<String>,
    interval: Duration,
) -> Vec<String> {
    let mut due_ids: Vec<(&String, Option<Instant>)> = wanted
        .iter()
        .filter(|id| !in_flight.contains(*id))
        .map(|id| (id, last.get(id).copied()))
        .filter(|(_, at)| due(now, *at, interval))
        .collect();
    // `None` sorts before `Some`, and an older instant before a newer one; the sort is stable.
    due_ids.sort_by_key(|(_, at)| *at);
    let per_tick = (wanted.len() as u128 * TICK.as_millis()).div_ceil(interval.as_millis().max(1)) as usize;
    due_ids.into_iter().take(per_tick.max(MIN_BATCH)).map(|(id, _)| id.clone()).collect()
}

#[cfg(test)]
mod tests {
    use bollard::models::{ContainerBlkioStatEntry, ContainerCpuUsage, ContainerNetworkStats};

    use super::*;

    fn cpu(total: u64, system: u64, online: Option<u32>) -> ContainerCpuStats {
        ContainerCpuStats {
            cpu_usage: Some(ContainerCpuUsage { total_usage: Some(total), ..Default::default() }),
            system_cpu_usage: Some(system),
            online_cpus: online,
            ..Default::default()
        }
    }

    fn mem(usage: u64, limit: u64, stats: &[(&str, u64)]) -> ContainerMemoryStats {
        ContainerMemoryStats {
            usage: Some(usage),
            limit: Some(limit),
            stats: Some(stats.iter().map(|(k, v)| ((*k).to_owned(), *v)).collect()),
            ..Default::default()
        }
    }

    #[test]
    fn cpu_percent_scales_with_the_cores() {
        // The container used 1 of the 4 units the host did in total: one core of four online is 100 %.
        assert_eq!(cpu_percent(&cpu(2_000, 8_000, Some(4)), &cpu(1_000, 4_000, Some(4))), Some(100.0));
        assert_eq!(cpu_percent(&cpu(1_500, 8_000, Some(2)), &cpu(1_000, 4_000, Some(2))), Some(25.0));
    }

    #[test]
    fn cpu_percent_without_a_usable_delta_is_none() {
        let now = cpu(2_000, 8_000, Some(4));
        assert_eq!(cpu_percent(&now, &now), None); // delta of the system is zero
        assert_eq!(cpu_percent(&now, &cpu(0, 0, None)), None); // first sample
        assert_eq!(cpu_percent(&now, &ContainerCpuStats::default()), None);
        assert_eq!(cpu_percent(&cpu(500, 8_000, Some(4)), &cpu(1_000, 4_000, Some(4))), None); // went backwards
        assert_eq!(cpu_percent(&cpu(2_000, 3_000, Some(4)), &cpu(1_000, 4_000, Some(4))), None);
    }

    #[test]
    fn cpu_percent_counts_the_cores_of_old_daemons() {
        let mut now = cpu(2_000, 8_000, None);
        now.cpu_usage.as_mut().unwrap().percpu_usage = Some(vec![1, 1]);
        assert_eq!(cpu_percent(&now, &cpu(1_000, 4_000, None)), Some(50.0));
        assert_eq!(cpu_percent(&cpu(2_000, 8_000, None), &cpu(1_000, 4_000, None)), Some(25.0)); // one core
    }

    #[test]
    fn memory_drops_the_cache_of_cgroup_v1_and_v2() {
        let v1 = mem(1000, 4000, &[("total_inactive_file", 300), ("cache", 500)]);
        assert_eq!(memory(&v1), (700, Some(4000)));
        let v2 = mem(1000, 4000, &[("inactive_file", 200), ("anon", 800)]);
        assert_eq!(memory(&v2), (800, Some(4000)));
        let old_v1 = mem(1000, 4000, &[("cache", 100)]);
        assert_eq!(memory(&old_v1), (900, Some(4000)));
    }

    #[test]
    fn memory_tolerates_missing_fields_and_a_cache_larger_than_the_usage() {
        assert_eq!(memory(&ContainerMemoryStats::default()), (0, None));
        assert_eq!(memory(&mem(100, 0, &[("inactive_file", 500)])), (0, None)); // limit 0 means none
    }

    #[test]
    fn network_and_disk_are_added_up() {
        let iface = |rx, tx| ContainerNetworkStats { rx_bytes: Some(rx), tx_bytes: Some(tx), ..Default::default() };
        let networks = HashMap::from([("eth0".to_owned(), iface(10, 1)), ("eth1".to_owned(), iface(5, 2))]);
        assert_eq!(network(Some(&networks)), (15, 3));
        assert_eq!(network(None), (0, 0));
        let entry =
            |op: &str, value| ContainerBlkioStatEntry { op: Some(op.into()), value: Some(value), ..Default::default() };
        let blkio = ContainerBlkioStats {
            io_service_bytes_recursive: Some(vec![
                entry("Read", 100),
                entry("read", 20),
                entry("Write", 7),
                entry("Total", 127),
            ]),
            ..Default::default()
        };
        assert_eq!(disk(Some(&blkio)), (120, 7));
        assert_eq!(disk(None), (0, 0));
    }

    #[test]
    fn a_rate_is_the_difference_over_the_time() {
        let sec = Duration::from_secs;
        assert_eq!(rate(1_000, 3_000, sec(2)), 1_000);
        assert_eq!(rate(1_000, 1_000, sec(5)), 0); // no traffic
        assert_eq!(rate(5_000, 100, sec(5)), 0); // the counter restarted
        assert_eq!(rate(0, 100, Duration::ZERO), 0); // no time between the readings
        assert_eq!(rate(0, 1, Duration::from_millis(500)), 2);
    }

    #[test]
    fn the_rate_series_starts_at_zero_and_has_one_value_per_sample() {
        let t0 = Instant::now();
        let mut h = History::default();
        assert!(h.rx_series().is_empty());
        let at = |s| t0 + Duration::from_secs(s);
        h.push_at(Sample { rx: 1_000, write: 50, ..Default::default() }, at(0));
        assert_eq!(h.rx_series(), [0]); // a single sample
        h.push_at(Sample { rx: 3_000, tx: 10, write: 150, ..Default::default() }, at(2));
        h.push_at(Sample { rx: 100, tx: 30, write: 150, ..Default::default() }, at(4)); // rx restarted
        assert_eq!(h.rx_series(), [0, 1_000, 0]);
        assert_eq!(h.tx_series(), [0, 5, 10]);
        assert_eq!(h.write_series(), [0, 50, 0]);
        assert_eq!(h.read_series(), [0, 0, 0]);
    }

    #[test]
    fn the_scale_is_shared_and_never_zero() {
        assert_eq!(scale_max(&[&[1, 5, 2], &[9, 0]]), 9);
        assert_eq!(scale_max(&[&[0, 0], &[]]), 1);
        assert_eq!(scale_max(&[]), 1);
    }

    #[test]
    fn a_response_without_fields_gives_an_empty_sample() {
        assert_eq!(Sample::from_one_shot(&ContainerStatsResponse::default(), None), Sample::default());
    }

    #[test]
    fn the_window_keeps_only_the_last_samples() {
        let mut history = History::default();
        for i in 0..WINDOW as u64 + 10 {
            history.push(Sample { cpu: Some(i as f64), memory: i, ..Default::default() });
        }
        assert_eq!(history.memory_series().len(), WINDOW);
        assert_eq!(history.memory_series().first(), Some(&10));
        assert_eq!(history.last().map(|s| s.memory), Some(WINDOW as u64 + 9));
        assert_eq!(history.cpu_series().last(), Some(&((WINDOW as u64 + 9) * 10)));
    }

    fn history(sample: Sample) -> History {
        let mut h = History::with_window(2);
        h.push(sample);
        h
    }

    #[test]
    fn cells_show_an_ellipsis_until_the_first_sample() {
        for stat in Stat::ALL {
            assert_eq!(cell(None, stat), "-"); // waiting for the first sample
            assert_eq!(cell(Some(&History::default()), stat), "-");
        }
        // The first sample has no CPU yet, but the rest is there.
        let first = history(Sample { cpu: None, memory: 1500, ..Default::default() });
        assert_eq!((cell(Some(&first), Stat::Cpu), cell(Some(&first), Stat::Memory)), ("-".into(), "1.5kB".into()));
    }

    #[test]
    fn cells_format_zero_limit_and_absent_limit() {
        let zero = history(Sample { cpu: Some(0.0), ..Default::default() });
        assert_eq!(cell(Some(&zero), Stat::Cpu), "0.0%");
        assert_eq!(cell(Some(&zero), Stat::Memory), "0B");
        assert_eq!((cell(Some(&zero), Stat::Rx), cell(Some(&zero), Stat::Tx)), ("0B".into(), "0B".into()));
        let full = history(Sample {
            cpu: Some(12.345),
            memory: 5_000_000,
            memory_limit: Some(2_000_000_000),
            rx: 1_500,
            tx: 2_000_000,
            ..Default::default()
        });
        assert_eq!(cell(Some(&full), Stat::Cpu), "12.3%");
        assert_eq!(cell(Some(&full), Stat::Memory), "5MB / 2GB");
        assert_eq!((cell(Some(&full), Stat::Rx), cell(Some(&full), Stat::Tx)), ("1.5kB".into(), "2MB".into()));
    }

    #[test]
    fn sorting_by_a_stat_is_numeric_and_puts_missing_data_first() {
        let sample = |cpu, memory| history(Sample { cpu, memory, ..Default::default() });
        let histories = HashMap::from([
            ("a".to_owned(), sample(Some(5.0), 900)),
            ("b".to_owned(), sample(Some(50.0), 100)),
            ("c".to_owned(), sample(None, 1000)),
        ]);
        let ids = || vec!["a".to_owned(), "b".to_owned(), "c".to_owned(), "gone".to_owned()];
        assert_eq!(sort_by_stat(ids(), &histories, Stat::Cpu, false), ["c", "gone", "a", "b"]);
        assert_eq!(sort_by_stat(ids(), &histories, Stat::Cpu, true), ["b", "a", "c", "gone"]);
        assert_eq!(sort_by_stat(ids(), &histories, Stat::Memory, true), ["c", "a", "b", "gone"]);
    }

    fn snapshot(containers: &[(&str, bool)]) -> Snapshot {
        let containers = containers
            .iter()
            .map(|(id, running)| crate::model::Container { id: (*id).into(), running: *running, ..Default::default() })
            .collect();
        Snapshot { containers, ..Default::default() }
    }

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn every_running_container_of_the_table_is_wanted_without_a_limit() {
        let s = snapshot(&[("a", true), ("b", false), ("c", true)]);
        assert_eq!(running_ids(&s, &strings(&["a", "b", "c", "gone"])), ["a", "c"]);
        let many: Vec<(String, bool)> = (0..200).map(|n| (format!("c{n}"), true)).collect();
        let many_ref: Vec<(&str, bool)> = many.iter().map(|(id, r)| (id.as_str(), *r)).collect();
        let ids: Vec<String> = many.iter().map(|(id, _)| id.clone()).collect();
        assert_eq!(running_ids(&snapshot(&many_ref), &ids).len(), 200);
    }

    #[test]
    fn due_when_never_read_or_the_interval_passed() {
        let (t0, interval) = (Instant::now(), Duration::from_secs(5));
        assert!(due(t0, None, interval));
        assert!(!due(t0 + Duration::from_secs(4), Some(t0), interval));
        assert!(due(t0 + Duration::from_secs(5), Some(t0), interval));
        assert!(!due(t0, Some(t0 + Duration::from_secs(1)), interval)); // a clock that went back is not due
    }

    #[test]
    fn the_batch_spreads_the_queries_and_goes_first_to_the_unread() {
        let (t0, interval) = (Instant::now(), Duration::from_secs(5));
        let ids: Vec<String> = (0..200).map(|n| format!("c{n}")).collect();
        let none = HashMap::new();
        let free = HashSet::new();
        // 200 containers, 5 s, ticks of 500 ms: 20 per tick, in table order.
        let first = due_batch(t0, &none, &ids, &free, interval);
        assert_eq!(first.len(), 20);
        assert_eq!(first[0], "c0");
        // Few containers go out at once.
        assert_eq!(due_batch(t0, &none, &ids[..3], &free, interval).len(), 3);
        // Read ones wait for their interval; the unread go before the overdue.
        let last = HashMap::from([("c0".to_owned(), t0), ("c1".to_owned(), t0)]);
        let later = t0 + Duration::from_secs(6);
        assert_eq!(due_batch(later, &last, &ids[..4], &free, interval), ["c2", "c3", "c0", "c1"]);
        assert_eq!(due_batch(t0 + Duration::from_secs(1), &last, &ids[..2], &free, interval), Vec::<String>::new());
        // A query still running is not repeated.
        let busy = HashSet::from(["c2".to_owned()]);
        assert_eq!(due_batch(later, &last, &ids[..4], &busy, interval), ["c3", "c0", "c1"]);
    }

    #[test]
    fn a_one_shot_answer_uses_the_previous_counters_for_the_cpu() {
        let first = |total, system| ContainerStatsResponse {
            cpu_stats: Some(cpu(total, system, Some(4))),
            ..Default::default()
        };
        // The daemon leaves `precpu_stats` empty in one-shot mode: the scheduler carries the previous answer.
        let previous = first(1_000, 4_000);
        let current = first(2_000, 8_000);
        let sample = Sample::from_one_shot(&current, previous.cpu_stats.as_ref());
        assert_eq!(sample.cpu, Some(100.0));
        // The first answer has nothing to compare with.
        assert_eq!(Sample::from_one_shot(&current, None).cpu, None);
        // Any other field still comes from the current answer.
        assert_eq!(Sample::from_one_shot(&current, previous.cpu_stats.as_ref()).memory, 0);
    }

    #[test]
    fn a_stopped_or_removed_container_is_not_wanted_but_a_selection_does_not_matter() {
        let s = snapshot(&[("a", true), ("b", false), ("c", true)]);
        let ids = strings(&["a", "b", "c", "gone"]);
        // The selection is not an input: the same table always gives the same wanted ids.
        assert_eq!(running_ids(&s, &ids), running_ids(&s, &ids));
        assert_eq!(running_ids(&snapshot(&[("b", true), ("d", true)]), &strings(&["b", "c", "d"])), ["b", "d"]);
    }
}
