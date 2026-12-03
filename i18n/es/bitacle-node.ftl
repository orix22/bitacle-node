# Textos de bitacle-node, español.

tab-images = Imágenes
tab-services = Servicios
tab-containers = Contenedores
tab-volumes = Volúmenes
tab-networks = Redes

col-tags = ETIQUETAS
col-size = TAMAÑO
col-used-by = USADO POR
col-project = PROYECTO
col-service = SERVICIO
col-running = EN EJECUCIÓN
col-name = NOMBRE
col-image = IMAGEN
col-status = ESTADO
col-ports = PUERTOS
col-driver = CONTROLADOR
col-scope = ÁMBITO
col-containers = CONTENEDORES

title-running =
    { $n ->
        [one] { $n } contenedor en ejecución
       *[other] { $n } contenedores en ejecución
    }
host-local = local

help-title = Ayuda
help-close = Cerrar
button-accept = Aceptar
button-cancel = Cancelar
help-context-global = General
help-context-tables = Tablas
help-context-detail = Panel de detalle y logs
help-context-menus = Menús y confirmaciones
help-context-mouse = Ratón
key-help = ayuda
key-quit = salir
key-quit-ctrl = salir (también al escribir o con una ventana abierta)
key-tabs = pestañas
key-tab-step = pestaña anterior / siguiente
key-back = atrás
key-actions = acciones
key-bulk = acciones de grupo
key-bulk-example = Acciones de grupo ({ $key }): una acción sobre todo un grupo de contenedores, p. ej. detener todos los contenedores del proyecto X.
key-compose = compose
key-rebuild = reconstruir
key-prune = herramientas de limpieza
key-shell = shell (proceso nuevo)
key-web = web
key-attach = conectar (proceso principal)
key-timestamps = marcas de tiempo
key-mouse = ratón
key-redraw = redibujar la pantalla
key-move = mover
key-move-fast = movimiento rápido (10 líneas)
key-first-last = primera / última fila
key-follow = seguir
key-jump-images = imágenes relacionadas
key-jump-services = servicios relacionados
key-jump-containers = contenedores relacionados
key-jump-volumes = volúmenes relacionados
key-jump-networks = redes relacionadas
key-sort = ordenar
key-unsort = quitar el orden
key-filter = filtrar
key-hide-stopped = ocultar detenidos
key-clear-filter = quitar el filtro
key-view = vista
key-subview = subvista anterior / siguiente
key-subview-direct = subvista por número
key-subview-to = subvista: { $prev } > { $next }
key-focus = foco
key-leave-focus = salir del foco
key-size = tamaño del panel
key-hide-panel = ocultar el panel
key-scroll = desplazar
key-top-bottom = inicio / final (con el foco)
key-search = buscar en los logs (con el foco)
key-next-match = coincidencia siguiente/anterior
key-save-logs = guardar los logs
key-save-logs-note = Guardar escribe las líneas que tiene el panel (no todo el historial) en un archivo nuevo en ~/.local/share/bitacle-node/logs (o [logs] dir); nunca se sobrescribe nada
key-stats-note = Las estadísticas se leen cada interval segundos (stats interval y detail_interval, 5 por defecto); los gráficos guardan history muestras, así que cubren history x interval segundos
key-menu-move = moverse por el menú
key-menu-choose = elegir
key-menu-confirm = confirmar el botón marcado (en las acciones destructivas empieza en No)
key-menu-cancel = cancelar (también n); Tab o flechas: cambiar de botón
mouse-tab = Clic en una pestaña: la abre
mouse-row = Clic en una fila: la selecciona
mouse-double = Doble clic en una fila: la sigue (Enter)
mouse-wheel = Rueda: se mueve por la tabla, desplaza el panel o esta ayuda
mouse-header = Clic en el título de una columna: ordena por ella
mouse-path = Clic en un trozo de la ruta del título: vuelve a él
mouse-subview = Clic en una vista del panel: la muestra
mouse-border = Arrastrar el borde del panel: cambia su tamaño
mouse-filter = Clic en el filtro: se escribe en él
mouse-search = Clic en la barra de búsqueda o en sus flechas: escribe o salta entre coincidencias
mouse-right = Clic derecho en una fila: menú de acciones
mouse-menu = Clic en una opción de un menú o en Sí / No: la elige
mouse-help = Clic fuera de esta ventana o en Cerrar: la cierra
mouse-toggle = { $key } desactiva el ratón para seleccionar texto (o Shift + arrastrar)
mouse-off = ratón desactivado ({ $key } lo activa)
error-line = error: { $message }

