# Textos de bitacle-node, galego.

tab-images = Imaxes
tab-services = Servizos
tab-containers = Contedores
tab-volumes = Volumes
tab-networks = Redes

col-tags = ETIQUETAS
col-size = TAMAÑO
col-used-by = USADO POR
col-project = PROXECTO
col-service = SERVIZO
col-running = EN EXECUCIÓN
col-name = NOME
col-image = IMAXE
col-status = ESTADO
col-ports = PORTOS
col-driver = CONTROLADOR
col-scope = ÁMBITO
col-containers = CONTEDORES

title-running =
    { $n ->
        [one] { $n } contedor en execución
       *[other] { $n } contedores en execución
    }
host-local = local

help-title = Axuda
help-close = Pechar
button-accept = Aceptar
button-cancel = Cancelar
help-context-global = Global
help-context-tables = Táboas
help-context-detail = Panel de detalle e rexistros
help-context-menus = Menús e confirmacións
help-context-mouse = Rato
key-help = axuda
key-quit = saír
key-quit-ctrl = saír (tamén escribindo ou nunha xanela emerxente)
key-tabs = lapelas
key-tab-step = lapela anterior / seguinte
key-back = atrás
key-actions = accións
key-bulk = accións en grupo
key-bulk-example = Accións en grupo ({ $key }): aplica unha acción a todo un grupo de contedores, p. ex. parar todos os contedores do proxecto X.
key-compose = compose
key-rebuild = reconstruír
key-prune = ferramentas de limpeza
key-shell = shell (novo proceso)
key-web = web
key-attach = conectar (proceso principal)
key-timestamps = marcas de tempo
key-mouse = rato
key-redraw = redebuxar a pantalla
key-move = moverse
key-move-fast = movemento rápido (10 liñas)
key-first-last = primeira / última fila
key-follow = seguir
key-jump-images = imaxes relacionadas
key-jump-services = servizos relacionados
key-jump-containers = contedores relacionados
key-jump-volumes = volumes relacionados
key-jump-networks = redes relacionadas
key-sort = ordenar
key-unsort = desfacer a orde
key-filter = filtrar
key-hide-stopped = agochar os parados
key-clear-filter = quitar o filtro
key-view = vista
key-subview = subvista anterior / seguinte
key-subview-direct = subvista por número
key-subview-to = subvista: { $prev } > { $next }
key-focus = foco
key-leave-focus = saír do foco
key-size = tamaño do panel
key-hide-panel = agochar o panel
key-scroll = desprazar
key-top-bottom = comezo / final (co foco)
key-search = buscar nos rexistros (co foco)
key-next-match = coincidencia seguinte/anterior
key-save-logs = gardar os rexistros
key-save-logs-note = Ao gardar escríbense as liñas que ten o panel (non todo o historial) nun ficheiro novo en ~/.local/share/bitacle-node/logs (ou [logs] dir); nunca se sobrescribe nada
key-stats-note = As estatísticas lense cada interval segundos (stats interval e detail_interval, 5 por defecto); as gráficas conservan history mostras, polo que cobren history x interval segundos
key-menu-move = moverse polo menú
key-menu-choose = escoller
key-menu-confirm = confirmar o botón co foco (o destrutivo comeza en Non)
key-menu-cancel = cancelar (tamén n); Tab ou frechas: cambiar de botón
mouse-tab = Clic nunha lapela: abrila
mouse-row = Clic nunha fila: seleccionala
mouse-double = Dobre clic nunha fila: seguila (Enter)
mouse-wheel = Roda: moverse pola táboa, desprazar o panel ou esta axuda
mouse-header = Clic no título dunha columna: ordenar por ela
mouse-path = Clic nun anaco do camiño do título: volver a el
mouse-subview = Clic nunha vista do panel: amosala
mouse-border = Arrastrar a beira do panel: cambiarlle o tamaño
mouse-filter = Clic no filtro: escribir nel
mouse-search = Clic na barra de busca ou nas súas frechas: escribir ou pasar polas coincidencias
mouse-right = Clic dereito nunha fila: menú de accións para ela
mouse-menu = Clic nunha opción dun menú ou en Si / Non: escollela
mouse-help = Clic fóra desta xanela ou en Pechar: pechala
mouse-toggle = { $key } desactiva o rato para seleccionar texto (ou Shift + arrastrar)
mouse-off = rato desactivado ({ $key } actívao)
error-line = erro: { $message }

