# Texty bitacle-node, čeština.

tab-images = Obrazy
tab-services = Služby
tab-containers = Kontejnery
tab-volumes = Svazky
tab-networks = Sítě

col-tags = ŠTÍTKY
col-size = VELIKOST
col-used-by = POUŽÍVÁ
col-project = PROJEKT
col-service = SLUŽBA
col-running = BĚŽÍ
col-name = NÁZEV
col-image = OBRAZ
col-status = STAV
col-ports = PORTY
col-driver = OVLADAČ
col-scope = ROZSAH
col-containers = KONTEJNERY

title-running =
    { $n ->
        [one] { $n } běžící kontejner
        [few] { $n } běžící kontejnery
       *[other] { $n } běžících kontejnerů
    }
host-local = místní

help-title = Nápověda
help-close = Zavřít
button-accept = Použít
button-cancel = Zrušit
help-context-global = Obecné
help-context-tables = Tabulky
help-context-detail = Panel s detaily a logy
help-context-menus = Nabídky a potvrzení
help-context-mouse = Myš
key-help = nápověda
key-quit = konec
key-quit-ctrl = konec (i při psaní nebo v okně)
key-tabs = karty
key-tab-step = předchozí / další karta
key-back = zpět
key-actions = akce
key-bulk = skupinové akce
key-bulk-example = Skupinové akce ({ $key }): jedna akce pro celou skupinu kontejnerů, např. zastavit všechny kontejnery projektu X.
key-compose = compose
key-rebuild = přestavět
key-prune = nástroje pro úklid
key-shell = shell (nový proces)
key-web = web
key-attach = připojit (hlavní proces)
key-timestamps = časová razítka
key-mouse = myš
key-redraw = překreslit obrazovku
key-move = pohyb
key-move-fast = rychlý pohyb (10 řádků)
key-first-last = první / poslední řádek
key-follow = sledovat
key-jump-images = související obrazy
key-jump-services = související služby
key-jump-containers = související kontejnery
key-jump-volumes = související svazky
key-jump-networks = související sítě
key-sort = řadit
key-unsort = zrušit řazení
key-filter = filtr
key-hide-stopped = skrýt zastavené
key-clear-filter = zrušit filtr
key-view = pohled
key-subview = předchozí / další podpohled
key-subview-direct = podpohled podle čísla
key-subview-to = podpohled: { $prev } > { $next }
key-focus = fokus
key-leave-focus = opustit fokus
key-size = velikost panelu
key-hide-panel = skrýt panel
key-scroll = posun
key-top-bottom = začátek / konec (s fokusem)
key-search = hledat v lozích (s fokusem)
key-next-match = další/předchozí shoda
key-save-logs = uložit logy
key-save-logs-note = Uložení zapíše řádky, které panel drží (ne celou historii), do nového souboru v ~/.local/share/bitacle-node/logs (nebo [logs] dir); nikdy se nic nepřepíše
key-stats-note = Statistiky se čtou každých interval sekund (stats interval a detail_interval, výchozí 5); grafy uchovávají history vzorků, takže pokrývají history x interval sekund
key-menu-move = pohyb v nabídce
key-menu-choose = vybrat
key-menu-confirm = potvrdit označené tlačítko (u destruktivních akcí začíná na Ne)
key-menu-cancel = zrušit (i n); Tab nebo šipky: změna tlačítka
mouse-tab = Klik na kartu: otevře ji
mouse-row = Klik na řádek: vybere ho
mouse-double = Dvojklik na řádek: přejde na něj (Enter)
mouse-wheel = Kolečko: pohyb v tabulce, posun panelu nebo této nápovědy
mouse-header = Klik na název sloupce: seřadí podle něj
mouse-path = Klik na část cesty v nadpisu: vrátí se na ni
mouse-subview = Klik na pohled panelu: zobrazí ho
mouse-border = Tažení okraje panelu: změní jeho velikost
mouse-filter = Klik na filtr: píšete do něj
mouse-search = Klik na lištu hledání nebo šipky: psaní nebo přeskakování mezi shodami
mouse-right = Pravý klik na řádek: nabídka akcí pro něj
mouse-menu = Klik na volbu nabídky nebo Ano / Ne: vybere ji
mouse-help = Klik mimo toto okno nebo na Zavřít: zavře ho
mouse-toggle = { $key } vypne myš, aby šel vybírat text (nebo Shift + tažení)
mouse-off = myš vypnuta ({ $key } ji zapne)
error-line = chyba: { $message }

