# Textele bitacle-node, română.

tab-images = Imagini
tab-services = Servicii
tab-containers = Containere
tab-volumes = Volume
tab-networks = Rețele

col-tags = ETICHETE
col-size = DIMENSIUNE
col-used-by = FOLOSIT DE
col-project = PROIECT
col-service = SERVICIU
col-running = ÎN RULARE
col-name = NUME
col-image = IMAGINE
col-status = STARE
col-ports = PORTURI
col-driver = DRIVER
col-scope = DOMENIU
col-containers = CONTAINERE

title-running =
    { $n ->
        [one] { $n } container în rulare
        [few] { $n } containere în rulare
       *[other] { $n } de containere în rulare
    }
host-local = local

help-title = Ajutor
help-close = Închide
button-accept = Acceptă
button-cancel = Anulează
help-context-global = Global
help-context-tables = Tabele
help-context-detail = Panou de detalii și jurnale
help-context-menus = Meniuri și confirmări
help-context-mouse = Mouse
key-help = ajutor
key-quit = ieșire
key-quit-ctrl = ieșire (și în timp ce scrieți sau într-o fereastră)
key-tabs = file
key-tab-step = fila anterioară / următoare
key-back = înapoi
key-actions = acțiuni
key-bulk = acțiuni de grup
key-bulk-example = Acțiuni de grup ({ $key }): aplică o acțiune unui grup întreg de containere, de ex. oprește toate containerele proiectului X.
key-compose = compose
key-rebuild = reconstruiește
key-prune = unelte de curățare
key-shell = shell (proces nou)
key-web = web
key-attach = atașare (proces principal)
key-timestamps = marcaje de timp
key-mouse = mouse
key-redraw = redesenează ecranul
key-move = mutare
key-move-fast = mișcare rapidă (10 rânduri)
key-first-last = primul / ultimul rând
key-follow = urmărire
key-jump-images = imagini asociate
key-jump-services = servicii asociate
key-jump-containers = containere asociate
key-jump-volumes = volume asociate
key-jump-networks = rețele asociate
key-sort = sortare
key-unsort = anulare sortare
key-filter = filtru
key-hide-stopped = ascunde oprite
key-clear-filter = elimină filtrul
key-view = vizualizare
key-subview = subvizualizarea anterioară / următoare
key-subview-direct = subvizualizare după număr
key-subview-to = subvizualizare: { $prev } > { $next }
key-focus = focalizare
key-leave-focus = ieșire din focalizare
key-size = dimensiunea panoului
key-hide-panel = ascunde panoul
key-scroll = derulare
key-top-bottom = început / sfârșit (cu focalizarea)
key-search = căutare în jurnale (cu focalizarea)
key-next-match = potrivirea următoare/anterioară
key-save-logs = salvează jurnalele
key-save-logs-note = Salvarea scrie liniile pe care le conține panoul (nu tot istoricul) într-un fișier nou în ~/.local/share/bitacle-node/logs (sau [logs] dir); nu se suprascrie niciodată nimic
key-stats-note = Statisticile se citesc la fiecare interval secunde (stats interval și detail_interval, 5 implicit); graficele păstrează history eșantioane, deci acoperă history x interval secunde
key-menu-move = mutare în meniu
key-menu-choose = alegere
key-menu-confirm = confirmă butonul focalizat (unul distructiv începe pe Nu)
key-menu-cancel = anulare (și n); Tab sau săgeți: schimbă butonul
mouse-tab = Clic pe o filă: o deschide
mouse-row = Clic pe un rând: îl selectează
mouse-double = Dublu clic pe un rând: îl urmărește (Enter)
mouse-wheel = Rotița: mută în tabel, derulează panoul sau acest ajutor
mouse-header = Clic pe titlul unei coloane: sortează după ea
mouse-path = Clic pe o parte din calea titlului: revine la ea
mouse-subview = Clic pe o vizualizare a panoului: o afișează
mouse-border = Trageți marginea panoului: îl redimensionează
mouse-filter = Clic pe filtru: scrieți în el
mouse-search = Clic pe bara de căutare sau pe săgețile ei: scrieți sau parcurgeți potrivirile
mouse-right = Clic dreapta pe un rând: meniul de acțiuni pentru el
mouse-menu = Clic pe o opțiune dintr-un meniu sau pe Da / Nu: o alege
mouse-help = Clic în afara acestei ferestre sau pe Închide: o închide
mouse-toggle = { $key } oprește mouse-ul pentru a selecta text (sau Shift + tragere)
mouse-off = mouse oprit ({ $key } îl pornește)
error-line = eroare: { $message }

