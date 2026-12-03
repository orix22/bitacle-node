# A bitacle-node szövegei, magyar.

tab-images = Képek
tab-services = Szolgáltatások
tab-containers = Konténerek
tab-volumes = Kötetek
tab-networks = Hálózatok

col-tags = CÍMKÉK
col-size = MÉRET
col-used-by = HASZNÁLJA
col-project = PROJEKT
col-service = SZOLGÁLTATÁS
col-running = FUT
col-name = NÉV
col-image = KÉP
col-status = ÁLLAPOT
col-ports = PORTOK
col-driver = ILLESZTŐ
col-scope = HATÓKÖR
col-containers = KONTÉNEREK

title-running =
    { $n ->
        [one] { $n } futó konténer
       *[other] { $n } futó konténer
    }
host-local = helyi

help-title = Súgó
help-close = Bezár
button-accept = Alkalmaz
button-cancel = Mégse
help-context-global = Általános
help-context-tables = Táblázatok
help-context-detail = Részletek panel és naplók
help-context-menus = Menük és megerősítések
help-context-mouse = Egér
key-help = súgó
key-quit = kilépés
key-quit-ctrl = kilépés (gépelés közben vagy felugró ablakban is)
key-tabs = fülek
key-tab-step = előző / következő lap
key-back = vissza
key-actions = műveletek
key-bulk = csoportos műveletek
key-bulk-example = Csoportos műveletek ({ $key }): egy művelet alkalmazása konténerek egész csoportjára, pl. az X projekt összes konténerének leállítása.
key-compose = compose
key-rebuild = újraépítés
key-prune = tisztítóeszközök
key-shell = shell (új folyamat)
key-web = web
key-attach = csatlakozás (fő folyamat)
key-timestamps = időbélyegek
key-mouse = egér
key-redraw = képernyő újrarajzolása
key-move = mozgás
key-move-fast = gyors mozgás (10 sor)
key-first-last = első / utolsó sor
key-follow = követés
key-jump-images = kapcsolódó képek
key-jump-services = kapcsolódó szolgáltatások
key-jump-containers = kapcsolódó konténerek
key-jump-volumes = kapcsolódó kötetek
key-jump-networks = kapcsolódó hálózatok
key-sort = rendezés
key-unsort = rendezés törlése
key-filter = szűrés
key-hide-stopped = leállítottak elrejtése
key-clear-filter = szűrő eltávolítása
key-view = nézet
key-subview = előző / következő alnézet
key-subview-direct = alnézet szám szerint
key-subview-to = alnézet: { $prev } > { $next }
key-focus = fókusz
key-leave-focus = kilépés a fókuszból
key-size = panelméret
key-hide-panel = panel elrejtése
key-scroll = görgetés
key-top-bottom = teteje / alja (fókusszal)
key-search = keresés a naplókban (fókusszal)
key-next-match = következő/előző találat
key-save-logs = naplók mentése
key-save-logs-note = A mentés a panelben lévő sorokat (nem a teljes előzményt) egy új fájlba írja a ~/.local/share/bitacle-node/logs könyvtárban (vagy a [logs] dir helyén); semmi sem íródik felül
key-stats-note = A statisztikák minden interval másodpercben frissülnek (stats interval és detail_interval, alapértelmezés 5); a sparkline grafikonok history mintát őriznek, így history x interval másodpercet fednek le
key-menu-move = mozgás a menüben
key-menu-choose = kiválasztás
key-menu-confirm = a fókuszált gomb megerősítése (a romboló művelet a Nem gombon indul)
key-menu-cancel = mégse (n is); Tab vagy nyilak: gombváltás
mouse-tab = Kattintás egy fülre: megnyitja
mouse-row = Kattintás egy sorra: kijelöli
mouse-double = Dupla kattintás egy sorra: követi (Enter)
mouse-wheel = Görgő: mozgás a táblázatban, a panel vagy ez a súgó görgetése
mouse-header = Kattintás egy oszlopfejlécre: rendezés eszerint
mouse-path = Kattintás a cím útvonalának egy részére: visszatérés oda
mouse-subview = Kattintás a panel egy nézetére: megjeleníti
mouse-border = A panel szélének húzása: átméretezi
mouse-filter = Kattintás a szűrőre: gépelés bele
mouse-search = Kattintás a keresősávra vagy a nyilaira: gépelés vagy lépkedés a találatok között
mouse-right = Jobb kattintás egy sorra: műveleti menü hozzá
mouse-menu = Kattintás egy menüpontra vagy az Igen / Nem gombra: kiválasztja
mouse-help = Kattintás az ablakon kívül vagy a Bezár gombra: bezárja
mouse-toggle = az { $key } kikapcsolja az egeret a szöveg kijelöléséhez (vagy Shift + húzás)
mouse-off = egér ki (az { $key } bekapcsolja)
error-line = hiba: { $message }