error-docker-timeout = Docker no ha respondido en { $secs } s
error-connect = conectando con el demonio de Docker
error-list-containers = listando los contenedores
error-list-images = listando las imágenes
error-list-volumes = listando los volúmenes
error-list-networks = listando las redes
error-read-events = leyendo los eventos del terminal
error-event-sources = las fuentes de eventos se han detenido

sub-inspect = Inspección
sub-logs = Logs
sub-history = Historial
sub-usage = Uso
sub-containers = Contenedores
sub-config = Configuración

detail-empty = Ningún elemento seleccionado
detail-loading = Cargando...
detail-none = Nada que mostrar
detail-no-logs = Todavía no hay líneas de log
detail-following = siguiendo
config-none = Sin etiquetas de Compose
usage-size = Tamaño: { $size }
usage-refs =
    { $n ->
        [one] Usado por { $n } contenedor
       *[other] Usado por { $n } contenedores
    }
usage-unavailable = no disponible
usage-unknown = El demonio no informa del uso
usage-not-in-use = No está en uso: el tamaño de un volumen solo se puede ver mientras un contenedor lo usa

error-inspect = inspeccionando el elemento
error-history = leyendo el historial de la imagen
error-usage = leyendo el uso del disco
error-logs = leyendo los logs

sub-stats = Estadísticas
sub-processes = Procesos
stats-waiting = Esperando la primera muestra...
stats-cpu = CPU { $pct } %
stats-memory = Memoria { $used }
stats-memory-limit = Memoria { $used } / { $limit }
stats-network = Red  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Disco  lectura { $read }  escritura { $write }
link-connecting = o conectando
link-reconnecting = o reconectando dentro de { $secs } s
error-stats = leyendo las estadísticas
error-stopped = El contenedor no tiene procesos porque está detenido
error-stopped-stats = El contenedor no tiene estadísticas porque está detenido
error-paused = El contenedor está en pausa: no tiene procesos ni estadísticas hasta que se reanude
error-gone = El elemento ya no existe
error-forbidden = Docker ha rechazado la petición (permiso denegado)
error-conflict = El elemento está en un estado que no lo permite
error-top = listando los procesos

col-memory = MEMORIA

action-shell = Shell (proceso nuevo)
action-attach = Conectar (proceso principal)
action-start = Iniciar
action-stop = Detener
action-restart = Reiniciar
action-pause = Pausar
action-unpause = Reanudar
action-web = Abrir en el navegador
action-remove = Eliminar
menu-title = Acciones: { $name }
columns-menu-title = Columnas
columns-menu-hint = Enter muestra/oculta, Izq/Der anchura, r restablece
confirm-title = Confirmación
alert-title = Aviso
confirm-yes = Enter: confirmar
confirm-no = Esc: cancelar
confirm-container-shell = ¿Abrir un shell (un proceso NUEVO) en el contenedor { $name }? Escribe exit para volver.
confirm-container-attach = ¿Conectarse a la entrada y la salida del proceso principal (PID 1) del contenedor { $name }? Un servicio normal no escribe nada ahí: una pantalla en blanco no es un error.
attach-warning = Ctrl-P Ctrl-Q lo suelta y lo deja en marcha. Ctrl-D o exit pueden detener el proceso principal (y el contenedor).
attach-header = { $name } - proceso principal. Ctrl-P Ctrl-Q para salir.
attach-silence = Sin salida del proceso principal (es normal). Ctrl-P Ctrl-Q para salir.
attach-no-tty = Este contenedor no tiene TTY: la salida puede verse sin formato.
confirm-container-start = ¿Iniciar el contenedor { $name }?
confirm-container-stop = ¿Detener el contenedor { $name }?
confirm-container-restart = ¿Reiniciar el contenedor { $name }?
confirm-container-pause = ¿Pausar el contenedor { $name }?
confirm-container-unpause = ¿Reanudar el contenedor { $name }?
confirm-container-remove = ¿Eliminar el contenedor { $name }? Se pierden sus datos dentro del contenedor.
confirm-image-remove = ¿Eliminar la imagen { $name }?
confirm-volume-remove = ¿Eliminar el volumen { $name }? Se pierden sus datos.
confirm-network-remove = ¿Eliminar la red { $name }?
impact-container-privileged = Este contenedor es PRIVILEGIADO: un shell dentro tiene casi acceso total al host.
impact-none = No se afecta nada más.
impact-image-used =
    { $n ->
        [one] La usa { $n } contenedor: { $names }
       *[other] La usan { $n } contenedores: { $names }
    }