error-docker-timeout = Docker nu a răspuns în { $secs } s
error-connect = conectare la daemonul Docker
error-list-containers = listarea containerelor
error-list-images = listarea imaginilor
error-list-volumes = listarea volumelor
error-list-networks = listarea rețelelor
error-read-events = citirea evenimentelor terminalului
error-event-sources = sursele de evenimente s-au oprit

sub-inspect = Inspectare
sub-logs = Jurnale
sub-history = Istoric
sub-usage = Utilizare
sub-containers = Containere
sub-config = Configurare

detail-empty = Nimic selectat
detail-loading = Se încarcă...
detail-none = Nimic de afișat
detail-no-logs = Încă nu există linii de jurnal
detail-following = urmărire
config-none = Fără etichete Compose
usage-size = Dimensiune: { $size }
usage-refs =
    { $n ->
        [one] Folosit de { $n } container
        [few] Folosit de { $n } containere
       *[other] Folosit de { $n } de containere
    }
usage-unavailable = indisponibil
usage-unknown = Utilizare neraportată de daemon
usage-not-in-use = Nu este folosit: dimensiunea unui volum poate fi citită doar cât timp un container îl folosește

error-inspect = inspectarea elementului
error-history = citirea istoricului imaginii
error-usage = citirea utilizării discului
error-logs = citirea jurnalelor

sub-stats = Statistici
sub-processes = Procese
stats-waiting = Se așteaptă primul eșantion...
stats-cpu = CPU { $pct } %
stats-memory = Memorie { $used }
stats-memory-limit = Memorie { $used } / { $limit }
stats-network = Rețea  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Disc  citire { $read }  scriere { $write }
link-connecting = o se conectează
link-reconnecting = o se reconectează în { $secs } s
error-stats = citirea statisticilor
error-stopped = Containerul nu are procese deoarece este oprit
error-stopped-stats = Containerul nu are statistici deoarece este oprit
error-paused = Containerul este în pauză: nu are procese sau statistici până la reluare
error-gone = Elementul nu mai există
error-forbidden = Docker a refuzat cererea (permisiune refuzată)
error-conflict = Elementul se află într-o stare care nu permite aceasta
error-top = listarea proceselor

col-memory = MEMORIE

action-shell = Shell (proces nou)
action-attach = Atașare (proces principal)
action-start = Pornește
action-stop = Oprește
action-restart = Repornește
action-pause = Pauză
action-unpause = Reia
action-web = Deschide în browser
action-remove = Elimină
menu-title = Acțiuni: { $name }
columns-menu-title = Coloane
columns-menu-hint = Enter afișează/ascunde, Stânga/Dreapta lățime, r resetează
confirm-title = Confirmare
alert-title = Notificare
confirm-yes = Enter: confirmă
confirm-no = Esc: anulează
confirm-container-shell = Deschideți un shell (un proces NOU) în containerul { $name }? Scrieți exit pentru a reveni.
confirm-container-attach = Vă atașați la intrarea și ieșirea procesului principal (PID 1) al containerului { $name }? Un serviciu obișnuit nu scrie nimic acolo: un ecran gol nu este o eroare.
attach-warning = Ctrl-P Ctrl-Q îl eliberează și îl lasă în rulare. Ctrl-D sau exit poate opri procesul principal (și containerul).
attach-header = { $name } - proces principal. Ctrl-P Ctrl-Q pentru a ieși.
attach-silence = Fără ieșire de la procesul principal (este normal). Ctrl-P Ctrl-Q pentru a ieși.
attach-no-tty = Acest container nu are TTY: ieșirea poate arăta neformatată.
confirm-container-start = Porniți containerul { $name }?
confirm-container-stop = Opriți containerul { $name }?
confirm-container-restart = Reporniți containerul { $name }?
confirm-container-pause = Puneți în pauză containerul { $name }?
confirm-container-unpause = Reluați containerul { $name }?
confirm-container-remove = Eliminați containerul { $name }? Datele sale din container se pierd.
confirm-image-remove = Eliminați imaginea { $name }?
confirm-volume-remove = Eliminați volumul { $name }? Datele sale se pierd.
confirm-network-remove = Eliminați rețeaua { $name }?
impact-container-privileged = Acest container este PRIVILEGIAT: un shell în el are acces aproape complet la gazdă.
impact-none = Nimic altceva nu este afectat.
impact-image-used =
    { $n ->
        [one] Folosită de { $n } container: { $names }
        [few] Folosită de { $n } containere: { $names }
       *[other] Folosită de { $n } de containere: { $names }
    }