error-docker-timeout = A Docker nem válaszolt { $secs } mp alatt
error-connect = csatlakozás a Docker démonhoz
error-list-containers = konténerek listázása
error-list-images = képek listázása
error-list-volumes = kötetek listázása
error-list-networks = hálózatok listázása
error-read-events = a terminál eseményeinek olvasása
error-event-sources = az eseményforrások leálltak

sub-inspect = Vizsgálat
sub-logs = Naplók
sub-history = Előzmények
sub-usage = Használat
sub-containers = Konténerek
sub-config = Konfiguráció

detail-empty = Nincs kijelölve semmi
detail-loading = Betöltés...
detail-none = Nincs mit megjeleníteni
detail-no-logs = Még nincsenek naplósorok
detail-following = követés
config-none = Nincsenek Compose címkék
usage-size = Méret: { $size }
usage-refs =
    { $n ->
        [one] { $n } konténer használja
       *[other] { $n } konténer használja
    }
usage-unavailable = nem érhető el
usage-unknown = A démon nem jelent használatot
usage-not-in-use = Nincs használatban: egy kötet mérete csak akkor olvasható, ha egy konténer használja

error-inspect = az elem vizsgálata
error-history = a kép előzményeinek olvasása
error-usage = a lemezhasználat olvasása
error-logs = a naplók olvasása

sub-stats = Statisztika
sub-processes = Folyamatok
stats-waiting = Várakozás az első mintára...
stats-cpu = CPU { $pct } %
stats-memory = Memória { $used }
stats-memory-limit = Memória { $used } / { $limit }
stats-network = Hálózat  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Lemez  olvasás { $read }  írás { $write }
link-connecting = o csatlakozás
link-reconnecting = o újracsatlakozás { $secs } mp múlva
error-stats = a statisztikák olvasása
error-stopped = A konténernek nincsenek folyamatai, mert le van állítva
error-stopped-stats = A konténernek nincsenek statisztikái, mert le van állítva
error-paused = A konténer szüneteltetve van: a folytatásig nincsenek folyamatai és statisztikái
error-gone = Az elem már nem létezik
error-forbidden = A Docker elutasította a kérést (hozzáférés megtagadva)
error-conflict = Az elem olyan állapotban van, amely ezt nem engedi
error-top = a folyamatok listázása

col-memory = MEMÓRIA