error-docker-timeout = Docker neodpověděl do { $secs } s
error-connect = připojování k démonu Dockeru
error-list-containers = výpis kontejnerů
error-list-images = výpis obrazů
error-list-volumes = výpis svazků
error-list-networks = výpis sítí
error-read-events = čtení událostí terminálu
error-event-sources = zdroje událostí se zastavily

sub-inspect = Inspekce
sub-logs = Logy
sub-history = Historie
sub-usage = Využití
sub-containers = Kontejnery
sub-config = Konfigurace

detail-empty = Nic není vybráno
detail-loading = Načítání...
detail-none = Není co zobrazit
detail-no-logs = Zatím žádné řádky logu
detail-following = sledování
config-none = Žádné štítky Compose
usage-size = Velikost: { $size }
usage-refs =
    { $n ->
        [one] Používá { $n } kontejner
        [few] Používají { $n } kontejnery
       *[other] Používá { $n } kontejnerů
    }
usage-unavailable = není k dispozici
usage-unknown = Démon využití nehlásí
usage-not-in-use = Nepoužívá se: velikost svazku lze zjistit jen tehdy, když ho používá kontejner

error-inspect = inspekce prvku
error-history = čtení historie obrazu
error-usage = čtení využití disku
error-logs = čtení logů

sub-stats = Statistiky
sub-processes = Procesy
stats-waiting = Čekání na první vzorek...
stats-cpu = CPU { $pct } %
stats-memory = Paměť { $used }
stats-memory-limit = Paměť { $used } / { $limit }
stats-network = Síť  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Disk  čtení { $read }  zápis { $write }
link-connecting = o připojování
link-reconnecting = o opětovné připojení za { $secs } s
error-stats = čtení statistik
error-stopped = Kontejner nemá procesy, protože je zastaven
error-stopped-stats = Kontejner nemá statistiky, protože je zastaven
error-paused = Kontejner je pozastaven: nemá procesy ani statistiky, dokud nebude obnoven
error-gone = Prvek již neexistuje
error-forbidden = Docker požadavek odmítl (přístup odepřen)
error-conflict = Prvek je ve stavu, který to nedovoluje
error-top = výpis procesů

col-memory = PAMĚŤ