error-docker-timeout = Docker non respondeu en { $secs } s
error-connect = conectando co daemon de Docker
error-list-containers = listando os contedores
error-list-images = listando as imaxes
error-list-volumes = listando os volumes
error-list-networks = listando as redes
error-read-events = lendo os eventos do terminal
error-event-sources = as fontes de eventos pararon

sub-inspect = Inspeccionar
sub-logs = Rexistros
sub-history = Historial
sub-usage = Uso
sub-containers = Contedores
sub-config = Configuración

detail-empty = Nada seleccionado
detail-loading = Cargando...
detail-none = Nada que amosar
detail-no-logs = Aínda non hai liñas de rexistro
detail-following = seguindo
config-none = Sen etiquetas de Compose
usage-size = Tamaño: { $size }
usage-refs =
    { $n ->
        [one] Usado por { $n } contedor
       *[other] Usado por { $n } contedores
    }
usage-unavailable = non dispoñible
usage-unknown = O daemon non informa do uso
usage-not-in-use = Sen usar: o tamaño dun volume só se pode ler mentres un contedor o usa

error-inspect = inspeccionando o elemento
error-history = lendo o historial da imaxe
error-usage = lendo o uso de disco
error-logs = lendo os rexistros

sub-stats = Estatísticas
sub-processes = Procesos
stats-waiting = Agardando a primeira mostra...
stats-cpu = CPU { $pct } %
stats-memory = Memoria { $used }
stats-memory-limit = Memoria { $used } / { $limit }
stats-network = Rede  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Disco  lectura { $read }  escritura { $write }
link-connecting = o conectando
link-reconnecting = o reconectando en { $secs } s
error-stats = lendo as estatísticas
error-stopped = O contedor non ten procesos porque está parado
error-stopped-stats = O contedor non ten estatísticas porque está parado
error-paused = O contedor está en pausa: non ten procesos nin estatísticas ata que se retome
error-gone = O elemento xa non existe
error-forbidden = Docker rexeitou a petición (permiso denegado)
error-conflict = O elemento está nun estado que non o permite
error-top = listando os procesos

col-memory = MEMORIA

action-shell = Shell (novo proceso)
action-attach = Conectar (proceso principal)
action-start = Iniciar
action-stop = Parar
action-restart = Reiniciar
action-pause = Pausar
action-unpause = Retomar
action-web = Abrir no navegador
action-remove = Eliminar
menu-title = Accións: { $name }
columns-menu-title = Columnas
columns-menu-hint = Enter amosar/agochar, Esquerda/Dereita largura, r restablecer
confirm-title = Confirmar
alert-title = Aviso
confirm-yes = Enter: confirmar
confirm-no = Esc: cancelar
confirm-container-shell = Abrir unha shell (un proceso NOVO) no contedor { $name }? Escribe exit para volver.
confirm-container-attach = Conectar á entrada e á saída do proceso principal (PID 1) do contedor { $name }? Un servizo normal non escribe nada aí: unha pantalla en branco non é un erro.
attach-warning = Ctrl-P Ctrl-Q solta e deixa o contedor en execución. Ctrl-D ou exit poden parar o proceso principal (e o contedor).
attach-header = { $name } - proceso principal. Ctrl-P Ctrl-Q para saír.
attach-silence = O proceso principal non ten saída (é normal). Ctrl-P Ctrl-Q para saír.
attach-no-tty = Este contedor non ten TTY: a saída pode verse sen formato.
confirm-container-start = Iniciar o contedor { $name }?
confirm-container-stop = Parar o contedor { $name }?
confirm-container-restart = Reiniciar o contedor { $name }?
confirm-container-pause = Pausar o contedor { $name }?
confirm-container-unpause = Retomar o contedor { $name }?
confirm-container-remove = Eliminar o contedor { $name }? Perderanse os seus datos dentro do contedor.
confirm-image-remove = Eliminar a imaxe { $name }?
confirm-volume-remove = Eliminar o volume { $name }? Perderanse os seus datos.
confirm-network-remove = Eliminar a rede { $name }?
impact-container-privileged = Este contedor é PRIVILEXIADO: unha shell nel ten acceso case total ao host.
impact-none = Non se ve afectado nada máis.
impact-image-used =
    { $n ->
        [one] Usada por { $n } contedor: { $names }
       *[other] Usada por { $n } contedores: { $names }
    }