impact-volume-used =
    { $n ->
        [one] Montat de { $n } container: { $names }
        [few] Montat de { $n } containere: { $names }
       *[other] Montat de { $n } de containere: { $names }
    }
impact-network-used =
    { $n ->
        [one] Conectată la { $n } container: { $names }
        [few] Conectată la { $n } containere: { $names }
       *[other] Conectată la { $n } de containere: { $names }
    }
impact-container-service = Aparține serviciului { $service }, care îl poate porni din nou.

filter-active = filtru: { $text }
filter-editing = filtru: { $text }_
filter-hide-stopped = oprite ascunse
error-shell = Nu s-a putut deschide un shell în container
error-attach = Nu s-a putut atașa la container

tools-builder-prune = Cache de build: neutilizat
tools-builder-prune-all = Cache de build: tot
tools-builder-prune-old = Cache de build: mai vechi de 24 de ore
tools-image-prune-all = Imagini fără container
tools-system-prune-all = Tot ce nu este folosit (system prune -a)
tools-confirm-builder-prune = Eliminați cache-ul de build pe care nu îl folosește nimeni? (docker builder prune)
tools-confirm-builder-prune-all = Eliminați TOT cache-ul de build? Următoarele build-uri pornesc de la zero. (docker builder prune -a)
tools-confirm-builder-prune-old = Eliminați cache-ul de build mai vechi de 24 de ore? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Eliminați toate imaginile pe care nu le folosește niciun container, cu etichetă sau fără? (docker image prune -a)
tools-confirm-system-prune-all = Eliminați TOATE containerele oprite, rețelele nefolosite, imaginile nefolosite și tot cache-ul de build? Volumele se păstrează. (docker system prune -a)
tools-host-local = Pe: această mașină
tools-host-remote = Pe: { $host }
tools-size = Spațiu de eliberat: cel puțin { $size }
tools-size-unknown = Spațiul de eliberat nu se cunoaște dinainte.
tools-armed = ACEASTA NU SE POATE ANULA. Apăsați din nou da pentru a o executa.
tools-done = Curățare terminată: { $size } eliberați
tools-failed = O parte din curățare a eșuat: { $errors }

prune-menu-title = Curățare
prune-containers = Containere oprite
prune-images = Imagini nefolosite
prune-volumes = Volume nefolosite
prune-networks = Rețele nefolosite
prune-confirm-containers =
    { $n ->
        [one] Eliminați { $n } container oprit?
        [few] Eliminați { $n } containere oprite?
       *[other] Eliminați { $n } de containere oprite?
    }
prune-confirm-images =
    { $n ->
        [one] Eliminați { $n } imagine nefolosită?
        [few] Eliminați { $n } imagini nefolosite?
       *[other] Eliminați { $n } de imagini nefolosite?
    }
prune-confirm-volumes =
    { $n ->
        [one] Eliminați { $n } volum nefolosit? Datele sale se pierd.
        [few] Eliminați { $n } volume nefolosite? Datele lor se pierd.
       *[other] Eliminați { $n } de volume nefolosite? Datele lor se pierd.
    }
prune-confirm-networks =
    { $n ->
        [one] Eliminați { $n } rețea nefolosită?
        [few] Eliminați { $n } rețele nefolosite?
       *[other] Eliminați { $n } de rețele nefolosite?
    }