action-shell = Shell (új folyamat)
action-attach = Csatlakozás (fő folyamat)
action-start = Indítás
action-stop = Leállítás
action-restart = Újraindítás
action-pause = Szüneteltetés
action-unpause = Folytatás
action-web = Megnyitás böngészőben
action-remove = Eltávolítás
menu-title = Műveletek: { $name }
columns-menu-title = Oszlopok
columns-menu-hint = Enter mutat/elrejt, Balra/Jobbra szélesség, r visszaállít
confirm-title = Megerősítés
alert-title = Értesítés
confirm-yes = Enter: megerősít
confirm-no = Esc: mégse
confirm-container-shell = Megnyitsz egy shellt (ÚJ folyamat) a(z) { $name } konténerben? Az exit beírásával térhetsz vissza.
confirm-container-attach = Csatlakozol a(z) { $name } konténer fő folyamatának (PID 1) bemenetéhez és kimenetéhez? Egy átlagos szolgáltatás nem ír oda semmit: az üres képernyő nem hiba.
attach-warning = A Ctrl-P Ctrl-Q elengedi, és futva hagyja. A Ctrl-D vagy az exit leállíthatja a fő folyamatot (és a konténert).
attach-header = { $name } - fő folyamat. Kilépés: Ctrl-P Ctrl-Q.
attach-silence = A fő folyamat nem ad ki semmit (ez normális). Kilépés: Ctrl-P Ctrl-Q.
attach-no-tty = Ennek a konténernek nincs TTY-ja: a kimenet formázatlannak tűnhet.
confirm-container-start = Elindítod a(z) { $name } konténert?
confirm-container-stop = Leállítod a(z) { $name } konténert?
confirm-container-restart = Újraindítod a(z) { $name } konténert?
confirm-container-pause = Szünetelteted a(z) { $name } konténert?
confirm-container-unpause = Folytatod a(z) { $name } konténert?
confirm-container-remove = Eltávolítod a(z) { $name } konténert? A konténerben lévő adatai elvesznek.
confirm-image-remove = Eltávolítod a(z) { $name } képet?
confirm-volume-remove = Eltávolítod a(z) { $name } kötetet? Az adatai elvesznek.
confirm-network-remove = Eltávolítod a(z) { $name } hálózatot?
impact-container-privileged = Ez a konténer JOGOSULTSÁGOS: az abban lévő shell szinte teljes hozzáférést kap a gazdagéphez.
impact-none = Semmi más nem érintett.
impact-image-used =
    { $n ->
        [one] { $n } konténer használja: { $names }
       *[other] { $n } konténer használja: { $names }
    }
impact-volume-used =
    { $n ->
        [one] { $n } konténer csatolta: { $names }
       *[other] { $n } konténer csatolta: { $names }
    }
impact-network-used =
    { $n ->
        [one] { $n } konténerhez csatlakozik: { $names }
       *[other] { $n } konténerhez csatlakozik: { $names }
    }
impact-container-service = A(z) { $service } szolgáltatáshoz tartozik, amely újra elindíthatja.

filter-active = szűrő: { $text }
filter-editing = szűrő: { $text }_
filter-hide-stopped = leállítottak elrejtve
error-shell = Nem sikerült shellt nyitni a konténerben
error-attach = Nem sikerült csatlakozni a konténerhez

tools-builder-prune = Build gyorsítótár: nem használt
tools-builder-prune-all = Build gyorsítótár: összes
tools-builder-prune-old = Build gyorsítótár: 24 óránál régebbi
tools-image-prune-all = Konténer nélküli képek
tools-system-prune-all = Minden nem használt (system prune -a)
tools-confirm-builder-prune = Eltávolítod azt a build gyorsítótárat, amelyet semmi sem használ? (docker builder prune)
tools-confirm-builder-prune-all = Eltávolítod AZ ÖSSZES build gyorsítótárat? A következő buildek elölről indulnak. (docker builder prune -a)
tools-confirm-builder-prune-old = Eltávolítod a 24 óránál régebbi build gyorsítótárat? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Eltávolítod az összes olyan képet, amelyet egy konténer sem használ, címkézettet és címkézetlent is? (docker image prune -a)
tools-confirm-system-prune-all = Eltávolítod AZ ÖSSZES leállított konténert, nem használt hálózatot, nem használt képet és a teljes build gyorsítótárat? A kötetek megmaradnak. (docker system prune -a)
tools-host-local = Ezen: ez a gép
tools-host-remote = Ezen: { $host }
tools-size = Felszabadítandó hely: legalább { $size }
tools-size-unknown = A felszabadítandó hely nem ismert előre.
tools-armed = EZ NEM VONHATÓ VISSZA. A futtatáshoz nyomd meg újra az igent.
tools-done = A tisztítás kész: { $size } felszabadítva
tools-failed = A tisztítás egy része nem sikerült: { $errors }