action-shell = Shell (nový proces)
action-attach = Připojit (hlavní proces)
action-start = Spustit
action-stop = Zastavit
action-restart = Restartovat
action-pause = Pozastavit
action-unpause = Obnovit
action-web = Otevřít v prohlížeči
action-remove = Odstranit
menu-title = Akce: { $name }
columns-menu-title = Sloupce
columns-menu-hint = Enter zobrazí/skryje, Vlevo/Vpravo šířka, r obnoví výchozí
confirm-title = Potvrzení
alert-title = Upozornění
confirm-yes = Enter: potvrdit
confirm-no = Esc: zrušit
confirm-container-shell = Otevřít shell (NOVÝ proces) v kontejneru { $name }? Pro návrat napište exit.
confirm-container-attach = Připojit se ke vstupu a výstupu hlavního procesu (PID 1) kontejneru { $name }? Běžná služba tam nic nepíše: prázdná obrazovka není chyba.
attach-warning = Ctrl-P Ctrl-Q ho uvolní a nechá běžet. Ctrl-D nebo exit mohou zastavit hlavní proces (i kontejner).
attach-header = { $name } - hlavní proces. Ctrl-P Ctrl-Q pro odchod.
attach-silence = Hlavní proces nic nevypisuje (je to normální). Ctrl-P Ctrl-Q pro odchod.
attach-no-tty = Tento kontejner nemá TTY: výstup může vypadat neformátovaně.
confirm-container-start = Spustit kontejner { $name }?
confirm-container-stop = Zastavit kontejner { $name }?
confirm-container-restart = Restartovat kontejner { $name }?
confirm-container-pause = Pozastavit kontejner { $name }?
confirm-container-unpause = Obnovit kontejner { $name }?
confirm-container-remove = Odstranit kontejner { $name }? Jeho data uvnitř kontejneru se ztratí.
confirm-image-remove = Odstranit obraz { $name }?
confirm-volume-remove = Odstranit svazek { $name }? Jeho data se ztratí.
confirm-network-remove = Odstranit síť { $name }?
impact-container-privileged = Tento kontejner je PRIVILEGOVANÝ: shell v něm má téměř plný přístup k hostiteli.
impact-none = Nic dalšího se nedotkne.
impact-image-used =
    { $n ->
        [one] Používá { $n } kontejner: { $names }
        [few] Používají { $n } kontejnery: { $names }
       *[other] Používá { $n } kontejnerů: { $names }
    }
impact-volume-used =
    { $n ->
        [one] Připojen k { $n } kontejneru: { $names }
        [few] Připojen ke { $n } kontejnerům: { $names }
       *[other] Připojen k { $n } kontejnerům: { $names }
    }
impact-network-used =
    { $n ->
        [one] Připojena k { $n } kontejneru: { $names }
        [few] Připojena ke { $n } kontejnerům: { $names }
       *[other] Připojena k { $n } kontejnerům: { $names }
    }
impact-container-service = Patří ke službě { $service }, která ho může znovu spustit.

filter-active = filtr: { $text }
filter-editing = filtr: { $text }_
filter-hide-stopped = zastavené skryty
error-shell = Nepodařilo se otevřít shell v kontejneru
error-attach = Nepodařilo se připojit ke kontejneru

tools-builder-prune = Cache sestavení: nepoužívaná
tools-builder-prune-all = Cache sestavení: celá
tools-builder-prune-old = Cache sestavení: starší než 24 hodin
tools-image-prune-all = Obrazy bez kontejneru
tools-system-prune-all = Vše nepoužívané (system prune -a)
tools-confirm-builder-prune = Odstranit cache sestavení, kterou nic nepoužívá? (docker builder prune)
tools-confirm-builder-prune-all = Odstranit CELOU cache sestavení? Další sestavení začnou od nuly. (docker builder prune -a)
tools-confirm-builder-prune-old = Odstranit cache sestavení starší než 24 hodin? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Odstranit všechny obrazy, které nepoužívá žádný kontejner, označené i neoznačené? (docker image prune -a)
tools-confirm-system-prune-all = Odstranit VŠECHNY zastavené kontejnery, nepoužívané sítě, nepoužívané obrazy a celou cache sestavení? Svazky zůstanou. (docker system prune -a)
tools-host-local = Na: tento počítač
tools-host-remote = Na: { $host }
tools-size = Místo k uvolnění: alespoň { $size }
tools-size-unknown = Místo k uvolnění není předem známo.
tools-armed = TO NELZE VRÁTIT. Stiskněte ano ještě jednou pro spuštění.
tools-done = Úklid hotov: uvolněno { $size }
tools-failed = Část úklidu selhala: { $errors }

prune-menu-title = Úklid
prune-containers = Zastavené kontejnery
prune-images = Nepoužívané obrazy
prune-volumes = Nepoužívané svazky
prune-networks = Nepoužívané sítě
prune-confirm-containers =
    { $n ->
        [one] Odstranit { $n } zastavený kontejner?
        [few] Odstranit { $n } zastavené kontejnery?
       *[other] Odstranit { $n } zastavených kontejnerů?
    }