prune-more = ... și încă { $n }
prune-size = Spațiu de eliberat: { $size }
prune-empty-containers = Nu există containere oprite de curățat.
prune-empty-images = Nu există imagini nefolosite de curățat.
prune-empty-volumes = Nu există volume nefolosite de curățat.
prune-empty-networks = Nu există rețele nefolosite de curățat.
prune-done =
    { $n ->
        [one] S-a eliminat { $n } element
        [few] S-au eliminat { $n } elemente
       *[other] S-au eliminat { $n } de elemente
    }
prune-failed =
    { $n ->
        [one] { $n } element nu a putut fi eliminat: { $errors }
        [few] { $n } elemente nu au putut fi eliminate: { $errors }
       *[other] { $n } de elemente nu au putut fi eliminate: { $errors }
    }

bulk-menu-title = Acțiuni de grup
bulk-menu-intro = Veți alege un grup; acțiunea afectează toate containerele sale.
bulk-more = ... și încă { $n }
bulk-group-project = Proiect Compose { $name } ({ $n } containere)
bulk-group-service = Serviciu Compose { $name } ({ $n } containere)
bulk-group-visible = Containere vizibile ({ $n })
bulk-stop = Oprește
bulk-restart = Repornește
bulk-pause = Pauză
bulk-unpause = Reia
bulk-remove = Elimină cele oprite
bulk-confirm-stop =
    { $n ->
        [one] Opriți { $n } container din { $group }?
        [few] Opriți { $n } containere din { $group }?
       *[other] Opriți { $n } de containere din { $group }?
    }
bulk-confirm-restart =
    { $n ->
        [one] Reporniți { $n } container din { $group }?
        [few] Reporniți { $n } containere din { $group }?
       *[other] Reporniți { $n } de containere din { $group }?
    }
bulk-confirm-pause =
    { $n ->
        [one] Puneți în pauză { $n } container din { $group }?
        [few] Puneți în pauză { $n } containere din { $group }?
       *[other] Puneți în pauză { $n } de containere din { $group }?
    }
bulk-confirm-unpause =
    { $n ->
        [one] Reluați { $n } container din { $group }?
        [few] Reluați { $n } containere din { $group }?
       *[other] Reluați { $n } de containere din { $group }?
    }
bulk-confirm-remove =
    { $n ->
        [one] Eliminați { $n } container oprit din { $group }?
        [few] Eliminați { $n } containere oprite din { $group }?
       *[other] Eliminați { $n } de containere oprite din { $group }?
    }
bulk-note-none = Aici nu există nimic căruia să i se aplice acțiuni de grup.
bulk-note-nothing = Niciun container din grup nu se află într-o stare căreia i se aplică această acțiune.
bulk-done =
    { $n ->
        [one] Făcut pe { $n } container
        [few] Făcut pe { $n } containere
       *[other] Făcut pe { $n } de containere
    }
bulk-failed =
    { $n ->
        [one] { $n } container a eșuat: { $errors }
        [few] { $n } containere au eșuat: { $errors }
       *[other] { $n } de containere au eșuat: { $errors }
    }

