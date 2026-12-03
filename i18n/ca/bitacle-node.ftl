# Textos de bitacle-node, català.
#
# Decisions de traducció (els valors idèntics a `en` són a la llista blanca del test a i18n.rs):
# - «logs» es manté com a terme d'ús (key-*, sub-logs, detail-*, ...) en tota la interfície, per coherència.
# - Sigles (ID, CPU, RX, TX), noms propis (Compose) i paraules vàlides en català (PORTS, Global, web,
#   compose a les tecles) no es tradueixen. «shell» és el terme d'ús per a l'intèrpret d'ordres.
# - DRIVER es tradueix per CONTROLADOR; «focus» a les tecles és el verb «enfoca».

tab-images = Imatges
tab-services = Serveis
tab-containers = Contenidors
tab-volumes = Volums
tab-networks = Xarxes

col-tags = ETIQUETES
col-size = MIDA
col-used-by = ÚS
col-project = PROJECTE
col-service = SERVEI
col-running = EN MARXA
col-name = NOM
col-image = IMATGE
col-status = ESTAT
col-ports = PORTS
col-driver = CONTROLADOR
col-scope = ÀMBIT
col-containers = CONTENIDORS

title-running =
    { $n ->
        [one] { $n } contenidor en marxa
       *[other] { $n } contenidors en marxa
    }
host-local = local