impact-volume-used =
    { $n ->
        [one] Montado por { $n } contedor: { $names }
       *[other] Montado por { $n } contedores: { $names }
    }
impact-network-used =
    { $n ->
        [one] Conectada a { $n } contedor: { $names }
       *[other] Conectada a { $n } contedores: { $names }
    }
impact-container-service = Pertence ao servizo { $service }, que pode volver iniciala.

filter-active = filtro: { $text }
filter-editing = filtro: { $text }_
filter-hide-stopped = parados agochados
error-shell = Non se puido abrir unha shell no contedor
error-attach = Non se puido conectar ao contedor

tools-builder-prune = Caché de compilación: sen usar
tools-builder-prune-all = Caché de compilación: toda
tools-builder-prune-old = Caché de compilación: de máis de 24 horas
tools-image-prune-all = Imaxes sen contedor
tools-system-prune-all = Todo o que non se usa (system prune -a)
tools-confirm-builder-prune = Eliminar a caché de compilación que non usa ninguén? (docker builder prune)
tools-confirm-builder-prune-all = Eliminar TODA a caché de compilación? As próximas compilacións comezarán de cero. (docker builder prune -a)
tools-confirm-builder-prune-old = Eliminar a caché de compilación de máis de 24 horas? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Eliminar todas as imaxes que non usa ningún contedor, con etiqueta ou sen ela? (docker image prune -a)
tools-confirm-system-prune-all = Eliminar TODOS os contedores parados, as redes sen usar, as imaxes sen usar e toda a caché de compilación? Os volumes consérvanse. (docker system prune -a)
tools-host-local = En: esta máquina
tools-host-remote = En: { $host }
tools-size = Espazo que se liberará: polo menos { $size }
tools-size-unknown = O espazo que se liberará non se coñece de antemán.
tools-armed = ISTO NON SE PODE DESFACER. Preme si outra vez para executalo.
tools-done = Limpeza feita: { $size } liberados
tools-failed = Parte da limpeza fallou: { $errors }

prune-menu-title = Limpar
prune-containers = Contedores parados
prune-images = Imaxes sen usar
prune-volumes = Volumes sen usar
prune-networks = Redes sen usar
prune-confirm-containers =
    { $n ->
        [one] Eliminar { $n } contedor parado?
       *[other] Eliminar { $n } contedores parados?
    }
prune-confirm-images =
    { $n ->
        [one] Eliminar { $n } imaxe sen usar?
       *[other] Eliminar { $n } imaxes sen usar?
    }
prune-confirm-volumes =
    { $n ->
        [one] Eliminar { $n } volume sen usar? Perderanse os seus datos.
       *[other] Eliminar { $n } volumes sen usar? Perderanse os seus datos.
    }
prune-confirm-networks =
    { $n ->
        [one] Eliminar { $n } rede sen usar?
       *[other] Eliminar { $n } redes sen usar?
    }
prune-more = ... e { $n } máis
prune-size = Espazo que se liberará: { $size }
prune-empty-containers = Non hai contedores parados que limpar.
prune-empty-images = Non hai imaxes sen usar que limpar.
prune-empty-volumes = Non hai volumes sen usar que limpar.
prune-empty-networks = Non hai redes sen usar que limpar.
prune-done =
    { $n ->
        [one] Eliminouse { $n } elemento
       *[other] Elimináronse { $n } elementos
    }
