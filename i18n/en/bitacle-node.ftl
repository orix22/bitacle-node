# Texts of bitacle-node, English (the fallback language).

tab-images = Images
tab-services = Services
tab-containers = Containers
tab-volumes = Volumes
tab-networks = Networks

col-tags = TAGS
col-size = SIZE
col-used-by = USED BY
col-project = PROJECT
col-service = SERVICE
col-running = RUNNING
col-name = NAME
col-image = IMAGE
col-status = STATUS
col-ports = PORTS
col-driver = DRIVER
col-scope = SCOPE
col-containers = CONTAINERS

title-running =
    { $n ->
        [one] { $n } running container
       *[other] { $n } running containers
    }
host-local = local

help-title = Help
help-close = Close
button-accept = Accept
button-cancel = Cancel
help-context-global = Global
help-context-tables = Tables
help-context-detail = Detail panel and logs
help-context-menus = Menus and confirmations
help-context-mouse = Mouse
key-help = help
key-quit = quit
key-quit-ctrl = quit (also while typing or in a popup)
key-tabs = tabs
key-tab-step = previous / next tab
key-back = back
key-actions = actions
key-bulk = group actions
key-bulk-example = Group actions ({ $key }): apply one action to a whole group of containers, e.g. stop all containers of project X.
key-compose = compose
key-rebuild = rebuild
key-prune = cleaning tools
key-shell = shell (new process)
key-web = web
key-attach = attach (main process)
key-timestamps = timestamps
key-mouse = mouse
key-redraw = redraw the screen
key-move = move
key-move-fast = fast move (10 lines)
key-first-last = first / last row
key-follow = follow
key-jump-images = related images
key-jump-services = related services
key-jump-containers = related containers
key-jump-volumes = related volumes
key-jump-networks = related networks
key-sort = sort
key-unsort = unsort
key-filter = filter
key-hide-stopped = hide stopped
key-clear-filter = remove the filter
key-view = view
key-subview = previous / next subview
key-subview-direct = subview by number
key-subview-to = subview: { $prev } > { $next }
key-focus = focus
key-leave-focus = leave the focus
key-size = panel size
key-hide-panel = hide panel
key-scroll = scroll
key-top-bottom = top / bottom (with the focus)
key-search = search logs (with the focus)
key-next-match = next/previous match
key-save-logs = save logs
key-save-logs-note = Saving writes the lines the panel holds (not the whole history) to a new file in ~/.local/share/bitacle-node/logs (or [logs] dir); nothing is ever overwritten
key-stats-note = Statistics are read every interval seconds (stats interval and detail_interval, 5 by default); the sparklines keep history samples, so they cover history x interval seconds
key-menu-move = move in the menu
key-menu-choose = choose
key-menu-confirm = confirm the focused button (a destructive one starts on No)
key-menu-cancel = cancel (n too); Tab or arrows: change button
mouse-tab = Click a tab: open it
mouse-row = Click a row: select it
mouse-double = Double click a row: follow it (Enter)
mouse-wheel = Wheel: move in the table, scroll the panel or this help
mouse-header = Click a column title: sort by it
mouse-path = Click a piece of the title path: go back to it
mouse-subview = Click a view of the panel: show it
mouse-border = Drag the panel border: resize it
mouse-filter = Click the filter: type in it
mouse-search = Click the search bar or its arrows: type or step through matches
mouse-right = Right click a row: menu of actions for it
mouse-menu = Click an option of a menu or Yes / No: choose it
mouse-help = Click outside this window or on Close: close it
mouse-toggle = { $key } turns the mouse off to select text (or Shift + drag)
mouse-off = mouse off ({ $key } turns it on)
error-line = error: { $message }

error-docker-timeout = Docker did not answer in { $secs } s
error-connect = connecting to the Docker daemon
error-list-containers = listing containers
error-list-images = listing images
error-list-volumes = listing volumes
error-list-networks = listing networks
error-read-events = reading terminal events
error-event-sources = event sources stopped

sub-inspect = Inspect
sub-logs = Logs
sub-history = History
sub-usage = Usage
sub-containers = Containers
sub-config = Configuration

detail-empty = Nothing selected
detail-loading = Loading...
detail-none = Nothing to show
detail-no-logs = No log lines yet
detail-following = following
config-none = No Compose labels
usage-size = Size: { $size }
usage-refs =
    { $n ->
        [one] Used by { $n } container
       *[other] Used by { $n } containers
    }
usage-unavailable = not available
usage-unknown = Usage not reported by the daemon
usage-not-in-use = Not in use: the size of a volume can only be read while a container uses it