help-title = Ajuda
help-close = Tanca
button-accept = Accepta
button-cancel = Cancel·la
help-context-global = Global
help-context-tables = Taules
help-context-detail = Panell de detall i logs
help-context-menus = Menús i confirmacions
help-context-mouse = Ratolí
key-help = ajuda
key-quit = surt
key-quit-ctrl = surt (també en escriure o amb una finestra oberta)
key-tabs = pestanyes
key-tab-step = pestanya anterior / següent
key-back = enrere
key-actions = accions
key-bulk = accions de grup
key-bulk-example = Accions de grup ({ $key }): una acció sobre tot un grup de contenidors, p. ex. atura tots els contenidors del projecte X.
key-compose = compose
key-rebuild = reconstrueix
key-prune = eines de neteja
key-shell = shell (procés nou)
key-web = web
key-attach = connecta (procés principal)
key-timestamps = marques de temps
key-mouse = ratolí
key-redraw = redibuixa la pantalla
key-move = mou
key-move-fast = moviment ràpid (10 línies)
key-first-last = primera / última fila
key-follow = segueix
key-jump-images = imatges relacionades
key-jump-services = serveis relacionats
key-jump-containers = contenidors relacionats
key-jump-volumes = volums relacionats
key-jump-networks = xarxes relacionades
key-sort = ordena
key-unsort = treu l'ordre
key-filter = filtra
key-hide-stopped = amaga aturats
key-clear-filter = treu el filtre
key-view = vista
key-subview = subpanell anterior / següent
key-subview-direct = subpanell pel número
key-subview-to = subpanell: { $prev } > { $next }
key-focus = enfoca
key-leave-focus = surt del focus
key-size = mida del panell
key-hide-panel = amaga el panell
key-scroll = desplaça
key-top-bottom = inici / final (amb el focus)
key-search = cerca als logs (amb el focus)
key-next-match = coincidència següent/anterior
key-save-logs = desa els logs
key-save-logs-note = Desar escriu les línies que té el panell (no tot l'historial) en un fitxer nou a ~/.local/share/bitacle-node/logs (o [logs] dir); mai se sobreescriu res
key-stats-note = Les estadístiques es llegeixen cada interval de segons (stats interval i detail_interval, 5 per defecte); els gràfics guarden history mostres, així que cobreixen history x interval segons
key-menu-move = mou-te pel menú
key-menu-choose = tria
key-menu-confirm = confirma el botó marcat (a les accions destructives comença a No)
key-menu-cancel = cancel·la (també n); Tab o fletxes: canvia de botó
mouse-tab = Clic a una pestanya: l'obre
mouse-row = Clic a una fila: la selecciona
mouse-double = Doble clic a una fila: la segueix (Enter)
mouse-wheel = Roda: es mou per la taula, desplaça el panell o aquesta ajuda
mouse-header = Clic al títol d'una columna: ordena per ella
mouse-path = Clic a un tros del camí del títol: hi torna
mouse-subview = Clic a una vista del panell: la mostra
mouse-border = Arrossega la vora del panell: en canvia la mida
mouse-filter = Clic al filtre: hi escrius
mouse-search = Clic a la barra de cerca o a les fletxes: escriu o salta entre coincidències
mouse-right = Clic dret en una fila: menú d'accions
mouse-menu = Clic a una opció d'un menú o a Sí / No: la tria
mouse-help = Clic fora d'aquesta finestra o a Tanca: la tanca
mouse-toggle = { $key } desactiva el ratolí per seleccionar text (o Shift + arrossegar)
mouse-off = ratolí desactivat ({ $key } l'activa)
error-line = error: { $message }

error-docker-timeout = Docker no respon en { $secs } s
error-connect = connectant amb el dimoni de Docker
error-list-containers = llistant els contenidors
error-list-images = llistant les imatges
error-list-volumes = llistant els volums
error-list-networks = llistant les xarxes
error-read-events = llegint els esdeveniments del terminal
error-event-sources = les fonts d'esdeveniments s'han aturat

sub-inspect = Inspecció
sub-logs = Logs
sub-history = Historial
sub-usage = Ús
sub-containers = Contenidors
sub-config = Configuració

detail-empty = Cap element seleccionat
detail-loading = Carregant...
detail-none = Res a mostrar
detail-no-logs = Encara no hi ha línies de log
detail-following = seguint
config-none = Sense etiquetes de Compose
usage-size = Mida: { $size }
usage-refs =
    { $n ->
        [one] Usat per { $n } contenidor
       *[other] Usat per { $n } contenidors
    }
usage-unavailable = no disponible
usage-unknown = El dimoni no informa de l'ús
usage-not-in-use = No és en ús: la mida d'un volum només es pot veure mentre un contenidor l'usa

error-inspect = inspeccionant l'element
error-history = llegint l'historial de la imatge
error-usage = llegint l'ús de disc
error-logs = llegint els logs

sub-stats = Estadístiques
sub-processes = Processos
stats-waiting = Esperant la primera mostra...
stats-cpu = CPU { $pct } %
stats-memory = Memòria { $used }
stats-memory-limit = Memòria { $used } / { $limit }
stats-network = Xarxa  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Disc  lectura { $read }  escriptura { $write }
link-connecting = o connectant
link-reconnecting = o reconnectant d'aquí a { $secs } s
error-stats = llegint les estadístiques
error-stopped = El contenidor no té processos perquè està aturat
error-stopped-stats = El contenidor no té estadístiques perquè està aturat
error-paused = El contenidor està pausat: no té processos ni estadístiques fins que es reprengui
error-gone = L'element ja no existeix
error-forbidden = Docker ha rebutjat la petició (permís denegat)
error-conflict = L'element és en un estat que no ho permet
error-top = llistant els processos

col-memory = MEMÒRIA

action-shell = Shell (procés nou)
action-attach = Connecta (procés principal)
action-start = Iniciar
action-stop = Aturar
action-restart = Reiniciar
action-pause = Pausar
action-unpause = Reprendre
action-web = Obre al navegador
action-remove = Esborrar
menu-title = Accions: { $name }
columns-menu-title = Columnes
columns-menu-hint = Enter mostra/amaga, Esq/Dre amplada, r restableix
confirm-title = Confirmació
alert-title = Avís
confirm-yes = Enter: confirmar
confirm-no = Esc: cancel·lar
confirm-container-shell = Obrir un shell (un procés NOU) dins el contenidor { $name }? Escriu exit per tornar.
confirm-container-attach = Connectar-se a l'entrada i la sortida del procés principal (PID 1) del contenidor { $name }? Un servei normal no hi escriu res: la pantalla en blanc no és un error.
attach-warning = Ctrl-P Ctrl-Q deslliga i el deixa en marxa. Ctrl-D o exit poden aturar el procés principal (i el contenidor).
attach-header = { $name } - procés principal. Ctrl-P Ctrl-Q per sortir.
attach-silence = Cap sortida del procés principal (és normal). Ctrl-P Ctrl-Q per sortir.
attach-no-tty = Aquest contenidor no té TTY: la sortida pot sortir sense format.
confirm-container-start = Iniciar el contenidor { $name }?
confirm-container-stop = Aturar el contenidor { $name }?
confirm-container-restart = Reiniciar el contenidor { $name }?
confirm-container-pause = Pausar el contenidor { $name }?
confirm-container-unpause = Reprendre el contenidor { $name }?
confirm-container-remove = Esborrar el contenidor { $name }? Es perden les seves dades dins del contenidor.
confirm-image-remove = Esborrar la imatge { $name }?
confirm-volume-remove = Esborrar el volum { $name }? Es perden les seves dades.
confirm-network-remove = Esborrar la xarxa { $name }?
impact-container-privileged = Aquest contenidor és PRIVILEGIAT: un shell dins té accés quasi total al host.
impact-none = No s'afecta res més.
impact-image-used =
    { $n ->
        [one] La fa servir { $n } contenidor: { $names }
       *[other] La fan servir { $n } contenidors: { $names }
    }
impact-volume-used =
    { $n ->
        [one] El munta { $n } contenidor: { $names }
       *[other] El munten { $n } contenidors: { $names }
    }
impact-network-used =
    { $n ->
        [one] Hi està connectat { $n } contenidor: { $names }
       *[other] Hi estan connectats { $n } contenidors: { $names }
    }
impact-container-service = Pertany al servei { $service }, que el pot tornar a iniciar.

filter-active = filtre: { $text }
filter-editing = filtre: { $text }_
filter-hide-stopped = aturats amagats
error-shell = No s'ha pogut obrir un shell dins el contenidor
error-attach = No s'ha pogut connectar al contenidor

tools-builder-prune = Cau de build: la no usada
tools-builder-prune-all = Cau de build: tota
tools-builder-prune-old = Cau de build: de més de 24 hores
tools-image-prune-all = Imatges sense contenidor
tools-system-prune-all = Tot el que no s'usa (system prune -a)
tools-confirm-builder-prune = Esborrar la cau de build que no usa res? (docker builder prune)
tools-confirm-builder-prune-all = Esborrar TOTA la cau de build? Les properes construccions comencen de zero. (docker builder prune -a)
tools-confirm-builder-prune-old = Esborrar la cau de build de més de 24 hores? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Esborrar totes les imatges que cap contenidor no usa, amb etiqueta o sense? (docker image prune -a)
tools-confirm-system-prune-all = Esborrar TOTS els contenidors aturats, les xarxes sense ús, les imatges sense ús i tota la cau de build? Els volums es conserven. (docker system prune -a)
tools-host-local = A: aquesta màquina
tools-host-remote = A: { $host }
tools-size = Espai a alliberar: com a mínim { $size }
tools-size-unknown = No es pot saber abans quin espai s'alliberarà.
tools-armed = AIXÒ NO ES POT DESFER. Respon sí un altre cop per executar-ho.
tools-done = Neteja feta: s'han alliberat { $size }
tools-failed = Una part de la neteja ha fallat: { $errors }

prune-menu-title = Neteja
prune-containers = Contenidors aturats
prune-images = Imatges sense usar
prune-volumes = Volums sense usar
prune-networks = Xarxes sense usar
prune-confirm-containers =
    { $n ->
        [one] Esborrar { $n } contenidor aturat?
       *[other] Esborrar { $n } contenidors aturats?
    }
prune-confirm-images =
    { $n ->
        [one] Esborrar { $n } imatge sense usar?
       *[other] Esborrar { $n } imatges sense usar?
    }
prune-confirm-volumes =
    { $n ->
        [one] Esborrar { $n } volum sense usar? Es perden les seves dades.
       *[other] Esborrar { $n } volums sense usar? Es perden les seves dades.
    }
prune-confirm-networks =
    { $n ->
        [one] Esborrar { $n } xarxa sense usar?
       *[other] Esborrar { $n } xarxes sense usar?
    }
prune-more = ... i { $n } més
prune-size = Espai a alliberar: { $size }
prune-empty-containers = No hi ha contenidors aturats per netejar.
prune-empty-images = No hi ha imatges sense usar per netejar.
prune-empty-volumes = No hi ha volums sense usar per netejar.
prune-empty-networks = No hi ha xarxes sense usar per netejar.
prune-done =
    { $n ->
        [one] S'ha esborrat { $n } element
       *[other] S'han esborrat { $n } elements
    }
prune-failed =
    { $n ->
        [one] No s'ha pogut esborrar { $n } element: { $errors }
       *[other] No s'han pogut esborrar { $n } elements: { $errors }
    }

bulk-menu-title = Accions sobre un grup
bulk-menu-intro = Triaràs un grup; l'acció afecta tots els seus contenidors.
bulk-more = ... i { $n } més
bulk-group-project = Projecte de Compose { $name } ({ $n } contenidors)
bulk-group-service = Servei de Compose { $name } ({ $n } contenidors)
bulk-group-visible = Contenidors visibles ({ $n })
bulk-stop = Atura
bulk-restart = Reinicia
bulk-pause = Pausa
bulk-unpause = Represa
bulk-remove = Esborra els aturats
bulk-confirm-stop =
    { $n ->
        [one] Aturar { $n } contenidor de { $group }?
       *[other] Aturar { $n } contenidors de { $group }?
    }
bulk-confirm-restart =
    { $n ->
        [one] Reiniciar { $n } contenidor de { $group }?
       *[other] Reiniciar { $n } contenidors de { $group }?
    }
bulk-confirm-pause =
    { $n ->
        [one] Pausar { $n } contenidor de { $group }?
       *[other] Pausar { $n } contenidors de { $group }?
    }
bulk-confirm-unpause =
    { $n ->
        [one] Reprendre { $n } contenidor de { $group }?
       *[other] Reprendre { $n } contenidors de { $group }?
    }
bulk-confirm-remove =
    { $n ->
        [one] Esborrar { $n } contenidor aturat de { $group }?
       *[other] Esborrar { $n } contenidors aturats de { $group }?
    }
bulk-note-none = Aquí no hi ha res on aplicar accions en bloc.
bulk-note-nothing = Cap contenidor del grup és en un estat on aquesta acció s'apliqui.
bulk-done =
    { $n ->
        [one] Fet a { $n } contenidor
       *[other] Fet a { $n } contenidors
    }
bulk-failed =
    { $n ->
        [one] { $n } contenidor ha fallat: { $errors }
       *[other] { $n } contenidors han fallat: { $errors }
    }

compose-title = Compose
compose-menu-title = Projecte Compose { $project }
compose-up-project = Up: tot el projecte
compose-up-service = Up: servei { $name }
compose-rebuild = Reconstrueix i up: servei { $name }
compose-restart = Reinicia: servei { $name }
compose-down = Down: tot el projecte
compose-edit = Edita el fitxer Compose
compose-edit-pick-title = Quin fitxer Compose?
compose-confirm-up-project = Aixecar tots els serveis del projecte { $project }?
compose-confirm-up-service = Aixecar el servei del projecte { $project }?
compose-confirm-rebuild = Reconstruir la imatge i recrear el servei del projecte { $project }?
compose-confirm-restart = Reiniciar el servei del projecte { $project }?
compose-confirm-down = Aturar i esborrar els contenidors i les xarxes del projecte { $project }? Els volums i les imatges es conserven.
compose-recreate = Recrea: servei { $name }
compose-down-volumes = Down i esborra els volums: tot el projecte
compose-confirm-recreate = Recrear el contenidor del servei del projecte { $project } (la mateixa imatge, sense reconstruir)?
compose-confirm-down-volumes = Aturar i esborrar els contenidors, les xarxes I ELS VOLUMS del projecte { $project }? Les dades dels volums es perden per sempre.
compose-volumes = Volums que s'esborraran ({ $n }):
compose-volumes-none = No es coneix cap volum amb nom en ús pel projecte; els volums només declarats al fitxer Compose també s'esborren.
compose-command = Ordre: { $command }
compose-running = en marxa
compose-exited = codi de sortida { $code }
compose-failed = no s'ha pogut executar: { $message }
compose-close = qualsevol tecla tanca
compose-done = Ordre de Compose acabada
compose-exit = L'ordre de Compose ha acabat amb el codi de sortida { $code }
compose-note-no-tool = Compose no és disponible: no s'ha pogut executar ni `docker compose` ni `docker-compose`.
compose-note-no-project = La selecció no té projecte de Compose (o no té servei on actuar).
compose-note-no-directory = El directori del projecte no és en aquesta màquina, així que no s'hi pot executar Compose.
compose-note-needs-files = Cal el fitxer compose, que és a l'altra màquina: aquesta acció no és disponible amb un dimoni remot.
compose-note-remote-plugin = Amb un dimoni remot només es pot usar el connector `docker compose` (no `docker-compose`).
compose-note-no-editor = No hi ha cap editor definit: defineix $VISUAL o $EDITOR.
compose-note-busy = Hi ha una ordre de Compose en marxa.
edit-not-editable = No es pot editar { $path }: { $why }

web-none = Cap port TCP publicat per obrir
web-menu-title = Obre al navegador
error-open-browser = obrint el navegador
error-config = Fitxer de configuració invàlid: { $path }
error-config-read = No es pot llegir el fitxer de configuració { $path }
config-unknown =
    { $n ->
        [one] Opció desconeguda ignorada a la configuració: { $names }
       *[other] Opcions desconegudes ignorades a la configuració: { $names }
    }

custom-confirm = Executar la comanda personalitzada { $name }?
custom-attach-note = Pren el terminal fins que acabi.
custom-done = Comanda personalitzada acabada
custom-exit = La comanda personalitzada ha acabat amb el codi de sortida { $code }

cli-help =
    bitacle-node { $version } - una interfície de terminal per a Docker

    Ús: bitacle-node [opcions]

    Opcions:
      --config <fitxer> Llegeix aquest fitxer de configuració en lloc del predeterminat
      --print-config    Mostra la configuració efectiva i surt
      --host <nom|url>  Dimoni de Docker: un nom del fitxer de servidors, o una URL (com DOCKER_HOST)
      --hosts <fitxer>  Fitxer de servidors amb noms (per defecte hosts.toml al costat de la configuració)
      --list-hosts      Mostra els servidors configurats i surt
      --color [<quan>]  Colors: auto (per defecte: terminal sense NO_COLOR ni TERM=dumb), always o never; --no-color és never
      --logs-dir <dir>  Directori on es desen els logs (absolut, sense ..; preval sobre [logs] dir)
      --lang <codi>     Llengua dels textos (preval sobre la configuració i el locale)
      --list-languages  Mostra les llengües (codi, nom propi, estat) i surt
      --status <icon|text>  Com es dibuixa l'ESTAT dels contenidors (preval sobre [ui] status)
      --theme <name>  Tema de colors: dark (per defecte), light, mono, nord, dracula, gruvbox-dark... tots al menú Y (preval sobre [theme] name)
      --theme-<name> <value>  Un color del tema, p. ex. --theme-accent cyan (nom, #RRGGBB o reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Segons entre les lectures d'estadístiques de la taula (1-3600, per defecte 5)
      --stats-detail-interval <s>  Segons entre les lectures del panell de detall (1-3600, per defecte 5)
      --stats-table / --no-stats-table  Monitoritza les columnes d'estadístiques de la taula o no
      --hide-stopped / --no-hide-stopped  Comença amb els elements aturats amagats o no
      --show-self / --no-show-self  Mostra o no el contenidor on corre bitacle-node
      --mouse / --no-mouse  Captura el ratolí o no
      --logs-timestamps / --no-logs-timestamps  Els logs comencen amb marques de temps o no
      --logs-tail <n>   Línies de log demanades primer (preval sobre [logs] tail)
      --logs-since <t>  Només logs més nous que això (30s, 10m, 2h, 1d; preval sobre [logs] since)
      --logs-timezone <name>  Fus horari de les hores dels logs (nom IANA; per defecte: TZ, si no UTC)
      --logs-timestamp-format <fmt>  Format strftime de les hores dels logs (per defecte %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Mostra o amaga les línies d'stderr dels logs
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  La cerca als logs distingeix majúscules o no
      --stats-history <n>  Mostres que es guarden per als gràfics (2-3600)
      --key <acció=tecla>  Reassigna una acció, p. ex. --key quit=ctrl+x (repetible)
      --set <clau=valor>  Qualsevol opció de la configuració, p. ex. --set logs.tail=50 (repetible)
      --save / --no-save  Recorda (o no) els canvis fets dins el programa (per defecte: els recorda)
      --reset-state     Esborra primer el fitxer dels canvis recordats
      -h, --help        Mostra aquesta ajuda i surt
      -V, --version     Mostra la versió i surt

    Les estadístiques es demanen d'un contenidor a la vegada, repartides per l'interval.
    L'opció history ([stats] history) és un nombre de mostres: els gràfics cobreixen history x interval.
cli-error-value = Valor no vàlid per a { $option }: { $why }
print-state-file = # fitxer d'estat (canvis fets dins el programa): { $path }
state-corrupt = S'ignora l'estat desat { $path }: { $message }
state-save-failed = No s'ha pogut desar l'estat: { $message }
origin-default = per defecte
origin-file = fitxer
origin-saved = desat
origin-cli = línia de comandes
cli-error-unknown = Opció desconeguda: { $option }
cli-error-missing = L'opció { $option } necessita un valor
cli-error-lang = Llengua no admesa { $lang } (admeses: { $supported })
cli-error-interval = Nombre de segons no vàlid: { $value } (usa 1-3600; s'admeten decimals)

search-count =
    { $total ->
        [0] Cap coincidència
       *[other] { $current }/{ $total }
    }
search-prev = < anterior
search-next = següent >

action-save-logs = Desa els logs
save-logs-done = Logs desats a { $path }
save-logs-failed = No s'han pogut desar els logs: { $message }
save-logs-none = Obre els logs (d) per desar-los
save-logs-no-dir = Sense directori de dades: defineix HOME o XDG_DATA_HOME
filter-field-all = tot
filter-field-name = nom
filter-field-image = imatge
filter-field-status = estat
filter-field-ports = ports
key-filter-field = canvia el camp del filtre
jump-none = Cap { $kind } relacionat amb { $name }

help-context-status = Símbols d'estat (columna ESTAT; símbols ASCII normals)
status-help-running = en marxa (verd)
status-help-unhealthy = en marxa però no saludable (vermell)
status-help-starting = en marxa, comprovació de salut començant (groc)
status-help-paused = pausat (groc)
status-help-restarting = reiniciant (groc)
status-help-created = creat, mai iniciat (gris)
status-help-exited = aturat: gris si el codi és 0, vermell amb el codi si no (x 137 | 5 min)
status-help-dead = mort (vermell)
status-unit-second = s
status-unit-minute = min
status-unit-hour = h
status-unit-day = d
status-unit-week = set
status-unit-month = mes
status-unit-year = a
status-under-second = <1 s
cli-error-status = --status no vàlid: { $value } (usa icon o text)
cli-error-color = --color no vàlid: { $value } (usa auto, always o never)

error-host-tls = Aquesta versió de bitacle-node no pot usar TLS (https:// o DOCKER_TLS_VERIFY) per a { $host }: usa ssh:// o un tcp:// simple en una xarxa de confiança.
error-host-scheme = El host de Docker { $host } no és admès: usa unix://, tcp://, http:// o ssh://.
error-unreachable = No es pot arribar al dimoni de Docker: comprova el host, la xarxa, que estigui en marxa i, per a ssh://, que `ssh` entri sense demanar res
error-socket-permission = Sense permís per usar el socket de Docker: potser el teu usuari no és al grup docker
error-timeout = El dimoni de Docker no ha respost a temps
help-remote-heading = Dimoni de Docker remot
help-remote-custom = Les ordres personalitzades s'executen en AQUESTA màquina, no en la remota.
help-remote-compose = Compose: en remot només funcionen restart i down (els fitxers són a l'altra màquina, i per això tampoc no hi ha «Edita el fitxer Compose»).
custom-remote-note = S'executa en aquesta màquina, no en el dimoni remot.
compose-remote-target = Al dimoni remot { $host }

error-hosts = Fitxer de servidors invàlid: { $path }
error-hosts-read = No es pot llegir el fitxer de servidors { $path }
error-host-unknown = Servidor desconegut: { $name }. Disponibles: { $available }
hosts-unknown = Clau desconeguda ignorada al fitxer de servidors: { $key }
hosts-permissions = Permisos massa oberts a { $path } (mode { $mode })
print-hosts-file = # fitxer de servidors: { $path }
print-host = # servidor: { $name } { $url }

key-settings = edita servidors / configuració
key-theme = tema de colors
key-hosts = connecta a un altre servidor
key-menu = menú
settings-menu-title = Edita
settings-edit-hosts = Edita els servidors (hosts.toml)
settings-language = Llengua
settings-theme = Tema
language-menu-title = Llengua
theme-menu-title = Tema de colors
hosts-menu-title = Servidors
main-menu-title = Menú
language-saved = Llengua desada; canvia en reiniciar bitacle-node.
settings-edit-config = Edita la configuració (config.toml)
settings-invalid-title = El fitxer no és vàlid
settings-edit-again = Torna a editar
settings-discard = Descarta els canvis
settings-hosts-applied = Servidors recarregats: { $n ->
    [one] { $n } servidor
   *[other] { $n } servidors
}.
settings-hosts-restart = El servidor en ús ha canviat: reinicia bitacle-node per connectar-t'hi.
settings-config-applied = Configuració recarregada.
settings-config-restart = Recàrrega feta; l'idioma només canvia en reiniciar bitacle-node.
settings-failed = No s'ha pogut obrir l'editor: { $message }
template-hosts =
    # Servidors Docker amb nom: s'usen amb --host NOM.
    # Aquest fitxer és privat (mode 600). No posis mai una contrasenya en una URL.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Producció"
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
    # Configuració de bitacle-node. Totes les línies són opcionals; la línia de comandes té prioritat.
    #
    # language = "ca"
    # hide_stopped = false
    # show_self = false
    # mouse = true
    # color = "auto"   # auto, always o never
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
settings-no-path = No hi ha lloc per a aquest fitxer: defineix $HOME o $XDG_CONFIG_HOME.

# Menú d'un element (teclat x, clic dret)
action-compose = Compose...
action-bulk = Accions de grup...
action-tools = Eines...
action-jump = Mostra { $kind } relacionats
action-copy-id = Copia l'ID
action-copy-name = Copia el nom
action-copy-image = Copia la imatge (repo:tag)
action-filter-by = Filtra per { $value }
menu-empty = Cap acció per a aquest element
copied = Copiat al porta-retalls (cal que el terminal suporti OSC 52)

action-alias = Edita l'etiqueta
alias-editing = Etiqueta: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = canvia l'etiqueta de l'element
key-columns = mostra, amaga i redimensiona columnes
enter-no-containers = Cap contenidor usa aquest element
enter-no-volumes = Aquest contenidor no té cap volum

help-state-on = sí
help-state-off = no
key-settings-where = Configuració: la tecla d'edició de dalt ({ $key }) obre la configuració i els servidors; allà es poden reassignar les tecles.
history-size = MIDA
history-command = ORDRE
sub-project-logs = Logs del projecte
processes-container = CONTENIDOR
key-stderr = mostra/amaga les línies d'stderr
key-search-case = cerca: distingeix majúscules sí/no
key-scroll-horizontal = desplaça horitzontalment
logs-format-invalid = Format de marca de temps no vàlid { $format }; s'usa el per defecte