prune-confirm-images =
    { $n ->
        [one] Odstranit { $n } nepoužívaný obraz?
        [few] Odstranit { $n } nepoužívané obrazy?
       *[other] Odstranit { $n } nepoužívaných obrazů?
    }
prune-confirm-volumes =
    { $n ->
        [one] Odstranit { $n } nepoužívaný svazek? Jeho data se ztratí.
        [few] Odstranit { $n } nepoužívané svazky? Jejich data se ztratí.
       *[other] Odstranit { $n } nepoužívaných svazků? Jejich data se ztratí.
    }
prune-confirm-networks =
    { $n ->
        [one] Odstranit { $n } nepoužívanou síť?
        [few] Odstranit { $n } nepoužívané sítě?
       *[other] Odstranit { $n } nepoužívaných sítí?
    }
prune-more = ... a dalších { $n }
prune-size = Místo k uvolnění: { $size }
prune-empty-containers = Nejsou žádné zastavené kontejnery k úklidu.
prune-empty-images = Nejsou žádné nepoužívané obrazy k úklidu.
prune-empty-volumes = Nejsou žádné nepoužívané svazky k úklidu.
prune-empty-networks = Nejsou žádné nepoužívané sítě k úklidu.
prune-done =
    { $n ->
        [one] Odstraněn { $n } prvek
        [few] Odstraněny { $n } prvky
       *[other] Odstraněno { $n } prvků
    }
prune-failed =
    { $n ->
        [one] { $n } prvek se nepodařilo odstranit: { $errors }
        [few] { $n } prvky se nepodařilo odstranit: { $errors }
       *[other] { $n } prvků se nepodařilo odstranit: { $errors }
    }

bulk-menu-title = Skupinové akce
bulk-menu-intro = Vyberete skupinu; akce se týká všech jejích kontejnerů.
bulk-more = ... a dalších { $n }
bulk-group-project = Projekt Compose { $name } ({ $n } kontejnerů)
bulk-group-service = Služba Compose { $name } ({ $n } kontejnerů)
bulk-group-visible = Viditelné kontejnery ({ $n })
bulk-stop = Zastavit
bulk-restart = Restartovat
bulk-pause = Pozastavit
bulk-unpause = Obnovit
bulk-remove = Odstranit zastavené
bulk-confirm-stop =
    { $n ->
        [one] Zastavit { $n } kontejner ze skupiny { $group }?
        [few] Zastavit { $n } kontejnery ze skupiny { $group }?
       *[other] Zastavit { $n } kontejnerů ze skupiny { $group }?
    }
bulk-confirm-restart =
    { $n ->
        [one] Restartovat { $n } kontejner ze skupiny { $group }?
        [few] Restartovat { $n } kontejnery ze skupiny { $group }?
       *[other] Restartovat { $n } kontejnerů ze skupiny { $group }?
    }
bulk-confirm-pause =
    { $n ->
        [one] Pozastavit { $n } kontejner ze skupiny { $group }?
        [few] Pozastavit { $n } kontejnery ze skupiny { $group }?
       *[other] Pozastavit { $n } kontejnerů ze skupiny { $group }?
    }
bulk-confirm-unpause =
    { $n ->
        [one] Obnovit { $n } kontejner ze skupiny { $group }?
        [few] Obnovit { $n } kontejnery ze skupiny { $group }?
       *[other] Obnovit { $n } kontejnerů ze skupiny { $group }?
    }
bulk-confirm-remove =
    { $n ->
        [one] Odstranit { $n } zastavený kontejner ze skupiny { $group }?
        [few] Odstranit { $n } zastavené kontejnery ze skupiny { $group }?
       *[other] Odstranit { $n } zastavených kontejnerů ze skupiny { $group }?
    }