prune-menu-title = Tisztítás
prune-containers = Leállított konténerek
prune-images = Nem használt képek
prune-volumes = Nem használt kötetek
prune-networks = Nem használt hálózatok
prune-confirm-containers =
    { $n ->
        [one] Eltávolítasz { $n } leállított konténert?
       *[other] Eltávolítasz { $n } leállított konténert?
    }
prune-confirm-images =
    { $n ->
        [one] Eltávolítasz { $n } nem használt képet?
       *[other] Eltávolítasz { $n } nem használt képet?
    }
prune-confirm-volumes =
    { $n ->
        [one] Eltávolítasz { $n } nem használt kötetet? Az adatai elvesznek.
       *[other] Eltávolítasz { $n } nem használt kötetet? Az adataik elvesznek.
    }
prune-confirm-networks =
    { $n ->
        [one] Eltávolítasz { $n } nem használt hálózatot?
       *[other] Eltávolítasz { $n } nem használt hálózatot?
    }
prune-more = ... és még { $n }
prune-size = Felszabadítandó hely: { $size }
prune-empty-containers = Nincs megtisztítandó leállított konténer.
prune-empty-images = Nincs megtisztítandó nem használt kép.
prune-empty-volumes = Nincs megtisztítandó nem használt kötet.
prune-empty-networks = Nincs megtisztítandó nem használt hálózat.
prune-done =
    { $n ->
        [one] { $n } elem eltávolítva
       *[other] { $n } elem eltávolítva
    }
prune-failed =
    { $n ->
        [one] { $n } elemet nem sikerült eltávolítani: { $errors }
       *[other] { $n } elemet nem sikerült eltávolítani: { $errors }
    }

bulk-menu-title = Csoportos műveletek
bulk-menu-intro = Kiválasztasz egy csoportot; a művelet annak minden konténerét érinti.
bulk-more = ... és még { $n }
bulk-group-project = Compose projekt: { $name } ({ $n } konténer)
bulk-group-service = Compose szolgáltatás: { $name } ({ $n } konténer)
bulk-group-visible = Látható konténerek ({ $n })
bulk-stop = Leállítás
bulk-restart = Újraindítás
bulk-pause = Szüneteltetés
bulk-unpause = Folytatás
bulk-remove = A leállítottak eltávolítása
bulk-confirm-stop =
    { $n ->
        [one] Leállítasz { $n } konténert ebből: { $group }?
       *[other] Leállítasz { $n } konténert ebből: { $group }?
    }
bulk-confirm-restart =
    { $n ->
        [one] Újraindítasz { $n } konténert ebből: { $group }?
       *[other] Újraindítasz { $n } konténert ebből: { $group }?
    }
bulk-confirm-pause =
    { $n ->
        [one] Szüneteltetsz { $n } konténert ebből: { $group }?
       *[other] Szüneteltetsz { $n } konténert ebből: { $group }?
    }
bulk-confirm-unpause =
    { $n ->
        [one] Folytatsz { $n } konténert ebből: { $group }?
       *[other] Folytatsz { $n } konténert ebből: { $group }?
    }
bulk-confirm-remove =
    { $n ->
        [one] Eltávolítasz { $n } leállított konténert ebből: { $group }?
       *[other] Eltávolítasz { $n } leállított konténert ebből: { $group }?
    }