impact-volume-used =
    { $n ->
        [one] Lo monta { $n } contenedor: { $names }
       *[other] Lo montan { $n } contenedores: { $names }
    }
impact-network-used =
    { $n ->
        [one] Está conectada a { $n } contenedor: { $names }
       *[other] Está conectada a { $n } contenedores: { $names }
    }
impact-container-service = Pertenece al servicio { $service }, que puede volver a iniciarlo.

filter-active = filtro: { $text }
filter-editing = filtro: { $text }_
filter-hide-stopped = detenidos ocultos
error-shell = No se ha podido abrir un shell en el contenedor
error-attach = No se ha podido conectar con el contenedor

tools-builder-prune = Caché de build: la no usada
tools-builder-prune-all = Caché de build: toda
tools-builder-prune-old = Caché de build: de más de 24 horas
tools-image-prune-all = Imágenes sin contenedor
tools-system-prune-all = Todo lo que no se usa (system prune -a)
tools-confirm-builder-prune = ¿Eliminar la caché de build que no usa nadie? (docker builder prune)
tools-confirm-builder-prune-all = ¿Eliminar TODA la caché de build? Las próximas construcciones empiezan de cero. (docker builder prune -a)
tools-confirm-builder-prune-old = ¿Eliminar la caché de build de más de 24 horas? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = ¿Eliminar todas las imágenes que ningún contenedor usa, con etiqueta o sin ella? (docker image prune -a)
tools-confirm-system-prune-all = ¿Eliminar TODOS los contenedores detenidos, las redes sin uso, las imágenes sin uso y toda la caché de build? Los volúmenes se conservan. (docker system prune -a)
tools-host-local = En: esta máquina
tools-host-remote = En: { $host }
tools-size = Espacio a liberar: como mínimo { $size }
tools-size-unknown = No se puede saber de antemano qué espacio se liberará.
tools-armed = ESTO NO SE PUEDE DESHACER. Responde sí otra vez para ejecutarlo.
tools-done = Limpieza hecha: se han liberado { $size }
tools-failed = Una parte de la limpieza ha fallado: { $errors }

prune-menu-title = Limpieza
prune-containers = Contenedores detenidos
prune-images = Imágenes sin usar
prune-volumes = Volúmenes sin usar
prune-networks = Redes sin usar
prune-confirm-containers =
    { $n ->
        [one] ¿Eliminar { $n } contenedor detenido?
       *[other] ¿Eliminar { $n } contenedores detenidos?
    }
prune-confirm-images =
    { $n ->
        [one] ¿Eliminar { $n } imagen sin usar?
       *[other] ¿Eliminar { $n } imágenes sin usar?
    }
prune-confirm-volumes =
    { $n ->
        [one] ¿Eliminar { $n } volumen sin usar? Se pierden sus datos.
       *[other] ¿Eliminar { $n } volúmenes sin usar? Se pierden sus datos.
    }
prune-confirm-networks =
    { $n ->
        [one] ¿Eliminar { $n } red sin usar?
       *[other] ¿Eliminar { $n } redes sin usar?
    }