bulk-note-none = Není tu nic, na co by se daly použít skupinové akce.
bulk-note-nothing = Žádný kontejner skupiny není ve stavu, na který se tato akce vztahuje.
bulk-done =
    { $n ->
        [one] Provedeno u { $n } kontejneru
        [few] Provedeno u { $n } kontejnerů
       *[other] Provedeno u { $n } kontejnerů
    }
bulk-failed =
    { $n ->
        [one] { $n } kontejner selhal: { $errors }
        [few] { $n } kontejnery selhaly: { $errors }
       *[other] { $n } kontejnerů selhalo: { $errors }
    }

compose-title = Compose
compose-menu-title = Projekt Compose { $project }
compose-up-project = Up: celý projekt
compose-up-service = Up: služba { $name }
compose-rebuild = Přestavět a up: služba { $name }
compose-restart = Restartovat: služba { $name }
compose-down = Down: celý projekt
compose-edit = Upravit soubor Compose
compose-edit-pick-title = Který soubor Compose?
compose-confirm-up-project = Spustit všechny služby projektu { $project }?
compose-confirm-up-service = Spustit službu projektu { $project }?
compose-confirm-rebuild = Přestavět obraz a znovu vytvořit službu projektu { $project }?
compose-confirm-restart = Restartovat službu projektu { $project }?
compose-confirm-down = Zastavit a odstranit kontejnery a sítě projektu { $project }? Svazky a obrazy zůstanou.
compose-recreate = Vytvořit znovu: služba { $name }
compose-down-volumes = Down a smazání svazků: celý projekt
compose-confirm-recreate = Vytvořit znovu kontejner služby projektu { $project } (stejný obraz, bez přestavby)?
compose-confirm-down-volumes = Zastavit a odstranit kontejnery, sítě A SVAZKY projektu { $project }? Data ve svazcích budou nenávratně ztracena.
compose-volumes = Svazky, které budou smazány ({ $n }):
compose-volumes-none = Není znám žádný pojmenovaný svazek používaný projektem; svazky deklarované jen v souboru Compose se také smažou.
compose-command = Příkaz: { $command }
compose-running = běží
compose-exited = návratový kód { $code }
compose-failed = nepodařilo se spustit: { $message }
compose-close = zavře libovolná klávesa
compose-done = Příkaz Compose skončil
compose-exit = Příkaz Compose skončil s návratovým kódem { $code }
compose-note-no-tool = Compose není k dispozici: nelze spustit ani `docker compose`, ani `docker-compose`.
compose-note-no-project = Výběr nemá projekt Compose (nebo službu, na kterou by se dalo působit).
compose-note-no-directory = Adresář projektu není na tomto počítači, takže pro něj nelze spustit Compose.
compose-note-needs-files = Soubor Compose je na druhém počítači, takže tato akce není s démonem na dálku dostupná.
compose-note-remote-plugin = S démonem na dálku lze použít jen plugin `docker compose` (ne `docker-compose`).
compose-note-no-editor = Není definován žádný editor: nastavte $VISUAL nebo $EDITOR.
compose-note-busy = Příkaz Compose stále běží.
edit-not-editable = Nelze upravit { $path }: { $why }

web-none = Žádný publikovaný port TCP k otevření
web-menu-title = Otevřít v prohlížeči
error-open-browser = otevírání prohlížeče
error-config = Neplatný konfigurační soubor { $path }
error-config-read = Konfigurační soubor { $path } nelze přečíst
config-unknown =
    { $n ->
        [one] Neznámá volba v konfiguraci byla ignorována: { $names }
        [few] Neznámé volby v konfiguraci byly ignorovány: { $names }
       *[other] Neznámých voleb v konfiguraci bylo ignorováno: { $names }
    }