bulk-note-none = Itt nincs mire csoportos műveletet alkalmazni.
bulk-note-nothing = A csoport egyetlen konténere sincs olyan állapotban, amelyre ez a művelet vonatkozik.
bulk-done =
    { $n ->
        [one] Kész { $n } konténeren
       *[other] Kész { $n } konténeren
    }
bulk-failed =
    { $n ->
        [one] { $n } konténer sikertelen: { $errors }
       *[other] { $n } konténer sikertelen: { $errors }
    }

compose-title = Compose
compose-menu-title = Compose projekt: { $project }
compose-up-project = Up: a teljes projekt
compose-up-service = Up: { $name } szolgáltatás
compose-rebuild = Újraépítés és up: { $name } szolgáltatás
compose-restart = Újraindítás: { $name } szolgáltatás
compose-down = Down: a teljes projekt
compose-edit = A Compose fájl szerkesztése
compose-edit-pick-title = Melyik Compose fájl?
compose-confirm-up-project = Elindítod a(z) { $project } projekt összes szolgáltatását?
compose-confirm-up-service = Elindítod a(z) { $project } projekt szolgáltatását?
compose-confirm-rebuild = Újraépíted a képet, és újra létrehozod a(z) { $project } projekt szolgáltatását?
compose-confirm-restart = Újraindítod a(z) { $project } projekt szolgáltatását?
compose-confirm-down = Leállítod és eltávolítod a(z) { $project } projekt konténereit és hálózatait? A kötetek és a képek megmaradnak.
compose-recreate = Újralétrehozás: { $name } szolgáltatás
compose-down-volumes = Down és a kötetek törlése: az egész projekt
compose-confirm-recreate = Újra létrehozod a(z) { $project } projekt szolgáltatásának konténerét (ugyanaz a kép, újraépítés nélkül)?
compose-confirm-down-volumes = Leállítod és eltávolítod a(z) { $project } projekt konténereit, hálózatait ÉS KÖTETEIT? A kötetekben lévő adatok végleg elvesznek.
compose-volumes = Törlendő kötetek ({ $n }):
compose-volumes-none = A projekt által használt névvel ellátott kötet nem ismert; a csak a Compose-fájlban deklarált kötetek is törlődnek.
compose-command = Parancs: { $command }
compose-running = fut
compose-exited = kilépési kód: { $code }
compose-failed = nem sikerült futtatni: { $message }
compose-close = bármely billentyű bezárja
compose-done = A Compose parancs befejeződött
compose-exit = A Compose parancs { $code } kilépési kóddal fejeződött be
compose-note-no-tool = A Compose nem érhető el: sem a `docker compose`, sem a `docker-compose` nem futtatható.
compose-note-no-project = A kijelölésnek nincs Compose projektje (vagy szolgáltatása, amelyen műveletet lehetne végezni).
compose-note-no-directory = A projekt könyvtára nincs ezen a gépen, így a Compose nem futtatható hozzá.
compose-note-needs-files = A Compose fájl a másik gépen van, ezért ez a művelet távoli démonnal nem érhető el.
compose-note-remote-plugin = Távoli démonnal csak a `docker compose` bővítmény használható (a `docker-compose` nem).
compose-note-no-editor = Nincs szerkesztő megadva: állítsd be a $VISUAL vagy $EDITOR változót.
compose-note-busy = Egy Compose parancs még fut.
edit-not-editable = A(z) { $path } nem szerkeszthető: { $why }

web-none = Nincs megnyitható közzétett TCP-port
web-menu-title = Megnyitás böngészőben
error-open-browser = a böngésző megnyitása
error-config = Érvénytelen konfigurációs fájl: { $path }
error-config-read = A konfigurációs fájl nem olvasható: { $path }
config-unknown =
    { $n ->
        [one] Ismeretlen beállítás figyelmen kívül hagyva a konfigurációban: { $names }
       *[other] Ismeretlen beállítások figyelmen kívül hagyva a konfigurációban: { $names }
    }