prune-more = ... y { $n } más
prune-size = Espacio a liberar: { $size }
prune-empty-containers = No hay contenedores detenidos que limpiar.
prune-empty-images = No hay imágenes sin usar que limpiar.
prune-empty-volumes = No hay volúmenes sin usar que limpiar.
prune-empty-networks = No hay redes sin usar que limpiar.
prune-done =
    { $n ->
        [one] Se ha eliminado { $n } elemento
       *[other] Se han eliminado { $n } elementos
    }
prune-failed =
    { $n ->
        [one] No se ha podido eliminar { $n } elemento: { $errors }
       *[other] No se han podido eliminar { $n } elementos: { $errors }
    }

bulk-menu-title = Acciones sobre un grupo
bulk-menu-intro = Elegirás un grupo; la acción afecta a todos sus contenedores.
bulk-more = ... y { $n } más
bulk-group-project = Proyecto de Compose { $name } ({ $n } contenedores)
bulk-group-service = Servicio de Compose { $name } ({ $n } contenedores)
bulk-group-visible = Contenedores visibles ({ $n })
bulk-stop = Detener
bulk-restart = Reiniciar
bulk-pause = Pausar
bulk-unpause = Reanudar
bulk-remove = Eliminar los detenidos
bulk-confirm-stop =
    { $n ->
        [one] ¿Detener { $n } contenedor de { $group }?
       *[other] ¿Detener { $n } contenedores de { $group }?
    }
bulk-confirm-restart =
    { $n ->
        [one] ¿Reiniciar { $n } contenedor de { $group }?
       *[other] ¿Reiniciar { $n } contenedores de { $group }?
    }
bulk-confirm-pause =
    { $n ->
        [one] ¿Pausar { $n } contenedor de { $group }?
       *[other] ¿Pausar { $n } contenedores de { $group }?
    }
bulk-confirm-unpause =
    { $n ->
        [one] ¿Reanudar { $n } contenedor de { $group }?
       *[other] ¿Reanudar { $n } contenedores de { $group }?
    }
bulk-confirm-remove =
    { $n ->
        [one] ¿Eliminar { $n } contenedor detenido de { $group }?
       *[other] ¿Eliminar { $n } contenedores detenidos de { $group }?
    }
bulk-note-none = Aquí no hay nada donde aplicar acciones de grupo.
bulk-note-nothing = Ningún contenedor del grupo está en un estado al que se aplique esta acción.
bulk-done =
    { $n ->
        [one] Hecho en { $n } contenedor
       *[other] Hecho en { $n } contenedores
    }
bulk-failed =
    { $n ->
        [one] { $n } contenedor ha fallado: { $errors }
       *[other] { $n } contenedores han fallado: { $errors }
    }