compose-title = Compose
compose-menu-title = Proiect Compose { $project }
compose-up-project = Up: tot proiectul
compose-up-service = Up: serviciul { $name }
compose-rebuild = Reconstruiește și up: serviciul { $name }
compose-restart = Repornește: serviciul { $name }
compose-down = Down: tot proiectul
compose-edit = Editează fișierul Compose
compose-edit-pick-title = Care fișier Compose?
compose-confirm-up-project = Porniți toate serviciile proiectului { $project }?
compose-confirm-up-service = Porniți serviciul proiectului { $project }?
compose-confirm-rebuild = Reconstruiți imaginea și recreați serviciul proiectului { $project }?
compose-confirm-restart = Reporniți serviciul proiectului { $project }?
compose-confirm-down = Opriți și eliminați containerele și rețelele proiectului { $project }? Volumele și imaginile se păstrează.
compose-recreate = Recreează: serviciul { $name }
compose-down-volumes = Down și ștergerea volumelor: tot proiectul
compose-confirm-recreate = Recreezi containerul serviciului din proiectul { $project } (aceeași imagine, fără reconstruire)?
compose-confirm-down-volumes = Oprești și elimini containerele, rețelele ȘI VOLUMELE proiectului { $project }? Datele din volume se pierd definitiv.
compose-volumes = Volume care vor fi șterse ({ $n }):
compose-volumes-none = Nu se cunoaște niciun volum cu nume folosit de proiect; volumele declarate doar în fișierul Compose sunt șterse și ele.
compose-command = Comandă: { $command }
compose-running = în rulare
compose-exited = cod de ieșire { $code }
compose-failed = nu s-a putut executa: { $message }
compose-close = orice tastă închide
compose-done = Comanda Compose s-a terminat
compose-exit = Comanda Compose s-a încheiat cu codul de ieșire { $code }
compose-note-no-tool = Compose nu este disponibil: nu s-a putut rula nici `docker compose`, nici `docker-compose`.
compose-note-no-project = Selecția nu are un proiect Compose (sau un serviciu asupra căruia să acționeze).
compose-note-no-directory = Directorul proiectului nu se află pe această mașină, deci Compose nu poate fi rulat pentru el.
compose-note-needs-files = Fișierul Compose se află pe cealaltă mașină, deci această acțiune nu este disponibilă cu un daemon la distanță.
compose-note-remote-plugin = Cu un daemon la distanță se poate folosi doar pluginul `docker compose` (nu `docker-compose`).
compose-note-no-editor = Niciun editor definit: setați $VISUAL sau $EDITOR.
compose-note-busy = O comandă Compose încă rulează.
edit-not-editable = Nu se poate edita { $path }: { $why }

web-none = Niciun port TCP publicat de deschis
web-menu-title = Deschide în browser
error-open-browser = deschiderea browserului
error-config = Fișier de configurare invalid { $path }
error-config-read = Nu se poate citi fișierul de configurare { $path }
config-unknown =
    { $n ->
        [one] Opțiune necunoscută ignorată în configurare: { $names }
        [few] Opțiuni necunoscute ignorate în configurare: { $names }
       *[other] Opțiuni necunoscute ignorate în configurare: { $names }
    }

custom-confirm = Rulați comanda personalizată { $name }?
custom-attach-note = Preia terminalul până se termină.
custom-done = Comanda personalizată s-a terminat
custom-exit = Comanda personalizată s-a încheiat cu codul de ieșire { $code }