prune-failed =
    { $n ->
        [one] Non se puido eliminar { $n } elemento: { $errors }
       *[other] Non se puideron eliminar { $n } elementos: { $errors }
    }

bulk-menu-title = Accións en grupo
bulk-menu-intro = Escollerás un grupo; a acción afecta a todos os seus contedores.
bulk-more = ... e { $n } máis
bulk-group-project = Proxecto Compose { $name } ({ $n } contedores)
bulk-group-service = Servizo Compose { $name } ({ $n } contedores)
bulk-group-visible = Contedores visibles ({ $n })
bulk-stop = Parar
bulk-restart = Reiniciar
bulk-pause = Pausar
bulk-unpause = Retomar
bulk-remove = Eliminar os parados
bulk-confirm-stop =
    { $n ->
        [one] Parar { $n } contedor de { $group }?
       *[other] Parar { $n } contedores de { $group }?
    }
bulk-confirm-restart =
    { $n ->
        [one] Reiniciar { $n } contedor de { $group }?
       *[other] Reiniciar { $n } contedores de { $group }?
    }
bulk-confirm-pause =
    { $n ->
        [one] Pausar { $n } contedor de { $group }?
       *[other] Pausar { $n } contedores de { $group }?
    }
bulk-confirm-unpause =
    { $n ->
        [one] Retomar { $n } contedor de { $group }?
       *[other] Retomar { $n } contedores de { $group }?
    }
bulk-confirm-remove =
    { $n ->
        [one] Eliminar { $n } contedor parado de { $group }?
       *[other] Eliminar { $n } contedores parados de { $group }?
    }
bulk-note-none = Aquí non hai nada ao que aplicar accións en grupo.
bulk-note-nothing = Ningún contedor do grupo está nun estado ao que se aplique esta acción.
bulk-done =
    { $n ->
        [one] Feito en { $n } contedor
       *[other] Feito en { $n } contedores
    }
bulk-failed =
    { $n ->
        [one] Fallou { $n } contedor: { $errors }
       *[other] Fallaron { $n } contedores: { $errors }
    }

compose-title = Compose
compose-menu-title = Proxecto Compose { $project }
compose-up-project = Up: todo o proxecto
compose-up-service = Up: servizo { $name }
compose-rebuild = Reconstruír e up: servizo { $name }
compose-restart = Reiniciar: servizo { $name }
compose-down = Down: todo o proxecto
compose-edit = Editar o ficheiro de Compose
compose-edit-pick-title = Que ficheiro de Compose?
compose-confirm-up-project = Iniciar todos os servizos do proxecto { $project }?
compose-confirm-up-service = Iniciar o servizo do proxecto { $project }?
compose-confirm-rebuild = Reconstruír a imaxe e recrear o servizo do proxecto { $project }?
compose-confirm-restart = Reiniciar o servizo do proxecto { $project }?
compose-confirm-down = Parar e eliminar os contedores e as redes do proxecto { $project }? Os volumes e as imaxes consérvanse.
compose-recreate = Recrear: servizo { $name }
compose-down-volumes = Down e borrar os volumes: todo o proxecto
compose-confirm-recreate = Recrear o contedor do servizo do proxecto { $project } (a mesma imaxe, sen reconstruír)?
compose-confirm-down-volumes = Parar e eliminar os contedores, as redes E OS VOLUMES do proxecto { $project }? Os datos dos volumes perdéronse para sempre.
compose-volumes = Volumes que se borrarán ({ $n }):
compose-volumes-none = Non se coñece ningún volume con nome en uso polo proxecto; os volumes só declarados no ficheiro Compose tamén se borran.
compose-command = Comando: { $command }
compose-running = en execución
compose-exited = código de saída { $code }
compose-failed = non se puido executar: { $message }
compose-close = calquera tecla pecha
compose-done = O comando de Compose rematou
compose-exit = O comando de Compose rematou co código de saída { $code }
compose-note-no-tool = Compose non está dispoñible: non se puido executar nin `docker compose` nin `docker-compose`.
compose-note-no-project = A selección non ten proxecto Compose (nin servizo sobre o que actuar).
compose-note-no-directory = O directorio do proxecto non está nesta máquina, así que non se pode executar Compose para el.
compose-note-needs-files = O ficheiro de Compose está na outra máquina, así que esta acción non está dispoñible cun daemon remoto.
compose-note-remote-plugin = Cun daemon remoto só se pode usar o complemento `docker compose` (non `docker-compose`).
compose-note-no-editor = Non hai editor definido: define $VISUAL ou $EDITOR.
compose-note-busy = Aínda hai un comando de Compose en execución.
edit-not-editable = Non se pode editar { $path }: { $why }