error-inspect = inspecting the element
error-history = reading the image history
error-usage = reading the disk usage
error-logs = reading the logs

sub-stats = Stats
sub-processes = Processes
stats-waiting = Waiting for the first sample...
stats-cpu = CPU { $pct } %
stats-memory = Memory { $used }
stats-memory-limit = Memory { $used } / { $limit }
stats-network = Network  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Disk  read { $read }  write { $write }
link-connecting = o connecting
link-reconnecting = o reconnecting in { $secs } s
error-stats = reading the statistics
error-stopped = The container has no processes because it is stopped
error-stopped-stats = The container has no statistics because it is stopped
error-paused = The container is paused: it has no processes or statistics until it is unpaused
error-gone = The element no longer exists
error-forbidden = Docker refused the request (permission denied)
error-conflict = The element is in a state that does not allow this
error-top = listing the processes

col-memory = MEMORY

action-shell = Shell (new process)
action-attach = Attach (main process)
action-start = Start
action-stop = Stop
action-restart = Restart
action-pause = Pause
action-unpause = Resume
action-web = Open in browser
action-remove = Remove
menu-title = Actions: { $name }
columns-menu-title = Columns
columns-menu-hint = Enter show/hide, Left/Right width, r reset
confirm-title = Confirm
alert-title = Notice
confirm-yes = Enter: confirm
confirm-no = Esc: cancel
confirm-container-shell = Open a shell (a NEW process) in container { $name }? Type exit to come back.
confirm-container-attach = Attach to the input and output of the main process (PID 1) of container { $name }? A normal service writes nothing there: a blank screen is not an error.
attach-warning = Ctrl-P Ctrl-Q lets go and leaves it running. Ctrl-D or exit may stop the main process (and the container).
attach-header = { $name } - main process. Ctrl-P Ctrl-Q to leave.
attach-silence = No output from the main process (this is normal). Ctrl-P Ctrl-Q to leave.
attach-no-tty = This container has no TTY: the output may look unformatted.
confirm-container-start = Start container { $name }?
confirm-container-stop = Stop container { $name }?
confirm-container-restart = Restart container { $name }?
confirm-container-pause = Pause container { $name }?
confirm-container-unpause = Resume container { $name }?
confirm-container-remove = Remove container { $name }? Its data in the container is lost.
confirm-image-remove = Remove image { $name }?
confirm-volume-remove = Remove volume { $name }? Its data is lost.
confirm-network-remove = Remove network { $name }?
impact-container-privileged = This container is PRIVILEGED: a shell in it has almost full access to the host.
impact-none = Nothing else is affected.
impact-image-used =
    { $n ->
        [one] Used by { $n } container: { $names }
       *[other] Used by { $n } containers: { $names }
    }
impact-volume-used =
    { $n ->
        [one] Mounted by { $n } container: { $names }
       *[other] Mounted by { $n } containers: { $names }
    }
impact-network-used =
    { $n ->
        [one] Connected to { $n } container: { $names }
       *[other] Connected to { $n } containers: { $names }
    }
impact-container-service = It belongs to the service { $service }, which may start it again.

filter-active = filter: { $text }
filter-editing = filter: { $text }_
filter-hide-stopped = stopped hidden
error-shell = Could not open a shell in the container
error-attach = Could not attach to the container

tools-builder-prune = Build cache: unused
tools-builder-prune-all = Build cache: all
tools-builder-prune-old = Build cache: older than 24 hours
tools-image-prune-all = Images without a container
tools-system-prune-all = Everything unused (system prune -a)
tools-confirm-builder-prune = Remove the build cache that nothing uses? (docker builder prune)
tools-confirm-builder-prune-all = Remove ALL the build cache? The next builds start from scratch. (docker builder prune -a)
tools-confirm-builder-prune-old = Remove the build cache older than 24 hours? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Remove every image no container uses, tagged or not? (docker image prune -a)
tools-confirm-system-prune-all = Remove ALL stopped containers, unused networks, unused images and the whole build cache? Volumes are kept. (docker system prune -a)
tools-host-local = On: this machine
tools-host-remote = On: { $host }
tools-size = Space to free: at least { $size }
tools-size-unknown = The space to free is not known beforehand.
tools-armed = THIS CANNOT BE UNDONE. Press yes again to run it.
tools-done = Cleaning done: { $size } freed
tools-failed = Part of the cleaning failed: { $errors }

prune-menu-title = Clean up
prune-containers = Stopped containers
prune-images = Unused images
prune-volumes = Unused volumes
prune-networks = Unused networks
prune-confirm-containers =
    { $n ->
        [one] Remove { $n } stopped container?
       *[other] Remove { $n } stopped containers?
    }