custom-confirm = Spustit vlastní příkaz { $name }?
custom-attach-note = Převezme terminál, dokud neskončí.
custom-done = Vlastní příkaz skončil
custom-exit = Vlastní příkaz skončil s návratovým kódem { $code }

cli-help =
    bitacle-node { $version } - terminálové rozhraní pro Docker

    Použití: bitacle-node [volby]

    Volby:
      --config <file>   Přečte tento konfigurační soubor místo výchozího
      --print-config    Vypíše platnou konfiguraci a skončí
      --host <name|url> Démon Dockeru: název ze souboru serverů, nebo URL (jako DOCKER_HOST)
      --hosts <file>    Soubor s pojmenovanými servery (výchozí hosts.toml vedle konfigurace)
      --list-hosts      Vypíše nakonfigurované servery a skončí
      --color [<when>]  Barvy: auto (výchozí: terminál bez NO_COLOR nebo TERM=dumb), always nebo never; --no-color je never
      --logs-dir <dir>  Adresář pro uložené logy (absolutní, bez ..; přebíjí [logs] dir)
      --lang <code>     Jazyk textů (přebíjí konfiguraci a locale)
      --list-languages  Vypíše jazyky (kód, vlastní název, stav) a skončí
      --status <icon|text>  Jak se kreslí STAV kontejneru (přebíjí [ui] status)
      --theme <name>  Barevný motiv: dark (výchozí), light, mono, nord, dracula, gruvbox-dark... všechny v nabídce Y (přebíjí [theme] name)
      --theme-<name> <value>  Jedna barva tématu, např. --theme-accent cyan (název, #RRGGBB nebo reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Sekundy mezi čteními statistik tabulky (1-3600, výchozí 5)
      --stats-detail-interval <s>  Sekundy mezi čteními statistik detailu (1-3600, výchozí 5)
      --stats-table / --no-stats-table  Sleduje sloupce statistik tabulky, nebo ne
      --hide-stopped / --no-hide-stopped  Začne se skrytými zastavenými prvky, nebo ne
      --show-self / --no-show-self  Zobrazí, nebo skryje kontejner, ve kterém běží bitacle-node
      --mouse / --no-mouse  Zachytává myš, nebo ne
      --logs-timestamps / --no-logs-timestamps  Logy začínají časovými razítky, nebo ne
      --logs-tail <n>   Nejprve vyžádané řádky logu (přebíjí [logs] tail)
      --logs-since <t>  Jen logy novější než toto (30s, 10m, 2h, 1d; přebíjí [logs] since)
      --logs-timezone <name>  Časové pásmo časů v logech (název IANA; výchozí: TZ, jinak UTC)
      --logs-timestamp-format <fmt>  Formát strftime časů v logech (výchozí %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Zobrazí nebo skryje řádky stderr v lozích
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  Hledání v lozích rozlišuje velikost písmen, nebo ne
      --stats-history <n>  Vzorky uchovávané pro grafy (2-3600)
      --key <action=key>  Přiřadí akci jinou klávesu, např. --key quit=ctrl+x (opakovatelné)
      --set <key=value>  Libovolná volba konfigurace, např. --set logs.tail=50 (opakovatelné)
      --save / --no-save  Pamatuje si (nebo ne) změny provedené v programu (výchozí: pamatuje si)
      --reset-state     Nejprve smaže soubor zapamatovaných změn
      -h, --help        Zobrazí tuto nápovědu a skončí
      -V, --version     Zobrazí verzi a skončí

    Statistiky se vyžadují po jednom kontejneru, rozložené do intervalu.
    Volba history ([stats] history) je počet vzorků: grafy pokrývají history x interval.
cli-error-value = Neplatná hodnota pro { $option }: { $why }
print-state-file = # soubor stavu (změny provedené v programu): { $path }
state-corrupt = Uložený stav { $path } se ignoruje: { $message }
state-save-failed = Stav se nepodařilo uložit: { $message }
origin-default = výchozí
origin-file = soubor
origin-saved = uloženo
origin-cli = příkazový řádek
cli-error-unknown = Neznámá volba: { $option }
cli-error-missing = Volba { $option } vyžaduje hodnotu
cli-error-lang = Nepodporovaný jazyk { $lang } (použijte jeden z: { $supported })
cli-error-interval = Neplatný počet sekund: { $value } (použijte 1-3600; desetinná čísla jsou povolena)

search-count =
    { $total ->
        [0] Žádné shody
       *[other] { $current }/{ $total }
    }
search-prev = < předchozí
search-next = další >

action-save-logs = Uložit logy
save-logs-done = Logy uloženy do { $path }
save-logs-failed = Logy se nepodařilo uložit: { $message }
save-logs-none = Otevřete logy (d), abyste je mohli uložit
save-logs-no-dir = Žádný datový adresář: nastavte HOME nebo XDG_DATA_HOME
filter-field-all = vše
filter-field-name = název
filter-field-image = obraz
filter-field-status = stav
filter-field-ports = porty
key-filter-field = změnit pole filtru
jump-none = Žádné související { $kind } pro { $name }

help-context-status = Symboly stavu (sloupec STAV; prosté symboly ASCII)
status-help-running = běží (zeleně)
status-help-unhealthy = běží, ale není zdravý (červeně)
status-help-starting = běží, kontrola zdraví začíná (žlutě)
status-help-paused = pozastaven (žlutě)
status-help-restarting = restartuje se (žlutě)
status-help-created = vytvořen, nikdy nespuštěn (šedě)
status-help-exited = ukončen: šedě, je-li kód 0, jinak červeně s kódem (x 137 | 5 min)
status-help-dead = mrtvý (červeně)
status-unit-second = s
status-unit-minute = min
status-unit-hour = h
status-unit-day = d
status-unit-week = t
status-unit-month = měs
status-unit-year = r
status-under-second = <1 s
cli-error-status = Neplatné --status: { $value } (použijte icon nebo text)
cli-error-color = Neplatné --color: { $value } (použijte auto, always nebo never)

error-host-tls = Tato verze bitacle-node nemůže použít TLS (https:// nebo DOCKER_TLS_VERIFY) pro { $host }: použijte ssh:// nebo prosté tcp:// v důvěryhodné síti.
error-host-scheme = Hostitel Dockeru { $host } není podporován: použijte unix://, tcp://, http:// nebo ssh://.
error-unreachable = K démonu Dockeru se nelze připojit: zkontrolujte hostitele, síť, zda běží a, u ssh://, zda se `ssh` přihlásí bez dotazů
error-socket-permission = Chybí oprávnění k použití socketu Dockeru: váš uživatel pravděpodobně není ve skupině docker
error-timeout = Démon Dockeru neodpověděl včas
help-remote-heading = Démon Dockeru na dálku
help-remote-custom = Vlastní příkazy se spouštějí na TOMTO počítači, ne na vzdáleném.
help-remote-compose = Compose: na dálku fungují jen restart a down (soubory jsou na druhém počítači, takže není ani «Upravit soubor Compose»).
custom-remote-note = Spouští se na tomto počítači, ne na démonu na dálku.
compose-remote-target = Na démonu na dálku { $host }

error-hosts = Neplatný soubor serverů { $path }
error-hosts-read = Soubor serverů { $path } nelze přečíst
error-host-unknown = Neznámý server { $name }. K dispozici: { $available }
hosts-unknown = V souboru serverů byl ignorován neznámý klíč: { $key }
hosts-permissions = Příliš volná oprávnění k { $path } (režim { $mode })
print-hosts-file = # soubor serverů: { $path }
print-host = # server: { $name } { $url }

key-settings = upravit servery / nastavení
key-theme = barevný motiv
key-hosts = připojit k jinému serveru
key-menu = nabídka
settings-menu-title = Úpravy
settings-edit-hosts = Upravit servery (hosts.toml)
settings-edit-config = Upravit konfiguraci (config.toml)
settings-language = Jazyk
settings-theme = Motiv
language-menu-title = Jazyk
theme-menu-title = Barevný motiv
hosts-menu-title = Servery
main-menu-title = Nabídka
language-saved = Jazyk uložen; změní se po restartu bitacle-node.
settings-invalid-title = Soubor není platný
settings-edit-again = Upravit znovu
settings-discard = Zahodit moje změny
settings-hosts-applied = Servery znovu načteny: { $n ->
    [one] { $n } server
    [few] { $n } servery
   *[other] { $n } serverů
}.
settings-hosts-restart = Používaný server se změnil: restartujte bitacle-node, abyste se k němu připojili.
settings-config-applied = Konfigurace znovu načtena.
settings-config-restart = Načtení hotovo; jazyk se změní až po restartu bitacle-node.
settings-failed = Editor se nepodařilo otevřít: { $message }
template-hosts =
    # Pojmenované servery Dockeru: používají se s --host NÁZEV.
    # Tento soubor je soukromý (režim 600). Nikdy nedávejte heslo do URL.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Produkce"
    #
    # [hosts.lab]
    # url = "tcp://192.168.1.20:2376"
    # tls_verify = true
    # cert_path = "/home/me/.docker/lab"
    #
    # [hosts.local]
    # url = "unix:///var/run/docker.sock"
    #
    # [hosts.lan]
    # url = "tcp://192.168.1.20:2375"
    #
    # [hosts.web]
    # url = "http://docker.example.com:2375"
    #
    # [hosts.secure]
    # url = "https://docker.example.com:2376"
    # tls_verify = true
    # cert_path = "/home/me/.docker/secure"
    #
    # [hosts.jump]
    # url = "ssh://me@docker.example.com"
template-config =
    # Konfigurace bitacle-node. Každý řádek je nepovinný; hodnotu zde přebíjí příkazový řádek.
    #
    # language = "cs"
    # hide_stopped = false
    # show_self = false
    # mouse = true
    # color = "auto"   # auto, always nebo never
    #
    # [logs]
    # timestamps = false
    # tail = 200
    #
    # [stats]
    # interval = "5s"
    # detail_interval = "5s"
    #
    # [ui]
    # status = "icon"
    #
    # [keys]
    # quit = "q"
settings-no-path = Pro tento soubor není místo: nastavte $HOME nebo $XDG_CONFIG_HOME.

# Nabídka prvku (klávesa x, pravý klik)
action-compose = Compose...
action-bulk = Skupinové akce...
action-tools = Nástroje...
action-jump = Zobrazit související: { $kind }
action-copy-id = Kopírovat ID
action-copy-name = Kopírovat název
action-copy-image = Kopírovat obraz (repo:tag)
action-filter-by = Filtrovat podle { $value }
menu-empty = Žádné akce pro tento prvek
copied = Zkopírováno do schránky (vyžaduje podporu OSC 52 v terminálu)

action-alias = Upravit štítek
alias-editing = Štítek: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = změnit štítek prvku
key-columns = zobrazit, skrýt a změnit velikost sloupců
enter-no-containers = Tento prvek nepoužívá žádný kontejner
enter-no-volumes = Tento kontejner nemá žádné svazky

help-state-on = zap.
help-state-off = vyp.
key-settings-where = Nastavení: klávesa úprav nahoře ({ $key }) otevře konfiguraci a servery; tam lze klávesy přiřadit jinak.
history-size = VELIKOST
history-command = PŘÍKAZ
sub-project-logs = Logy projektu
processes-container = KONTEJNER
key-stderr = zobrazit/skrýt řádky stderr
key-search-case = hledání: rozlišovat velikost písmen ano/ne
key-scroll-horizontal = posun do stran
logs-format-invalid = Neplatný formát časové značky { $format }; použije se výchozí