web-none = Non hai ningún porto TCP publicado que abrir
web-menu-title = Abrir no navegador
error-open-browser = abrindo o navegador
error-config = Ficheiro de configuración non válido { $path }
error-config-read = Non se pode ler o ficheiro de configuración { $path }
config-unknown =
    { $n ->
        [one] Ignorouse unha opción descoñecida na configuración: { $names }
       *[other] Ignoráronse opcións descoñecidas na configuración: { $names }
    }

custom-confirm = Executar o comando personalizado { $name }?
custom-attach-note = Toma o control do terminal ata que remata.
custom-done = O comando personalizado rematou
custom-exit = O comando personalizado rematou co código de saída { $code }

cli-help =
    bitacle-node { $version } - unha interface de terminal para Docker

    Uso: bitacle-node [opcións]

    Opcións:
      --config <file>   Le este ficheiro de configuración en vez do predeterminado
      --print-config    Amosa a configuración efectiva e sae
      --host <name|url> Daemon de Docker: un nome do ficheiro de servidores ou un URL (como DOCKER_HOST)
      --hosts <file>    Ficheiro de servidores con nome (por defecto: hosts.toml xunto á configuración)
      --list-hosts      Lista os servidores configurados e sae
      --color [<when>]  Cores: auto (por defecto: un terminal sen NO_COLOR nin TERM=dumb), always ou never; --no-color é never
      --logs-dir <dir>  Directorio onde van os rexistros gardados (absoluto, sen ..; anula [logs] dir)
      --lang <code>     Idioma dos textos (anula a configuración e a configuración rexional)
      --list-languages  Lista os idiomas (código, nome propio, estado) e sae
      --status <icon|text>  Como se debuxa o ESTADO do contedor (anula [ui] status)
      --theme <name>  Tema de cores: dark (por defecto), light, mono, nord, dracula, gruvbox-dark... todos no menú Y (anula [theme] name)
      --theme-<name> <value>  Unha cor do tema, p. ex. --theme-accent cyan (nome, #RRGGBB ou reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Segundos entre as lecturas de estatísticas da táboa (1-3600, por defecto 5)
      --stats-detail-interval <s>  Segundos entre as lecturas de estatísticas do detalle (1-3600, por defecto 5)
      --stats-table / --no-stats-table  Monitorizar ou non as columnas de estatísticas da táboa
      --hide-stopped / --no-hide-stopped  Comezar ou non cos elementos parados agochados
      --show-self / --no-show-self  Amosar ou non o contedor onde corre bitacle-node
      --mouse / --no-mouse  Capturar ou non o rato
      --logs-timestamps / --no-logs-timestamps  Os rexistros comezan ou non con marcas de tempo
      --logs-tail <n>   Liñas de rexistro pedidas ao principio (anula [logs] tail)
      --logs-since <t>  Só rexistros máis novos que isto (30s, 10m, 2h, 1d; anula [logs] since)
      --logs-timezone <name>  Fuso horario das horas dos logs (nome IANA; por defecto: TZ, se non UTC)
      --logs-timestamp-format <fmt>  Formato strftime das horas dos logs (por defecto %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Amosa ou agocha as liñas de stderr dos logs
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  A busca nos logs distingue maiúsculas ou non
      --stats-history <n>  Mostras conservadas para as gráficas (2-3600)
      --key <action=key>  Reasigna unha acción, p. ex. --key quit=ctrl+x (repetible)
      --set <key=value>  Calquera opción da configuración, p. ex. --set logs.tail=50 (repetible)
      --save / --no-save  Lembrar (ou non) os cambios feitos dentro do programa (por defecto: lembrar)
      --reset-state     Elimina primeiro o ficheiro de cambios lembrados
      -h, --help        Amosa esta axuda e sae
      -V, --version     Amosa a versión e sae

    As estatísticas pídense contedor a contedor, repartidas ao longo do intervalo.
    A opción de historial ([stats] history) é un número de mostras: as gráficas cobren history x interval.
cli-error-value = Valor non válido para { $option }: { $why }
print-state-file = # ficheiro de estado (cambios feitos dentro do programa): { $path }
state-corrupt = Ignorando o estado gardado { $path }: { $message }
state-save-failed = Non se puido gardar o estado: { $message }
origin-default = por defecto
origin-file = ficheiro
origin-saved = gardado
origin-cli = liña de comandos
cli-error-unknown = Opción descoñecida: { $option }
cli-error-missing = A opción { $option } necesita un valor
cli-error-lang = Idioma non admitido { $lang } (usa un de: { $supported })
cli-error-interval = Número de segundos non válido: { $value } (usa 1-3600; admítense decimais)

search-count =
    { $total ->
        [0] Sen coincidencias
       *[other] { $current }/{ $total }
    }
search-prev = < anterior
search-next = seguinte >

action-save-logs = Gardar os rexistros
save-logs-done = Rexistros gardados en { $path }
save-logs-failed = Non se puideron gardar os rexistros: { $message }
save-logs-none = Abre os rexistros (d) para gardalos
save-logs-no-dir = Non hai directorio de datos: define HOME ou XDG_DATA_HOME
filter-field-all = todo
filter-field-name = nome
filter-field-image = imaxe
filter-field-status = estado
filter-field-ports = portos
key-filter-field = cambiar o campo do filtro
jump-none = Non hai { $kind } relacionados con { $name }

help-context-status = Símbolos de estado (columna ESTADO; símbolos ASCII sinxelos)
status-help-running = en execución (verde)
status-help-unhealthy = en execución pero non saudable (vermello)
status-help-starting = en execución, comprobación de saúde iniciándose (amarelo)
status-help-paused = en pausa (amarelo)
status-help-restarting = reiniciándose (amarelo)
status-help-created = creado, nunca iniciado (gris)
status-help-exited = rematado: gris se o código é 0, vermello co código noutro caso (x 137 | 5 min)
status-help-dead = morto (vermello)
status-unit-second = s
status-unit-minute = min
status-unit-hour = h
status-unit-day = d
status-unit-week = sem
status-unit-month = mes
status-unit-year = a
status-under-second = <1 s
cli-error-status = --status non válido: { $value } (usa icon ou text)
cli-error-color = --color non válido: { $value } (usa auto, always ou never)

error-host-tls = Esta compilación de bitacle-node non pode usar TLS (https:// ou DOCKER_TLS_VERIFY) para { $host }: usa ssh:// ou un tcp:// simple nunha rede de confianza.
error-host-scheme = O host de Docker { $host } non é compatible: usa unix://, tcp://, http:// ou ssh://.
error-unreachable = Non se pode contactar co daemon de Docker: comproba o host, a rede, que estea en execución e, para ssh://, que `ssh` poida iniciar sesión sen preguntar
error-socket-permission = Sen permiso para usar o socket de Docker: probablemente o teu usuario non está no grupo docker
error-timeout = O daemon de Docker non respondeu a tempo
help-remote-heading = Daemon de Docker remoto
help-remote-custom = Os comandos personalizados execútanse NESTA máquina, non na remota.
help-remote-compose = Compose: só funcionan en remoto reiniciar e down (os ficheiros están na outra máquina, así que tampouco hai «Editar o ficheiro de Compose»).
custom-remote-note = Execútase nesta máquina, non no daemon remoto.
compose-remote-target = No daemon remoto { $host }

error-hosts = Ficheiro de servidores non válido { $path }
error-hosts-read = Non se pode ler o ficheiro de servidores { $path }
error-host-unknown = Servidor descoñecido { $name }. Dispoñibles: { $available }
hosts-unknown = Ignorouse unha chave descoñecida no ficheiro de servidores: { $key }
hosts-permissions = Permisos demasiado abertos en { $path } (modo { $mode })
print-hosts-file = # ficheiro de servidores: { $path }
print-host = # servidor: { $name } { $url }

key-settings = editar servidores / axustes
key-theme = tema de cores
key-hosts = conectar a outro servidor
key-menu = menú
settings-menu-title = Editar
settings-edit-hosts = Editar os servidores (hosts.toml)
settings-edit-config = Editar a configuración (config.toml)
settings-language = Idioma
settings-theme = Tema
language-menu-title = Idioma
theme-menu-title = Tema de cores
hosts-menu-title = Servidores
main-menu-title = Menú
language-saved = Idioma gardado; cambiará despois de reiniciar bitacle-node.
settings-invalid-title = O ficheiro non é válido
settings-edit-again = Editar de novo
settings-discard = Descartar os meus cambios
settings-hosts-applied = Servidores recargados: { $n ->
    [one] { $n } servidor
   *[other] { $n } servidores
}.
settings-hosts-restart = O servidor en uso cambiou: reinicia bitacle-node para conectar con el.
settings-config-applied = Configuración recargada.
settings-config-restart = Recarga feita; o idioma só cambia despois de reiniciar bitacle-node.
settings-failed = Non se puido abrir o editor: { $message }
template-hosts =
    # Servidores Docker con nome: úsaos con --host NOME.
    # Este ficheiro é privado para ti (modo 600). Nunca poñas un contrasinal nun URL.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Produción"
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
    # Configuración de bitacle-node. Todas as liñas son opcionais; un valor aquí é anulado pola liña de comandos.
    #
    # language = "en"
    # hide_stopped = false
    # show_self = false
    # mouse = true
    # color = "auto"   # auto, always ou never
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
settings-no-path = Non hai lugar para este ficheiro: define $HOME ou $XDG_CONFIG_HOME.

# Menú dun elemento (teclado x, clic dereito)
action-compose = Compose...
action-bulk = Accións en grupo...
action-tools = Ferramentas...
action-jump = Amosar { $kind } relacionados
action-copy-id = Copiar o ID
action-copy-name = Copiar o nome
action-copy-image = Copiar a imaxe (repo:tag)
action-filter-by = Filtrar por { $value }
menu-empty = Non hai accións para este elemento
copied = Copiado ao portapapeis (require compatibilidade con OSC 52 no terminal)

action-alias = Editar a etiqueta
alias-editing = Etiqueta: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = cambiar a etiqueta do elemento
key-columns = amosar, agochar e redimensionar columnas
enter-no-containers = Ningún contedor usa este elemento
enter-no-volumes = Este contedor non ten volumes

help-state-on = activado
help-state-off = desactivado
key-settings-where = Axustes: a tecla de editar de arriba ({ $key }) abre a configuración e os servidores; alí pódense reasignar as teclas.
history-size = TAMAÑO
history-command = COMANDO
sub-project-logs = Logs do proxecto
processes-container = CONTEDOR
key-stderr = amosar/agochar liñas de stderr
key-search-case = busca: distinguir maiúsculas si/non
key-scroll-horizontal = desprazar horizontalmente
logs-format-invalid = Formato de marca de tempo non válido { $format }; úsase o predeterminado