prune-confirm-images =
    { $n ->
        [one] Remove { $n } unused image?
       *[other] Remove { $n } unused images?
    }
prune-confirm-volumes =
    { $n ->
        [one] Remove { $n } unused volume? Its data is lost.
       *[other] Remove { $n } unused volumes? Their data is lost.
    }
prune-confirm-networks =
    { $n ->
        [one] Remove { $n } unused network?
       *[other] Remove { $n } unused networks?
    }
prune-more = ... and { $n } more
prune-size = Space to free: { $size }
prune-empty-containers = There are no stopped containers to clean up.
prune-empty-images = There are no unused images to clean up.
prune-empty-volumes = There are no unused volumes to clean up.
prune-empty-networks = There are no unused networks to clean up.
prune-done =
    { $n ->
        [one] Removed { $n } element
       *[other] Removed { $n } elements
    }
prune-failed =
    { $n ->
        [one] { $n } element could not be removed: { $errors }
       *[other] { $n } elements could not be removed: { $errors }
    }

bulk-menu-title = Group actions
bulk-menu-intro = You will pick a group; the action affects all of its containers.
bulk-more = ... and { $n } more
bulk-group-project = Compose project { $name } ({ $n } containers)
bulk-group-service = Compose service { $name } ({ $n } containers)
bulk-group-visible = Visible containers ({ $n })
bulk-stop = Stop
bulk-restart = Restart
bulk-pause = Pause
bulk-unpause = Resume
bulk-remove = Remove the stopped ones
bulk-confirm-stop =
    { $n ->
        [one] Stop { $n } container of { $group }?
       *[other] Stop { $n } containers of { $group }?
    }
bulk-confirm-restart =
    { $n ->
        [one] Restart { $n } container of { $group }?
       *[other] Restart { $n } containers of { $group }?
    }
bulk-confirm-pause =
    { $n ->
        [one] Pause { $n } container of { $group }?
       *[other] Pause { $n } containers of { $group }?
    }
bulk-confirm-unpause =
    { $n ->
        [one] Resume { $n } container of { $group }?
       *[other] Resume { $n } containers of { $group }?
    }
bulk-confirm-remove =
    { $n ->
        [one] Remove { $n } stopped container of { $group }?
       *[other] Remove { $n } stopped containers of { $group }?
    }
bulk-note-none = There is nothing to apply bulk actions to here.
bulk-note-nothing = No container of the group is in a state this action applies to.
bulk-done =
    { $n ->
        [one] Done on { $n } container
       *[other] Done on { $n } containers
    }
bulk-failed =
    { $n ->
        [one] { $n } container failed: { $errors }
       *[other] { $n } containers failed: { $errors }
    }

compose-title = Compose
compose-menu-title = Compose project { $project }
compose-up-project = Up: the whole project
compose-up-service = Up: service { $name }
compose-rebuild = Rebuild and up: service { $name }
compose-restart = Restart: service { $name }
compose-down = Down: the whole project
compose-edit = Edit the Compose file
compose-edit-pick-title = Which Compose file?
compose-confirm-up-project = Start every service of project { $project }?
compose-confirm-up-service = Start the service of project { $project }?
compose-confirm-rebuild = Rebuild the image and recreate the service of project { $project }?
compose-confirm-restart = Restart the service of project { $project }?
compose-confirm-down = Stop and remove the containers and networks of project { $project }? Volumes and images are kept.
compose-recreate = Recreate: service { $name }
compose-down-volumes = Down and delete volumes: the whole project
compose-confirm-recreate = Recreate the container of the service of project { $project } (same image, no rebuild)?
compose-confirm-down-volumes = Stop and remove the containers, networks AND VOLUMES of project { $project }? The data in the volumes is lost for good.
compose-volumes = Volumes that will be deleted ({ $n }):
compose-volumes-none = No named volume in use by the project is known; volumes only declared in the Compose file are deleted too.
compose-command = Command: { $command }
compose-running = running
compose-exited = exit code { $code }
compose-failed = could not run: { $message }
compose-close = any key closes
compose-done = Compose command finished
compose-exit = Compose command ended with exit code { $code }
compose-note-no-tool = Compose is not available: neither `docker compose` nor `docker-compose` could be run.
compose-note-no-project = The selection has no Compose project (or no service to act on).
compose-note-no-directory = The project directory is not on this machine, so Compose cannot be run for it.
compose-note-needs-files = The Compose file is on the other machine, so this action is not available with a remote daemon.
compose-note-remote-plugin = With a remote daemon only the `docker compose` plugin can be used (not `docker-compose`).
compose-note-no-editor = No editor is defined: set $VISUAL or $EDITOR.
compose-note-busy = A Compose command is still running.
edit-not-editable = Cannot edit { $path }: { $why }