compose-title = Compose
compose-menu-title = Proyecto Compose { $project }
compose-up-project = Up: todo el proyecto
compose-up-service = Up: servicio { $name }
compose-rebuild = Reconstruir y up: servicio { $name }
compose-restart = Reiniciar: servicio { $name }
compose-down = Down: todo el proyecto
compose-edit = Editar el archivo Compose
compose-edit-pick-title = ¿Qué archivo Compose?
compose-confirm-up-project = ¿Levantar todos los servicios del proyecto { $project }?
compose-confirm-up-service = ¿Levantar el servicio del proyecto { $project }?
compose-confirm-rebuild = ¿Reconstruir la imagen y recrear el servicio del proyecto { $project }?
compose-confirm-restart = ¿Reiniciar el servicio del proyecto { $project }?
compose-confirm-down = ¿Detener y eliminar los contenedores y las redes del proyecto { $project }? Los volúmenes y las imágenes se conservan.
compose-recreate = Recrear: servicio { $name }
compose-down-volumes = Down y borrar los volúmenes: todo el proyecto
compose-confirm-recreate = ¿Recrear el contenedor del servicio del proyecto { $project } (la misma imagen, sin reconstruir)?
compose-confirm-down-volumes = ¿Detener y eliminar los contenedores, las redes Y LOS VOLÚMENES del proyecto { $project }? Los datos de los volúmenes se pierden para siempre.
compose-volumes = Volúmenes que se borrarán ({ $n }):
compose-volumes-none = No se conoce ningún volumen con nombre en uso por el proyecto; los volúmenes solo declarados en el archivo Compose también se borran.
compose-command = Comando: { $command }
compose-running = en ejecución
compose-exited = código de salida { $code }
compose-failed = no se ha podido ejecutar: { $message }
compose-close = cualquier tecla cierra
compose-done = Comando de Compose terminado
compose-exit = El comando de Compose ha terminado con el código de salida { $code }
compose-note-no-tool = Compose no está disponible: no se ha podido ejecutar ni `docker compose` ni `docker-compose`.
compose-note-no-project = La selección no tiene proyecto de Compose (o no tiene servicio donde actuar).
compose-note-no-directory = El directorio del proyecto no está en esta máquina, así que no se puede ejecutar Compose en él.
compose-note-needs-files = El archivo de Compose está en la otra máquina: esta acción no está disponible con un demonio remoto.
compose-note-remote-plugin = Con un demonio remoto solo se puede usar el complemento `docker compose` (no `docker-compose`).
compose-note-no-editor = No hay ningún editor definido: define $VISUAL o $EDITOR.
compose-note-busy = Hay un comando de Compose en ejecución.
edit-not-editable = No se puede editar { $path }: { $why }

web-none = Ningún puerto TCP publicado que abrir
web-menu-title = Abrir en el navegador
error-open-browser = abriendo el navegador
error-config = Archivo de configuración no válido { $path }
error-config-read = No se puede leer el archivo de configuración { $path }
config-unknown =
    { $n ->
        [one] Opción desconocida ignorada en la configuración: { $names }
       *[other] Opciones desconocidas ignoradas en la configuración: { $names }
    }

custom-confirm = ¿Ejecutar el comando personalizado { $name }?
custom-attach-note = Toma el terminal hasta que termine.
custom-done = Comando personalizado terminado
custom-exit = El comando personalizado ha terminado con el código de salida { $code }