cli-help =
    bitacle-node { $version } - o interfață de terminal pentru Docker

    Utilizare: bitacle-node [opțiuni]

    Opțiuni:
      --config <file>   Citește acest fișier de configurare în loc de cel implicit
      --print-config    Afișează configurarea efectivă și iese
      --host <name|url> Daemon Docker: un nume din fișierul de servere sau un URL (la fel ca DOCKER_HOST)
      --hosts <file>    Fișier de servere cu nume (implicit: hosts.toml lângă configurare)
      --list-hosts      Listează serverele configurate și iese
      --color [<when>]  Culori: auto (implicit: un terminal fără NO_COLOR sau TERM=dumb), always sau never; --no-color este never
      --logs-dir <dir>  Directorul unde se salvează jurnalele (absolut, fără ..; înlocuiește [logs] dir)
      --lang <code>     Limba textelor (înlocuiește configurarea și locale)
      --list-languages  Listează limbile (cod, nume propriu, stare) și iese
      --status <icon|text>  Cum se desenează STATUS al containerului (înlocuiește [ui] status)
      --theme <name>  Temă de culori: dark (implicit), light, mono, nord, dracula, gruvbox-dark... toate în meniul Y (înlocuiește [theme] name)
      --theme-<name> <value>  O culoare a temei, de ex. --theme-accent cyan (nume, #RRGGBB sau reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Secunde între citirile statisticilor tabelului (1-3600, implicit 5)
      --stats-detail-interval <s>  Secunde între citirile statisticilor de detaliu (1-3600, implicit 5)
      --stats-table / --no-stats-table  Monitorizează sau nu coloanele de statistici ale tabelului
      --hide-stopped / --no-hide-stopped  Pornește cu elementele oprite ascunse sau nu
      --show-self / --no-show-self  Arată sau nu containerul în care rulează bitacle-node
      --mouse / --no-mouse  Captează mouse-ul sau nu
      --logs-timestamps / --no-logs-timestamps  Jurnalele încep cu marcaje de timp sau nu
      --logs-tail <n>   Liniile de jurnal cerute mai întâi (înlocuiește [logs] tail)
      --logs-since <t>  Doar jurnale mai noi decât aceasta (30s, 10m, 2h, 1d; înlocuiește [logs] since)
      --logs-timezone <name>  Fusul orar al orelor din jurnale (nume IANA; implicit: TZ, altfel UTC)
      --logs-timestamp-format <fmt>  Formatul strftime al orelor din jurnale (implicit %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Afișează sau ascunde liniile stderr din jurnale
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  Căutarea în jurnale diferențiază majusculele sau nu
      --stats-history <n>  Eșantioane păstrate pentru grafice (2-3600)
      --key <action=key>  Reasignează o acțiune, de ex. --key quit=ctrl+x (repetabil)
      --set <key=value>  Orice opțiune din configurare, de ex. --set logs.tail=50 (repetabil)
      --save / --no-save  Reține (sau nu) modificările făcute în program (implicit: reține)
      --reset-state     Șterge mai întâi fișierul modificărilor reținute
      -h, --help        Afișează acest ajutor și iese
      -V, --version     Afișează versiunea și iese

    Statisticile se cer câte un container pe rând, distribuite pe durata intervalului.
    Opțiunea de istoric ([stats] history) este un număr de eșantioane: graficele acoperă history x interval.
cli-error-value = Valoare invalidă pentru { $option }: { $why }
print-state-file = # fișier de stare (modificări făcute în program): { $path }
state-corrupt = Se ignoră starea salvată { $path }: { $message }
state-save-failed = Nu s-a putut salva starea: { $message }
origin-default = implicit
origin-file = fișier
origin-saved = salvat
origin-cli = linia de comandă
cli-error-unknown = Opțiune necunoscută: { $option }
cli-error-missing = Opțiunea { $option } necesită o valoare
cli-error-lang = Limbă neacceptată { $lang } (folosiți una dintre: { $supported })
cli-error-interval = Număr de secunde invalid: { $value } (folosiți 1-3600; zecimalele sunt permise)

search-count =
    { $total ->
        [0] Nicio potrivire
       *[other] { $current }/{ $total }
    }
search-prev = < anterioară
search-next = următoarea >

action-save-logs = Salvează jurnalele
save-logs-done = Jurnale salvate în { $path }
save-logs-failed = Nu s-au putut salva jurnalele: { $message }
save-logs-none = Deschideți jurnalele (d) pentru a le salva
save-logs-no-dir = Niciun director de date: setați HOME sau XDG_DATA_HOME
filter-field-all = tot
filter-field-name = nume
filter-field-image = imagine
filter-field-status = stare
filter-field-ports = porturi
key-filter-field = schimbă câmpul filtrului
jump-none = Niciun { $kind } asociat pentru { $name }

help-context-status = Simboluri de stare (coloana STATUS; simboluri ASCII simple)
status-help-running = în rulare (verde)
status-help-unhealthy = în rulare dar nesănătos (roșu)
status-help-starting = în rulare, verificarea de sănătate pornește (galben)
status-help-paused = în pauză (galben)
status-help-restarting = se repornește (galben)
status-help-created = creat, niciodată pornit (gri)
status-help-exited = ieșit: gri dacă codul este 0, altfel roșu cu codul (x 137 | 5 min)
status-help-dead = mort (roșu)
status-unit-second = s
status-unit-minute = min
status-unit-hour = h
status-unit-day = z
status-unit-week = săpt
status-unit-month = lună
status-unit-year = a
status-under-second = <1 s
cli-error-status = --status invalid: { $value } (folosiți icon sau text)
cli-error-color = --color invalid: { $value } (folosiți auto, always sau never)

error-host-tls = Această versiune a bitacle-node nu poate folosi TLS (https:// sau DOCKER_TLS_VERIFY) pentru { $host }: folosiți ssh:// sau un tcp:// simplu într-o rețea de încredere.
error-host-scheme = Gazda Docker { $host } nu este acceptată: folosiți unix://, tcp://, http:// sau ssh://.
error-unreachable = Nu se poate contacta daemonul Docker: verificați gazda, rețeaua, dacă rulează și, pentru ssh://, dacă `ssh` se poate autentifica fără a întreba
error-socket-permission = Nu aveți permisiunea de a folosi socketul Docker: probabil utilizatorul dumneavoastră nu este în grupul docker
error-timeout = Daemonul Docker nu a răspuns la timp
help-remote-heading = Daemon Docker la distanță
help-remote-custom = Comenzile personalizate rulează pe ACEASTĂ mașină, nu pe cea la distanță.
help-remote-compose = Compose: la distanță funcționează doar restart și down (fișierele sunt pe cealaltă mașină, deci nu există nici «Editează fișierul Compose»).
custom-remote-note = Rulează pe această mașină, nu pe daemonul la distanță.
compose-remote-target = Pe daemonul la distanță { $host }

error-hosts = Fișier de servere invalid { $path }
error-hosts-read = Nu se poate citi fișierul de servere { $path }
error-host-unknown = Server necunoscut { $name }. Disponibile: { $available }
hosts-unknown = Cheie necunoscută ignorată în fișierul de servere: { $key }
hosts-permissions = Permisiuni prea deschise pe { $path } (mod { $mode })
print-hosts-file = # fișier de servere: { $path }
print-host = # gazdă: { $name } { $url }

key-settings = editează servere / setări
key-theme = temă de culori
key-hosts = conectare la alt server
key-menu = meniu
settings-menu-title = Editare
settings-edit-hosts = Editează serverele (hosts.toml)
settings-edit-config = Editează configurarea (config.toml)
settings-language = Limbă
settings-theme = Temă
language-menu-title = Limbă
theme-menu-title = Temă de culori
hosts-menu-title = Servere
main-menu-title = Meniu
language-saved = Limbă salvată; se schimbă după repornirea bitacle-node.
settings-invalid-title = Fișierul nu este valid
settings-edit-again = Editează din nou
settings-discard = Renunță la modificările mele
settings-hosts-applied = Servere reîncărcate: { $n ->
    [one] { $n } server
    [few] { $n } servere
   *[other] { $n } de servere
}.
settings-hosts-restart = Serverul în uz s-a schimbat: reporniți bitacle-node pentru a vă conecta la el.
settings-config-applied = Configurare reîncărcată.
settings-config-restart = Reîncărcare făcută; limba se schimbă doar după repornirea bitacle-node.
settings-failed = Nu s-a putut deschide editorul: { $message }
template-hosts =
    # Servere Docker cu nume: folosiți-le cu --host NUME.
    # Acest fișier este privat (mod 600). Nu puneți niciodată o parolă într-un URL.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Producție"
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
    # Configurarea bitacle-node. Fiecare linie este opțională; o valoare de aici este înlocuită de linia de comandă.
    #
    # language = "en"
    # hide_stopped = false
    # show_self = false
    # mouse = true
    # color = "auto"   # auto, always sau never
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
settings-no-path = Nu există loc pentru acest fișier: setați $HOME sau $XDG_CONFIG_HOME.

# Meniul unui element (tastatură x, clic dreapta)
action-compose = Compose...
action-bulk = Acțiuni de grup...
action-tools = Unelte...
action-jump = Arată { $kind } asociate
action-copy-id = Copiază ID-ul
action-copy-name = Copiază numele
action-copy-image = Copiază imaginea (repo:tag)
action-filter-by = Filtrează după { $value }
menu-empty = Nicio acțiune pentru acest element
copied = Copiat în clipboard (necesită suport OSC 52 în terminal)

action-alias = Editează eticheta
alias-editing = Etichetă: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = schimbă eticheta elementului
key-columns = afișează, ascunde și redimensionează coloane
enter-no-containers = Niciun container nu folosește acest element
enter-no-volumes = Acest container nu are volume

help-state-on = pornit
help-state-off = oprit
key-settings-where = Setări: tasta de editare de mai sus ({ $key }) deschide configurarea și serverele; tastele pot fi reasignate acolo.
history-size = DIMENSIUNE
history-command = COMANDĂ
sub-project-logs = Jurnale proiect
processes-container = CONTAINER
key-stderr = afișează/ascunde liniile stderr
key-search-case = căutare: diferențiază majusculele da/nu
key-scroll-horizontal = derulare laterală
logs-format-invalid = Format invalid al marcajului de timp { $format }; se folosește cel implicit