custom-confirm = Futtatod a(z) { $name } egyéni parancsot?
custom-attach-note = Átveszi a terminált, amíg be nem fejeződik.
custom-done = Az egyéni parancs befejeződött
custom-exit = Az egyéni parancs { $code } kilépési kóddal fejeződött be

cli-help =
    bitacle-node { $version } - terminálfelület a Dockerhez

    Használat: bitacle-node [kapcsolók]

    Kapcsolók:
      --config <file>   Ezt a konfigurációs fájlt olvassa az alapértelmezett helyett
      --print-config    Kiírja a hatályos konfigurációt, és kilép
      --host <name|url> Docker démon: egy név a hosts fájlból, vagy egy URL (mint a DOCKER_HOST)
      --hosts <file>    Névvel ellátott szerverek hosts fájlja (alapértelmezés: hosts.toml a konfiguráció mellett)
      --list-hosts      Kilistázza a beállított szervereket, és kilép
      --color [<when>]  Színek: auto (alapértelmezés: NO_COLOR vagy TERM=dumb nélküli terminál), always vagy never; a --no-color a never
      --logs-dir <dir>  A mentett naplók könyvtára (abszolút, .. nélkül; felülírja a [logs] dir értéket)
      --lang <code>     A szövegek nyelve (felülírja a konfigurációt és a területi beállítást)
      --list-languages  Kilistázza a nyelveket (kód, saját név, állapot), és kilép
      --status <icon|text>  A konténer ÁLLAPOTÁNAK megjelenítése (felülírja a [ui] status értéket)
      --theme <name>  Színtéma: dark (alapértelmezett), light, mono, nord, dracula, gruvbox-dark... mind az Y menüben (felülírja a [theme] name értéket)
      --theme-<name> <value>  A téma egy színe, pl. --theme-accent cyan (név, #RRGGBB vagy reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Másodpercek a táblázat statisztikáinak olvasása között (1-3600, alapértelmezés 5)
      --stats-detail-interval <s>  Másodpercek a részletek statisztikáinak olvasása között (1-3600, alapértelmezés 5)
      --stats-table / --no-stats-table  A táblázat statisztikai oszlopainak figyelése vagy sem
      --hide-stopped / --no-hide-stopped  Indítás elrejtett leállított elemekkel vagy sem
      --show-self / --no-show-self  Megjeleníti vagy elrejti a tárolót, amelyben a bitacle-node fut
      --mouse / --no-mouse  Az egér rögzítése vagy sem
      --logs-timestamps / --no-logs-timestamps  A naplók időbélyeggel kezdődnek vagy sem
      --logs-tail <n>   Először lekért naplósorok (felülírja a [logs] tail értéket)
      --logs-since <t>  Csak ennél újabb naplók (30s, 10m, 2h, 1d; felülírja a [logs] since értéket)
      --logs-timezone <name>  A naplóidők időzónája (IANA név; alapértelmezett: TZ, egyébként UTC)
      --logs-timestamp-format <fmt>  A naplóidők strftime formátuma (alapértelmezett %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  A stderr-sorok megjelenítése vagy elrejtése a naplókban
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  A naplókeresés megkülönbözteti a kis- és nagybetűket, vagy nem
      --stats-history <n>  A grafikonokhoz megőrzött minták (2-3600)
      --key <action=key>  Egy művelet újrakötése, pl. --key quit=ctrl+x (ismételhető)
      --set <key=value>  A konfiguráció bármely beállítása, pl. --set logs.tail=50 (ismételhető)
      --save / --no-save  A programban végzett módosítások megjegyzése (vagy sem) (alapértelmezés: megjegyzés)
      --reset-state     Először törli a megjegyzett módosítások fájlját
      -h, --help        Megjeleníti ezt a súgót, és kilép
      -V, --version     Megjeleníti a verziót, és kilép

    A statisztikákat egyenként kéri le konténerenként, az intervallumon elosztva.
    Az előzmények beállítása ([stats] history) a minták száma: a sparkline grafikonok history x interval időt fednek le.
cli-error-value = Érvénytelen érték ehhez: { $option }: { $why }
print-state-file = # állapotfájl (a programban végzett módosítások): { $path }
state-corrupt = A mentett állapot figyelmen kívül hagyva ({ $path }): { $message }
state-save-failed = Az állapot mentése nem sikerült: { $message }
origin-default = alapértelmezett
origin-file = fájl
origin-saved = mentett
origin-cli = parancssor
cli-error-unknown = Ismeretlen kapcsoló: { $option }
cli-error-missing = A(z) { $option } kapcsolóhoz érték kell
cli-error-lang = Nem támogatott nyelv: { $lang } (használd az egyiket: { $supported })
cli-error-interval = Érvénytelen másodpercszám: { $value } (használj 1-3600 közötti értéket; tizedesek megengedettek)

search-count =
    { $total ->
        [0] Nincs találat
       *[other] { $current }/{ $total }
    }
search-prev = < előző
search-next = következő >

action-save-logs = Naplók mentése
save-logs-done = A naplók elmentve ide: { $path }
save-logs-failed = A naplók mentése nem sikerült: { $message }
save-logs-none = Nyisd meg a naplókat (d) a mentésükhöz
save-logs-no-dir = Nincs adatkönyvtár: állítsd be a HOME vagy XDG_DATA_HOME változót
filter-field-all = mind
filter-field-name = név
filter-field-image = kép
filter-field-status = állapot
filter-field-ports = portok
key-filter-field = a szűrő mezőjének váltása
jump-none = Nincs kapcsolódó elem ({ $kind }) ehhez: { $name }

help-context-status = Állapotszimbólumok (ÁLLAPOT oszlop; egyszerű ASCII szimbólumok)
status-help-running = fut (zöld)
status-help-unhealthy = fut, de nem egészséges (piros)
status-help-starting = fut, az állapotellenőrzés indul (sárga)
status-help-paused = szüneteltetve (sárga)
status-help-restarting = újraindul (sárga)
status-help-created = létrehozva, soha nem indították (szürke)
status-help-exited = kilépett: szürke, ha a kód 0, egyébként piros a kóddal (x 137 | 5 min)
status-help-dead = halott (piros)
status-unit-second = mp
status-unit-minute = p
status-unit-hour = ó
status-unit-day = n
status-unit-week = hét
status-unit-month = hó
status-unit-year = év
status-under-second = <1 mp
cli-error-status = Érvénytelen --status: { $value } (használd: icon vagy text)
cli-error-color = Érvénytelen --color: { $value } (használd: auto, always vagy never)

error-host-tls = A bitacle-node ezen változata nem tud TLS-t (https:// vagy DOCKER_TLS_VERIFY) használni ehhez: { $host }: használj ssh://-t vagy sima tcp://-t megbízható hálózaton.
error-host-scheme = A(z) { $host } Docker gazdagép nem támogatott: használj unix://, tcp://, http:// vagy ssh:// címet.
error-unreachable = A Docker démon nem érhető el: ellenőrizd a gazdagépet, a hálózatot, hogy fut-e, és ssh:// esetén, hogy az `ssh` kérdés nélkül be tud-e jelentkezni
error-socket-permission = Nincs jogosultság a Docker socket használatához: a felhasználód valószínűleg nincs a docker csoportban
error-timeout = A Docker démon nem válaszolt időben
help-remote-heading = Távoli Docker démon
help-remote-custom = Az egyéni parancsok ezen a gépen futnak, nem a távolin.
help-remote-compose = Compose: távolról csak a restart és a down működik (a fájlok a másik gépen vannak, így «A Compose fájl szerkesztése» sincs).
custom-remote-note = Ezen a gépen fut, nem a távoli démonon.
compose-remote-target = A(z) { $host } távoli démonon

error-hosts = Érvénytelen hosts fájl: { $path }
error-hosts-read = A hosts fájl nem olvasható: { $path }
error-host-unknown = Ismeretlen szerver: { $name }. Elérhetők: { $available }
hosts-unknown = Ismeretlen kulcs figyelmen kívül hagyva a hosts fájlban: { $key }
hosts-permissions = Túl nyitott jogosultságok itt: { $path } (mód: { $mode })
print-hosts-file = # hosts fájl: { $path }
print-host = # gazdagép: { $name } { $url }

key-settings = szerverek / beállítások szerkesztése
key-theme = színtéma
key-hosts = csatlakozás másik szerverhez
key-menu = menü
settings-menu-title = Szerkesztés
settings-edit-hosts = Szerverek szerkesztése (hosts.toml)
settings-edit-config = Konfiguráció szerkesztése (config.toml)
settings-language = Nyelv
settings-theme = Téma
language-menu-title = Nyelv
theme-menu-title = Színtéma
hosts-menu-title = Szerverek
main-menu-title = Menü
language-saved = A nyelv elmentve; a bitacle-node újraindítása után változik meg.
settings-invalid-title = A fájl nem érvényes
settings-edit-again = Szerkesztés újra
settings-discard = Módosításaim elvetése
settings-hosts-applied = A szerverek újratöltve: { $n ->
    [one] { $n } szerver
   *[other] { $n } szerver
}.
settings-hosts-restart = A használt szerver megváltozott: indítsd újra a bitacle-node-ot a csatlakozáshoz.
settings-config-applied = A konfiguráció újratöltve.
settings-config-restart = Az újratöltés kész; a nyelv csak a bitacle-node újraindítása után változik.
settings-failed = A szerkesztő megnyitása nem sikerült: { $message }
template-hosts =
    # Névvel ellátott Docker szerverek: használd őket a --host NAME kapcsolóval.
    # Ez a fájl privát (mód 600). Soha ne tegyél jelszót URL-be.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Production"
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
    # A bitacle-node konfigurációja. Minden sor választható; az itteni értéket a parancssor felülírja.
    #
    # language = "en"
    # hide_stopped = false
    # show_self = false
    # mouse = true
    # color = "auto"   # auto, always vagy never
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
settings-no-path = Nincs hely ennek a fájlnak: állítsd be a $HOME vagy $XDG_CONFIG_HOME változót.

# Egy elem menüje (billentyűzet x, jobb kattintás)
action-compose = Compose...
action-bulk = Csoportos műveletek...
action-tools = Eszközök...
action-jump = Kapcsolódó elemek mutatása: { $kind }
action-copy-id = Az ID másolása
action-copy-name = A név másolása
action-copy-image = A kép másolása (repo:tag)
action-filter-by = Szűrés erre: { $value }
menu-empty = Ehhez az elemhez nincs művelet
copied = A vágólapra másolva (a terminálnak támogatnia kell az OSC 52-t)

action-alias = Címke szerkesztése
alias-editing = Címke: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = az elem címkéjének módosítása
key-columns = oszlopok megjelenítése, elrejtése és átméretezése
enter-no-containers = Egyetlen konténer sem használja ezt az elemet
enter-no-volumes = Ennek a konténernek nincsenek kötetei

help-state-on = be
help-state-off = ki
key-settings-where = Beállítások: a fenti szerkesztés billentyű ({ $key }) megnyitja a konfigurációt és a szervereket; a billentyűk ott átköthetők.
history-size = MÉRET
history-command = PARANCS
sub-project-logs = Projekt naplói
processes-container = KONTÉNER
key-stderr = stderr sorok mutatása/elrejtése
key-search-case = keresés: kis- és nagybetű megkülönböztetése be/ki
key-scroll-horizontal = oldalirányú görgetés
logs-format-invalid = Érvénytelen időbélyeg-formátum: { $format }; az alapértelmezett lesz használva