web-none = No published TCP port to open
web-menu-title = Open in browser
error-open-browser = opening the browser
error-config = Invalid configuration file { $path }
error-config-read = Cannot read configuration file { $path }
config-unknown =
    { $n ->
        [one] Unknown option ignored in the configuration: { $names }
       *[other] Unknown options ignored in the configuration: { $names }
    }

custom-confirm = Run custom command { $name }?
custom-attach-note = It takes over the terminal until it ends.
custom-done = Custom command finished
custom-exit = Custom command ended with exit code { $code }

cli-help =
    bitacle-node { $version } - a terminal interface for Docker

    Usage: bitacle-node [options]

    Options:
      --config <file>   Read this configuration file instead of the default one
      --print-config    Print the effective configuration and exit
      --host <name|url> Docker daemon: a name from the hosts file, or a URL (same as DOCKER_HOST)
      --hosts <file>    Hosts file with named servers (default: hosts.toml next to the configuration)
      --list-hosts      List the configured servers and exit
      --color [<when>]  Colors: auto (default: a terminal without NO_COLOR or TERM=dumb), always or never; --no-color is never
      --logs-dir <dir>  Directory where saved logs go (absolute, no ..; overrides [logs] dir)
      --lang <code>     Language of the texts (overrides the configuration and the locale)
      --list-languages  List the languages (code, own name, status) and exit
      --status <icon|text>  How the container STATUS is drawn (overrides [ui] status)
      --theme <name>  Color theme: dark (default), light, mono, nord, dracula, gruvbox-dark... all in the Y menu (overrides [theme] name)
      --theme-<name> <value>  One color of the theme, e.g. --theme-accent cyan (name, #RRGGBB or reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Seconds between the table statistics reads (1-3600, default 5)
      --stats-detail-interval <s>  Seconds between the detail statistics reads (1-3600, default 5)
      --stats-table / --no-stats-table  Monitor the table statistics columns or not
      --hide-stopped / --no-hide-stopped  Start with stopped elements hidden or not
      --show-self / --no-show-self  Show the container bitacle-node runs in or not
      --mouse / --no-mouse  Capture the mouse or not
      --logs-timestamps / --no-logs-timestamps  Logs start with timestamps or not
      --logs-tail <n>   Log lines asked first (overrides [logs] tail)
      --logs-since <t>  Only logs newer than this (30s, 10m, 2h, 1d; overrides [logs] since)
      --logs-timezone <name>  Time zone of the log times (IANA name; default: TZ, else UTC)
      --logs-timestamp-format <fmt>  strftime format of the log times (default %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Show or hide the stderr lines of the logs
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  The log search tells capitals apart or not
      --stats-history <n>  Samples kept for the graphs (2-3600)
      --key <action=key>  Rebind one action, e.g. --key quit=ctrl+x (repeatable)
      --set <key=value>  Any option of the configuration, e.g. --set logs.tail=50 (repeatable)
      --save / --no-save  Remember (or not) the changes made inside the program (default: remember)
      --reset-state     Delete the file of remembered changes first
      -h, --help        Show this help and exit
      -V, --version     Show the version and exit

    The statistics are asked one container at a time, spread over the interval.
    The history option ([stats] history) is a number of samples: the sparklines cover history x interval.
cli-error-value = Invalid value for { $option }: { $why }
print-state-file = # state file (changes made inside the program): { $path }
state-corrupt = Ignoring the saved state { $path }: { $message }
state-save-failed = Could not save the state: { $message }
origin-default = default
origin-file = file
origin-saved = saved
origin-cli = command line
cli-error-unknown = Unknown option: { $option }
cli-error-missing = Option { $option } needs a value
cli-error-lang = Unsupported language { $lang } (use one of: { $supported })
cli-error-interval = Invalid number of seconds: { $value } (use 1-3600; decimals allowed)

search-count =
    { $total ->
        [0] No matches
       *[other] { $current }/{ $total }
    }
search-prev = < previous
search-next = next >

action-save-logs = Save logs
save-logs-done = Logs saved to { $path }
save-logs-failed = Could not save the logs: { $message }
save-logs-none = Open the logs (d) to save them
save-logs-no-dir = No data directory: set HOME or XDG_DATA_HOME
filter-field-all = all
filter-field-name = name
filter-field-image = image
filter-field-status = status
filter-field-ports = ports
key-filter-field = change the filter field
jump-none = No related { $kind } for { $name }

help-context-status = Status symbols (STATUS column; plain ASCII symbols)
status-help-running = running (green)
status-help-unhealthy = running but unhealthy (red)
status-help-starting = running, health check starting (yellow)
status-help-paused = paused (yellow)
status-help-restarting = restarting (yellow)
status-help-created = created, never started (grey)
status-help-exited = exited: grey if the code is 0, red with the code otherwise (x 137 | 5 min)
status-help-dead = dead (red)
status-unit-second = s
status-unit-minute = min
status-unit-hour = h
status-unit-day = d
status-unit-week = w
status-unit-month = mo
status-unit-year = y
status-under-second = <1 s
cli-error-status = Invalid --status: { $value } (use icon or text)
cli-error-color = Invalid --color: { $value } (use auto, always or never)

error-host-tls = This build of bitacle-node cannot use TLS (https:// or DOCKER_TLS_VERIFY) for { $host }: use ssh:// or a plain tcp:// on a trusted network.
error-host-scheme = The Docker host { $host } is not supported: use unix://, tcp://, http:// or ssh://.
error-unreachable = Cannot reach the Docker daemon: check the host, the network, that it is running and, for ssh://, that `ssh` can log in without asking
error-socket-permission = No permission to use the Docker socket: your user is probably not in the docker group
error-timeout = The Docker daemon did not answer in time
help-remote-heading = Remote Docker daemon
help-remote-custom = Custom commands run on THIS machine, not on the remote one.
help-remote-compose = Compose: only restart and down work remotely (the files are on the other machine, so there is no «Edit the Compose file» either).
custom-remote-note = It runs on this machine, not on the remote daemon.
compose-remote-target = On the remote daemon { $host }

error-hosts = Invalid hosts file { $path }
error-hosts-read = Cannot read hosts file { $path }
error-host-unknown = Unknown server { $name }. Available: { $available }
hosts-unknown = Unknown key ignored in the hosts file: { $key }
hosts-permissions = Permissions too open on { $path } (mode { $mode })
print-hosts-file = # hosts file: { $path }
print-host = # host: { $name } { $url }

key-settings = edit servers / settings
key-theme = color theme
key-hosts = connect to another server
key-menu = menu
settings-menu-title = Edit
settings-edit-hosts = Edit the servers (hosts.toml)
settings-edit-config = Edit the configuration (config.toml)
settings-language = Language
settings-theme = Theme
language-menu-title = Language
theme-menu-title = Color theme
hosts-menu-title = Servers
main-menu-title = Menu
language-saved = Language saved; it changes after restarting bitacle-node.
settings-invalid-title = The file is not valid
settings-edit-again = Edit again
settings-discard = Discard my changes
settings-hosts-applied = Servers reloaded: { $n ->
    [one] { $n } server
   *[other] { $n } servers
}.
settings-hosts-restart = The server in use changed: restart bitacle-node to connect to it.
settings-config-applied = Configuration reloaded.
settings-config-restart = Reload done; the language changes only after restarting bitacle-node.
settings-failed = Could not open the editor: { $message }
template-hosts =
    # Named Docker servers: use them with --host NAME.
    # This file is private to you (mode 600). Never put a password in a URL.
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
    # bitacle-node configuration. Every line is optional; a value here is overridden by the command line.
    #
    # language = "en"
    # hide_stopped = false
    # show_self = false
    # mouse = true
    # color = "auto"   # auto, always or never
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
settings-no-path = There is no place for this file: set $HOME or $XDG_CONFIG_HOME.

# Menu of an element (keyboard x, right click)
action-compose = Compose...
action-bulk = Group actions...
action-tools = Tools...
action-jump = Show related { $kind }
action-copy-id = Copy the ID
action-copy-name = Copy the name
action-copy-image = Copy the image (repo:tag)
action-filter-by = Filter by { $value }
menu-empty = No actions for this element
copied = Copied to the clipboard (needs OSC 52 support in the terminal)

action-alias = Edit the label
alias-editing = Label: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = change the label of the element
key-columns = show, hide and resize columns
enter-no-containers = No containers use this element
enter-no-volumes = This container has no volumes

help-state-on = on
help-state-off = off
key-settings-where = Settings: the edit key above ({ $key }) opens the configuration and the servers; the keys can be remapped there.
history-size = SIZE
history-command = COMMAND
sub-project-logs = Project logs
processes-container = CONTAINER
key-stderr = show/hide stderr lines
key-search-case = search: match case on/off
key-scroll-horizontal = scroll sideways
logs-format-invalid = Invalid timestamp format { $format }; using the default
