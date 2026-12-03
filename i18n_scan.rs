//! Finds the language directories (`i18n/<code>/`) and writes the Rust table that embeds them. Shared by `build.rs`
//! and by a test (`src/i18n.rs`), so adding a directory is enough and the scan itself can be tested.

use std::path::Path;

/// The Rust source of the table `&[(code, ftl, meta)]` for every `<dir>/<code>/` that has both files, sorted by code.
/// With `only` set, just those codes (the build without the `all-languages` feature).
pub fn table_source(dir: &Path, only: Option<&[&str]>) -> std::io::Result<String> {
    let mut codes: Vec<String> = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .filter(|e| e.path().join("bitacle-node.ftl").is_file() && e.path().join("meta.toml").is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|code| only.is_none_or(|only| only.contains(&code.as_str())))
        .collect();
    codes.sort();
    let mut out = String::from("&[\n");
    for code in codes {
        let base = dir.join(&code);
        let ftl = base.join("bitacle-node.ftl");
        let meta = base.join("meta.toml");
        out.push_str(&format!(
            "    ({code:?}, include_str!({:?}), include_str!({:?})),\n",
            ftl.display().to_string(),
            meta.display().to_string()
        ));
    }
    out.push_str("]\n");
    Ok(out)
}