cli-help =
    bitacle-node { $version } - una interfaz de terminal para Docker

    Uso: bitacle-node [opciones]

    Opciones:
      --config <file>   Lee este archivo de configuración en lugar del predeterminado
      --print-config    Muestra la configuración efectiva y sale
      --host <name|url> Demonio de Docker: un nombre del archivo de servidores, o una URL (como DOCKER_HOST)
      --hosts <file>    Archivo de servidores con nombre (por defecto hosts.toml junto a la configuración)
      --list-hosts      Muestra los servidores configurados y sale
      --color [<when>]  Colores: auto (por defecto: terminal sin NO_COLOR ni TERM=dumb), always o never; --no-color es never
      --logs-dir <dir>  Directorio donde se guardan los logs (absoluto, sin ..; prevalece sobre [logs] dir)
      --lang <code>     Idioma de los textos (prevalece sobre la configuración y el locale)
      --list-languages  Muestra los idiomas (código, nombre propio, estado) y sale
      --status <icon|text>  Cómo se dibuja el ESTADO de los contenedores (prevalece sobre [ui] status)
      --theme <name>  Tema de colores: dark (por defecto), light, mono, nord, dracula, gruvbox-dark... todos en el menú Y (prevalece sobre [theme] name)
      --theme-<name> <value>  Un color del tema, p. ej. --theme-accent cyan (nombre, #RRGGBB o reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Segundos entre las lecturas de estadísticas de la tabla (1-3600, por defecto 5)
      --stats-detail-interval <s>  Segundos entre las lecturas del panel de detalle (1-3600, por defecto 5)
      --stats-table / --no-stats-table  Monitoriza las columnas de estadísticas de la tabla o no
      --hide-stopped / --no-hide-stopped  Empieza con los elementos detenidos ocultos o no
      --show-self / --no-show-self  Muestra o no el contenedor donde corre bitacle-node
      --mouse / --no-mouse  Captura el ratón o no
      --logs-timestamps / --no-logs-timestamps  Los logs empiezan con marcas de tiempo o no
      --logs-tail <n>   Líneas de log pedidas primero (prevalece sobre [logs] tail)
      --logs-since <t>  Solo logs más nuevos que esto (30s, 10m, 2h, 1d; prevalece sobre [logs] since)
      --logs-timezone <name>  Zona horaria de las horas de los logs (nombre IANA; por defecto: TZ, si no UTC)
      --logs-timestamp-format <fmt>  Formato strftime de las horas de los logs (por defecto %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Muestra u oculta las líneas de stderr de los logs
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  La búsqueda en los logs distingue mayúsculas o no
      --stats-history <n>  Muestras que se guardan para los gráficos (2-3600)
      --key <action=key>  Reasigna una acción, p. ej. --key quit=ctrl+x (repetible)
      --set <key=value>  Cualquier opción de la configuración, p. ej. --set logs.tail=50 (repetible)
      --save / --no-save  Recuerda (o no) los cambios hechos dentro del programa (por defecto: los recuerda)
      --reset-state     Borra primero el archivo de los cambios recordados
      -h, --help        Muestra esta ayuda y sale
      -V, --version     Muestra la versión y sale

    Las estadísticas se piden de un contenedor cada vez, repartidas por el intervalo.
    La opción history ([stats] history) es un número de muestras: los gráficos cubren history x interval.
cli-error-value = Valor no válido para { $option }: { $why }
print-state-file = # archivo de estado (cambios hechos dentro del programa): { $path }
state-corrupt = Se ignora el estado guardado { $path }: { $message }
state-save-failed = No se ha podido guardar el estado: { $message }
origin-default = por defecto
origin-file = archivo
origin-saved = guardado
origin-cli = línea de comandos
cli-error-unknown = Opción desconocida: { $option }
cli-error-missing = La opción { $option } necesita un valor
cli-error-lang = Idioma no admitido { $lang } (admitidos: { $supported })
cli-error-interval = Número de segundos no válido: { $value } (usa 1-3600; se admiten decimales)

search-count =
    { $total ->
        [0] Ninguna coincidencia
       *[other] { $current }/{ $total }
    }
search-prev = < anterior
search-next = siguiente >

action-save-logs = Guardar los logs
save-logs-done = Logs guardados en { $path }
save-logs-failed = No se han podido guardar los logs: { $message }
save-logs-none = Abre los logs (d) para guardarlos
save-logs-no-dir = Sin directorio de datos: define HOME o XDG_DATA_HOME
filter-field-all = todo
filter-field-name = nombre
filter-field-image = imagen
filter-field-status = estado
filter-field-ports = puertos
key-filter-field = cambiar el campo del filtro
jump-none = Ningún elemento ({ $kind }) relacionado con { $name }

help-context-status = Símbolos de estado (columna ESTADO; símbolos ASCII normales)
status-help-running = en ejecución (verde)
status-help-unhealthy = en ejecución pero no saludable (rojo)
status-help-starting = en ejecución, comprobación de salud empezando (amarillo)
status-help-paused = en pausa (amarillo)
status-help-restarting = reiniciando (amarillo)
status-help-created = creado, nunca iniciado (gris)
status-help-exited = terminado: gris si el código es 0, rojo con el código si no (x 137 | 5 min)
status-help-dead = muerto (rojo)
status-unit-second = s
status-unit-minute = min
status-unit-hour = h
status-unit-day = d
status-unit-week = sem
status-unit-month = mes
status-unit-year = a
status-under-second = <1 s
cli-error-status = --status no válido: { $value } (usa icon o text)
cli-error-color = --color no válido: { $value } (usa auto, always o never)

error-host-tls = Esta versión de bitacle-node no puede usar TLS (https:// o DOCKER_TLS_VERIFY) para { $host }: usa ssh:// o un tcp:// simple en una red de confianza.
error-host-scheme = El host de Docker { $host } no está admitido: usa unix://, tcp://, http:// o ssh://.
error-unreachable = No se puede llegar al demonio de Docker: comprueba el host, la red, que esté en marcha y, para ssh://, que `ssh` entre sin pedir nada
error-socket-permission = Sin permiso para usar el socket de Docker: quizá tu usuario no está en el grupo docker
error-timeout = El demonio de Docker no ha respondido a tiempo
help-remote-heading = Demonio de Docker remoto
help-remote-custom = Los comandos personalizados se ejecutan en ESTA máquina, no en la remota.
help-remote-compose = Compose: en remoto solo funcionan restart y down (los archivos están en la otra máquina, y por eso tampoco existe «Editar el archivo Compose»).
custom-remote-note = Se ejecuta en esta máquina, no en el demonio remoto.
compose-remote-target = En el demonio remoto { $host }

error-hosts = Archivo de servidores no válido { $path }
error-hosts-read = No se puede leer el archivo de servidores { $path }
error-host-unknown = Servidor desconocido { $name }. Disponibles: { $available }
hosts-unknown = Clave desconocida ignorada en el archivo de servidores: { $key }
hosts-permissions = Permisos demasiado abiertos en { $path } (modo { $mode })
print-hosts-file = # archivo de servidores: { $path }
print-host = # servidor: { $name } { $url }

key-settings = editar servidores / configuración
key-theme = tema de colores
key-hosts = conectar a otro servidor
key-menu = menú
settings-menu-title = Editar
settings-edit-hosts = Editar los servidores (hosts.toml)
settings-edit-config = Editar la configuración (config.toml)
settings-language = Idioma
settings-theme = Tema
language-menu-title = Idioma
theme-menu-title = Tema de colores
hosts-menu-title = Servidores
main-menu-title = Menú
language-saved = Idioma guardado; cambia al reiniciar bitacle-node.
settings-invalid-title = El archivo no es válido
settings-edit-again = Volver a editar
settings-discard = Descartar mis cambios
settings-hosts-applied = Servidores recargados: { $n ->
    [one] { $n } servidor
   *[other] { $n } servidores
}.
settings-hosts-restart = El servidor en uso ha cambiado: reinicia bitacle-node para conectarte a él.
settings-config-applied = Configuración recargada.
settings-config-restart = Recarga hecha; el idioma solo cambia al reiniciar bitacle-node.
settings-failed = No se ha podido abrir el editor: { $message }
template-hosts =
    # Servidores Docker con nombre: se usan con --host NOMBRE.
    # Este archivo es privado (modo 600). No pongas nunca una contraseña en una URL.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Producción"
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
    # Configuración de bitacle-node. Todas las líneas son opcionales; la línea de comandos tiene prioridad.
    #
    # language = "es"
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
settings-no-path = No hay sitio para este archivo: define $HOME o $XDG_CONFIG_HOME.

# Menú de un elemento (teclado x, clic derecho)
action-compose = Compose...
action-bulk = Acciones de grupo...
action-tools = Herramientas...
action-jump = Mostrar relacionados: { $kind }
action-copy-id = Copiar el ID
action-copy-name = Copiar el nombre
action-copy-image = Copiar la imagen (repo:tag)
action-filter-by = Filtrar por { $value }
menu-empty = Ninguna acción para este elemento
copied = Copiado al portapapeles (el terminal debe admitir OSC 52)

action-alias = Editar la etiqueta
alias-editing = Etiqueta: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = cambiar la etiqueta del elemento
key-columns = mostrar, ocultar y redimensionar columnas
enter-no-containers = Ningún contenedor usa este elemento
enter-no-volumes = Este contenedor no tiene ningún volumen

help-state-on = sí
help-state-off = no
key-settings-where = Configuración: la tecla de edición de arriba ({ $key }) abre la configuración y los servidores; allí se pueden reasignar las teclas.
history-size = TAMAÑO
history-command = COMANDO
sub-project-logs = Logs del proyecto
processes-container = CONTENEDOR
key-stderr = mostrar/ocultar líneas de stderr
key-search-case = búsqueda: distinguir mayúsculas sí/no
key-scroll-horizontal = desplazar horizontalmente
logs-format-invalid = Formato de marca de tiempo no válido { $format }; se usa el predeterminado
