# Texte von bitacle-node, Deutsch.

tab-images = Images
tab-services = Dienste
tab-containers = Container
tab-volumes = Volumes
tab-networks = Netzwerke

col-tags = TAGS
col-size = GRÖSSE
col-used-by = VERWENDET VON
col-project = PROJEKT
col-service = DIENST
col-running = LÄUFT
col-name = NAME
col-image = IMAGE
col-status = STATUS
col-ports = PORTS
col-driver = TREIBER
col-scope = GELTUNGSBEREICH
col-containers = CONTAINER

title-running =
    { $n ->
        [one] { $n } laufender Container
       *[other] { $n } laufende Container
    }
host-local = lokal

help-title = Hilfe
help-close = Schließen
button-accept = Übernehmen
button-cancel = Abbrechen
help-context-global = Allgemein
help-context-tables = Tabellen
help-context-detail = Detailbereich und Logs
help-context-menus = Menüs und Bestätigungen
help-context-mouse = Maus
key-help = Hilfe
key-quit = beenden
key-quit-ctrl = beenden (auch bei der Eingabe oder in einem Popup)
key-tabs = Tabs
key-tab-step = vorheriger / nächster Tab
key-back = zurück
key-actions = Aktionen
key-bulk = Gruppenaktionen
key-bulk-example = Gruppenaktionen ({ $key }): eine Aktion für eine ganze Gruppe von Containern, z. B. alle Container von Projekt X stoppen.
key-compose = compose
key-rebuild = neu bauen
key-prune = Aufräumwerkzeuge
key-shell = Shell (neuer Prozess)
key-web = Web
key-attach = anhängen (Hauptprozess)
key-timestamps = Zeitstempel
key-mouse = Maus
key-redraw = Bildschirm neu zeichnen
key-move = bewegen
key-move-fast = schnell bewegen (10 Zeilen)
key-first-last = erste / letzte Zeile
key-follow = folgen
key-jump-images = zugehörige Images
key-jump-services = zugehörige Dienste
key-jump-containers = zugehörige Container
key-jump-volumes = zugehörige Volumes
key-jump-networks = zugehörige Netzwerke
key-sort = sortieren
key-unsort = Sortierung aufheben
key-filter = filtern
key-hide-stopped = Gestoppte ausblenden
key-clear-filter = Filter entfernen
key-view = Ansicht
key-subview = vorherige / nächste Unteransicht
key-subview-direct = Unteransicht nach Nummer
key-subview-to = Unteransicht: { $prev } > { $next }
key-focus = Fokus
key-leave-focus = Fokus verlassen
key-size = Bereichsgröße
key-hide-panel = Bereich ausblenden
key-scroll = scrollen
key-top-bottom = Anfang / Ende (mit Fokus)
key-search = Logs durchsuchen (mit Fokus)
key-next-match = nächster/vorheriger Treffer
key-save-logs = Logs speichern
key-save-logs-note = Speichern schreibt die Zeilen, die der Bereich enthält (nicht den ganzen Verlauf), in eine neue Datei in ~/.local/share/bitacle-node/logs (oder [logs] dir); nichts wird je überschrieben
key-stats-note = Statistiken werden alle interval Sekunden gelesen (stats interval und detail_interval, standardmäßig 5); die Sparklines behalten history Messwerte und decken so history x interval Sekunden ab
key-menu-move = im Menü bewegen
key-menu-choose = auswählen
key-menu-confirm = die markierte Schaltfläche bestätigen (eine zerstörerische beginnt bei Nein)
key-menu-cancel = abbrechen (auch n); Tab oder Pfeile: Schaltfläche wechseln
mouse-tab = Klick auf einen Tab: öffnet ihn
mouse-row = Klick auf eine Zeile: wählt sie aus
mouse-double = Doppelklick auf eine Zeile: folgt ihr (Enter)
mouse-wheel = Mausrad: in der Tabelle bewegen, den Bereich oder diese Hilfe scrollen
mouse-header = Klick auf eine Spaltenüberschrift: danach sortieren
mouse-path = Klick auf einen Teil des Titelpfads: dorthin zurückkehren
mouse-subview = Klick auf eine Ansicht des Bereichs: zeigt sie an
mouse-border = Rand des Bereichs ziehen: ändert seine Größe
mouse-filter = Klick auf den Filter: darin tippen
mouse-search = Klick auf die Suchleiste oder ihre Pfeile: tippen oder zwischen Treffern springen
mouse-right = Rechtsklick auf eine Zeile: Aktionsmenü dafür
mouse-menu = Klick auf eine Menüoption oder Ja / Nein: wählt sie aus
mouse-help = Klick außerhalb dieses Fensters oder auf Schließen: schließt es
mouse-toggle = { $key } schaltet die Maus aus, um Text zu markieren (oder Shift + Ziehen)
mouse-off = Maus aus ({ $key } schaltet sie ein)
error-line = Fehler: { $message }

error-docker-timeout = Docker hat nicht innerhalb von { $secs } s geantwortet
error-connect = Verbindung zum Docker-Daemon wird hergestellt
error-list-containers = Container werden aufgelistet
error-list-images = Images werden aufgelistet
error-list-volumes = Volumes werden aufgelistet
error-list-networks = Netzwerke werden aufgelistet
error-read-events = Terminalereignisse werden gelesen
error-event-sources = Ereignisquellen wurden angehalten

sub-inspect = Inspektion
sub-logs = Logs
sub-history = Verlauf
sub-usage = Nutzung
sub-containers = Container
sub-config = Konfiguration

detail-empty = Nichts ausgewählt
detail-loading = Wird geladen...
detail-none = Nichts anzuzeigen
detail-no-logs = Noch keine Logzeilen
detail-following = folgt
config-none = Keine Compose-Labels
usage-size = Größe: { $size }
usage-refs =
    { $n ->
        [one] Von { $n } Container verwendet
       *[other] Von { $n } Containern verwendet
    }
usage-unavailable = nicht verfügbar
usage-unknown = Die Nutzung wird vom Daemon nicht gemeldet
usage-not-in-use = Nicht in Verwendung: die Größe eines Volumes lässt sich nur lesen, solange ein Container es verwendet

error-inspect = Element wird inspiziert
error-history = Image-Verlauf wird gelesen
error-usage = Festplattennutzung wird gelesen
error-logs = Logs werden gelesen

sub-stats = Statistik
sub-processes = Prozesse
stats-waiting = Warten auf den ersten Messwert...
stats-cpu = CPU { $pct } %
stats-memory = Speicher { $used }
stats-memory-limit = Speicher { $used } / { $limit }
stats-network = Netzwerk  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Datenträger  Lesen { $read }  Schreiben { $write }
link-connecting = o verbindet
link-reconnecting = o neue Verbindung in { $secs } s
error-stats = Statistiken werden gelesen
error-stopped = Der Container hat keine Prozesse, weil er gestoppt ist
error-stopped-stats = Der Container hat keine Statistiken, weil er gestoppt ist
error-paused = Der Container ist pausiert: Er hat keine Prozesse oder Statistiken, bis er fortgesetzt wird
error-gone = Das Element existiert nicht mehr
error-forbidden = Docker hat die Anfrage abgelehnt (Zugriff verweigert)
error-conflict = Das Element befindet sich in einem Zustand, der das nicht zulässt
error-top = Prozesse werden aufgelistet

col-memory = SPEICHER

action-shell = Shell (neuer Prozess)
action-attach = Anhängen (Hauptprozess)
action-start = Starten
action-stop = Stoppen
action-restart = Neu starten
action-pause = Pausieren
action-unpause = Fortsetzen
action-web = Im Browser öffnen
action-remove = Entfernen
menu-title = Aktionen: { $name }
columns-menu-title = Spalten
columns-menu-hint = Enter ein-/ausblenden, Links/Rechts Breite, r zurücksetzen
confirm-title = Bestätigen
alert-title = Hinweis
confirm-yes = Enter: bestätigen
confirm-no = Esc: abbrechen
confirm-container-shell = Eine Shell (ein NEUER Prozess) im Container { $name } öffnen? Mit exit kehren Sie zurück.
confirm-container-attach = An Ein- und Ausgabe des Hauptprozesses (PID 1) des Containers { $name } anhängen? Ein normaler Dienst schreibt dort nichts: ein leerer Bildschirm ist kein Fehler.
attach-warning = Ctrl-P Ctrl-Q löst die Verbindung und lässt ihn weiterlaufen. Ctrl-D oder exit kann den Hauptprozess (und den Container) beenden.
attach-header = { $name } - Hauptprozess. Ctrl-P Ctrl-Q zum Verlassen.
attach-silence = Keine Ausgabe vom Hauptprozess (das ist normal). Ctrl-P Ctrl-Q zum Verlassen.
attach-no-tty = Dieser Container hat kein TTY: die Ausgabe kann unformatiert aussehen.
confirm-container-start = Container { $name } starten?
confirm-container-stop = Container { $name } stoppen?
confirm-container-restart = Container { $name } neu starten?
confirm-container-pause = Container { $name } pausieren?
confirm-container-unpause = Container { $name } fortsetzen?
confirm-container-remove = Container { $name } entfernen? Seine Daten im Container gehen verloren.
confirm-image-remove = Image { $name } entfernen?
confirm-volume-remove = Volume { $name } entfernen? Seine Daten gehen verloren.
confirm-network-remove = Netzwerk { $name } entfernen?
impact-container-privileged = Dieser Container ist PRIVILEGIERT: eine Shell darin hat fast vollen Zugriff auf den Host.
impact-none = Nichts anderes ist betroffen.
impact-image-used =
    { $n ->
        [one] Von { $n } Container verwendet: { $names }
       *[other] Von { $n } Containern verwendet: { $names }
    }
impact-volume-used =
    { $n ->
        [one] Von { $n } Container eingebunden: { $names }
       *[other] Von { $n } Containern eingebunden: { $names }
    }
impact-network-used =
    { $n ->
        [one] Mit { $n } Container verbunden: { $names }
       *[other] Mit { $n } Containern verbunden: { $names }
    }
impact-container-service = Er gehört zum Dienst { $service }, der ihn wieder starten kann.

filter-active = Filter: { $text }
filter-editing = Filter: { $text }_
filter-hide-stopped = Gestoppte ausgeblendet
error-shell = Es konnte keine Shell im Container geöffnet werden
error-attach = Es konnte nicht an den Container angehängt werden

tools-builder-prune = Build-Cache: ungenutzter
tools-builder-prune-all = Build-Cache: gesamter
tools-builder-prune-old = Build-Cache: älter als 24 Stunden
tools-image-prune-all = Images ohne Container
tools-system-prune-all = Alles Ungenutzte (system prune -a)
tools-confirm-builder-prune = Den Build-Cache entfernen, den niemand verwendet? (docker builder prune)
tools-confirm-builder-prune-all = Den GESAMTEN Build-Cache entfernen? Die nächsten Builds beginnen von vorn. (docker builder prune -a)
tools-confirm-builder-prune-old = Den Build-Cache entfernen, der älter als 24 Stunden ist? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Alle Images entfernen, die kein Container verwendet, mit Tag oder ohne? (docker image prune -a)
tools-confirm-system-prune-all = ALLE gestoppten Container, ungenutzten Netzwerke, ungenutzten Images und den gesamten Build-Cache entfernen? Volumes bleiben erhalten. (docker system prune -a)
tools-host-local = Auf: diesem Rechner
tools-host-remote = Auf: { $host }
tools-size = Freizugebender Speicher: mindestens { $size }
tools-size-unknown = Der freizugebende Speicher ist vorher nicht bekannt.
tools-armed = DAS LÄSST SICH NICHT RÜCKGÄNGIG MACHEN. Drücken Sie noch einmal ja, um es auszuführen.
tools-done = Aufräumen abgeschlossen: { $size } freigegeben
tools-failed = Ein Teil des Aufräumens ist fehlgeschlagen: { $errors }

prune-menu-title = Aufräumen
prune-containers = Gestoppte Container
prune-images = Ungenutzte Images
prune-volumes = Ungenutzte Volumes
prune-networks = Ungenutzte Netzwerke
prune-confirm-containers =
    { $n ->
        [one] { $n } gestoppten Container entfernen?
       *[other] { $n } gestoppte Container entfernen?
    }
prune-confirm-images =
    { $n ->
        [one] { $n } ungenutztes Image entfernen?
       *[other] { $n } ungenutzte Images entfernen?
    }
prune-confirm-volumes =
    { $n ->
        [one] { $n } ungenutztes Volume entfernen? Seine Daten gehen verloren.
       *[other] { $n } ungenutzte Volumes entfernen? Ihre Daten gehen verloren.
    }
prune-confirm-networks =
    { $n ->
        [one] { $n } ungenutztes Netzwerk entfernen?
       *[other] { $n } ungenutzte Netzwerke entfernen?
    }
prune-more = ... und { $n } weitere
prune-size = Freizugebender Speicher: { $size }
prune-empty-containers = Es gibt keine gestoppten Container zum Aufräumen.
prune-empty-images = Es gibt keine ungenutzten Images zum Aufräumen.
prune-empty-volumes = Es gibt keine ungenutzten Volumes zum Aufräumen.
prune-empty-networks = Es gibt keine ungenutzten Netzwerke zum Aufräumen.
prune-done =
    { $n ->
        [one] { $n } Element entfernt
       *[other] { $n } Elemente entfernt
    }
prune-failed =
    { $n ->
        [one] { $n } Element konnte nicht entfernt werden: { $errors }
       *[other] { $n } Elemente konnten nicht entfernt werden: { $errors }
    }

bulk-menu-title = Gruppenaktionen
bulk-menu-intro = Sie wählen eine Gruppe; die Aktion betrifft alle ihre Container.
bulk-more = ... und { $n } weitere
bulk-group-project = Compose-Projekt { $name } ({ $n } Container)
bulk-group-service = Compose-Dienst { $name } ({ $n } Container)
bulk-group-visible = Sichtbare Container ({ $n })
bulk-stop = Stoppen
bulk-restart = Neu starten
bulk-pause = Pausieren
bulk-unpause = Fortsetzen
bulk-remove = Die gestoppten entfernen
bulk-confirm-stop =
    { $n ->
        [one] { $n } Container aus { $group } stoppen?
       *[other] { $n } Container aus { $group } stoppen?
    }
bulk-confirm-restart =
    { $n ->
        [one] { $n } Container aus { $group } neu starten?
       *[other] { $n } Container aus { $group } neu starten?
    }
bulk-confirm-pause =
    { $n ->
        [one] { $n } Container aus { $group } pausieren?
       *[other] { $n } Container aus { $group } pausieren?
    }
bulk-confirm-unpause =
    { $n ->
        [one] { $n } Container aus { $group } fortsetzen?
       *[other] { $n } Container aus { $group } fortsetzen?
    }
bulk-confirm-remove =
    { $n ->
        [one] { $n } gestoppten Container aus { $group } entfernen?
       *[other] { $n } gestoppte Container aus { $group } entfernen?
    }
bulk-note-none = Hier gibt es nichts, worauf sich Gruppenaktionen anwenden ließen.
bulk-note-nothing = Kein Container der Gruppe befindet sich in einem Zustand, auf den diese Aktion anwendbar ist.
bulk-done =
    { $n ->
        [one] Bei { $n } Container ausgeführt
       *[other] Bei { $n } Containern ausgeführt
    }
bulk-failed =
    { $n ->
        [one] { $n } Container ist fehlgeschlagen: { $errors }
       *[other] { $n } Container sind fehlgeschlagen: { $errors }
    }

compose-title = Compose
compose-menu-title = Compose-Projekt { $project }
compose-up-project = Up: das ganze Projekt
compose-up-service = Up: Dienst { $name }
compose-rebuild = Neu bauen und up: Dienst { $name }
compose-restart = Neu starten: Dienst { $name }
compose-down = Down: das ganze Projekt
compose-edit = Compose-Datei bearbeiten
compose-edit-pick-title = Welche Compose-Datei?
compose-confirm-up-project = Jeden Dienst des Projekts { $project } starten?
compose-confirm-up-service = Den Dienst des Projekts { $project } starten?
compose-confirm-rebuild = Das Image neu bauen und den Dienst des Projekts { $project } neu erstellen?
compose-confirm-restart = Den Dienst des Projekts { $project } neu starten?
compose-confirm-down = Die Container und Netzwerke des Projekts { $project } stoppen und entfernen? Volumes und Images bleiben erhalten.
compose-recreate = Neu erstellen: Dienst { $name }
compose-down-volumes = Down und Volumes löschen: das ganze Projekt
compose-confirm-recreate = Den Container des Dienstes von Projekt { $project } neu erstellen (gleiches Image, ohne neu zu bauen)?
compose-confirm-down-volumes = Die Container, Netzwerke UND VOLUMES des Projekts { $project } stoppen und entfernen? Die Daten in den Volumes gehen für immer verloren.
compose-volumes = Volumes, die gelöscht werden ({ $n }):
compose-volumes-none = Es ist kein benanntes Volume des Projekts bekannt; nur in der Compose-Datei deklarierte Volumes werden ebenfalls gelöscht.
compose-command = Befehl: { $command }
compose-running = läuft
compose-exited = Exit-Code { $code }
compose-failed = konnte nicht ausgeführt werden: { $message }
compose-close = beliebige Taste schließt
compose-done = Compose-Befehl beendet
compose-exit = Der Compose-Befehl wurde mit Exit-Code { $code } beendet
compose-note-no-tool = Compose ist nicht verfügbar: weder `docker compose` noch `docker-compose` ließ sich ausführen.
compose-note-no-project = Die Auswahl hat kein Compose-Projekt (oder keinen Dienst, auf den sich einwirken ließe).
compose-note-no-directory = Das Projektverzeichnis liegt nicht auf diesem Rechner, daher lässt sich Compose dafür nicht ausführen.
compose-note-needs-files = Die Compose-Datei liegt auf dem anderen Rechner, daher ist diese Aktion mit einem entfernten Daemon nicht verfügbar.
compose-note-remote-plugin = Mit einem entfernten Daemon lässt sich nur das Plugin `docker compose` verwenden (nicht `docker-compose`).
compose-note-no-editor = Es ist kein Editor definiert: setzen Sie $VISUAL oder $EDITOR.
compose-note-busy = Ein Compose-Befehl läuft noch.
edit-not-editable = { $path } kann nicht bearbeitet werden: { $why }

web-none = Kein veröffentlichter TCP-Port zum Öffnen
web-menu-title = Im Browser öffnen
error-open-browser = Browser wird geöffnet
error-config = Ungültige Konfigurationsdatei { $path }
error-config-read = Die Konfigurationsdatei { $path } kann nicht gelesen werden
config-unknown =
    { $n ->
        [one] Unbekannte Option in der Konfiguration ignoriert: { $names }
       *[other] Unbekannte Optionen in der Konfiguration ignoriert: { $names }
    }

custom-confirm = Benutzerdefinierten Befehl { $name } ausführen?
custom-attach-note = Er übernimmt das Terminal, bis er endet.
custom-done = Benutzerdefinierter Befehl beendet
custom-exit = Der benutzerdefinierte Befehl wurde mit Exit-Code { $code } beendet

cli-help =
    bitacle-node { $version } - eine Terminaloberfläche für Docker

    Aufruf: bitacle-node [Optionen]

    Optionen:
      --config <file>   Diese Konfigurationsdatei statt der Standarddatei lesen
      --print-config    Die wirksame Konfiguration ausgeben und beenden
      --host <name|url> Docker-Daemon: ein Name aus der Serverdatei oder eine URL (wie DOCKER_HOST)
      --hosts <file>    Datei mit benannten Servern (Standard: hosts.toml neben der Konfiguration)
      --list-hosts      Die konfigurierten Server auflisten und beenden
      --color [<when>]  Farben: auto (Standard: ein Terminal ohne NO_COLOR oder TERM=dumb), always oder never; --no-color ist never
      --logs-dir <dir>  Verzeichnis für gespeicherte Logs (absolut, ohne ..; überschreibt [logs] dir)
      --lang <code>     Sprache der Texte (überschreibt die Konfiguration und das Locale)
      --list-languages  Die Sprachen (Code, eigener Name, Status) auflisten und beenden
      --status <icon|text>  Wie der STATUS des Containers dargestellt wird (überschreibt [ui] status)
      --theme <name>  Farbschema: dark (Standard), light, mono, nord, dracula, gruvbox-dark... alle im Menü Y (überschreibt [theme] name)
      --theme-<name> <value>  Eine Farbe des Schemas, z. B. --theme-accent cyan (Name, #RRGGBB oder reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Sekunden zwischen den Statistikabfragen der Tabelle (1-3600, Standard 5)
      --stats-detail-interval <s>  Sekunden zwischen den Statistikabfragen des Detailbereichs (1-3600, Standard 5)
      --stats-table / --no-stats-table  Die Statistikspalten der Tabelle überwachen oder nicht
      --hide-stopped / --no-hide-stopped  Mit ausgeblendeten gestoppten Elementen starten oder nicht
      --show-self / --no-show-self  Den Container, in dem bitacle-node läuft, anzeigen oder nicht
      --mouse / --no-mouse  Die Maus erfassen oder nicht
      --logs-timestamps / --no-logs-timestamps  Logs beginnen mit Zeitstempeln oder nicht
      --logs-tail <n>   Zuerst angeforderte Logzeilen (überschreibt [logs] tail)
      --logs-since <t>  Nur Logs, die neuer sind als dies (30s, 10m, 2h, 1d; überschreibt [logs] since)
      --logs-timezone <name>  Zeitzone der Logzeiten (IANA-Name; Standard: TZ, sonst UTC)
      --logs-timestamp-format <fmt>  strftime-Format der Logzeiten (Standard %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  stderr-Zeilen der Logs anzeigen oder ausblenden
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  Die Logsuche unterscheidet Groß-/Kleinschreibung oder nicht
      --stats-history <n>  Für die Diagramme behaltene Messwerte (2-3600)
      --key <action=key>  Eine Aktion neu belegen, z. B. --key quit=ctrl+x (wiederholbar)
      --set <key=value>  Jede Option der Konfiguration, z. B. --set logs.tail=50 (wiederholbar)
      --save / --no-save  Im Programm vorgenommene Änderungen merken (oder nicht) (Standard: merken)
      --reset-state     Zuerst die Datei der gemerkten Änderungen löschen
      -h, --help        Diese Hilfe anzeigen und beenden
      -V, --version     Die Version anzeigen und beenden

    Die Statistiken werden für jeweils einen Container abgefragt, verteilt über das Intervall.
    Die Option history ([stats] history) ist eine Anzahl von Messwerten: die Diagramme decken history x interval ab.
cli-error-value = Ungültiger Wert für { $option }: { $why }
print-state-file = # Zustandsdatei (im Programm vorgenommene Änderungen): { $path }
state-corrupt = Der gespeicherte Zustand { $path } wird ignoriert: { $message }
state-save-failed = Der Zustand konnte nicht gespeichert werden: { $message }
origin-default = Standard
origin-file = Datei
origin-saved = gespeichert
origin-cli = Kommandozeile
cli-error-unknown = Unbekannte Option: { $option }
cli-error-missing = Die Option { $option } benötigt einen Wert
cli-error-lang = Nicht unterstützte Sprache { $lang } (verwenden Sie eine von: { $supported })
cli-error-interval = Ungültige Sekundenzahl: { $value } (verwenden Sie 1-3600; Dezimalzahlen sind erlaubt)

search-count =
    { $total ->
        [0] Keine Treffer
       *[other] { $current }/{ $total }
    }
search-prev = < zurück
search-next = weiter >

action-save-logs = Logs speichern
save-logs-done = Logs gespeichert in { $path }
save-logs-failed = Die Logs konnten nicht gespeichert werden: { $message }
save-logs-none = Öffnen Sie die Logs (d), um sie zu speichern
save-logs-no-dir = Kein Datenverzeichnis: setzen Sie HOME oder XDG_DATA_HOME
filter-field-all = alle
filter-field-name = Name
filter-field-image = Image
filter-field-status = Status
filter-field-ports = Ports
key-filter-field = Filterfeld wechseln
jump-none = Keine zugehörigen Elemente ({ $kind }) für { $name }

help-context-status = Statussymbole (Spalte STATUS; einfache ASCII-Symbole)
status-help-running = läuft (grün)
status-help-unhealthy = läuft, aber nicht gesund (rot)
status-help-starting = läuft, Gesundheitsprüfung startet (gelb)
status-help-paused = pausiert (gelb)
status-help-restarting = startet neu (gelb)
status-help-created = erstellt, nie gestartet (grau)
status-help-exited = beendet: grau bei Code 0, sonst rot mit dem Code (x 137 | 5 min)
status-help-dead = tot (rot)
status-unit-second = s
status-unit-minute = min
status-unit-hour = Std
status-unit-day = T
status-unit-week = W
status-unit-month = Mon
status-unit-year = J
status-under-second = <1 s
cli-error-status = Ungültiger --status: { $value } (verwenden Sie icon oder text)
cli-error-color = Ungültiger --color: { $value } (verwenden Sie auto, always oder never)

error-host-tls = Diese Version von bitacle-node kann TLS (https:// oder DOCKER_TLS_VERIFY) für { $host } nicht verwenden: nutzen Sie ssh:// oder ein einfaches tcp:// in einem vertrauenswürdigen Netzwerk.
error-host-scheme = Der Docker-Host { $host } wird nicht unterstützt: verwenden Sie unix://, tcp://, http:// oder ssh://.
error-unreachable = Der Docker-Daemon ist nicht erreichbar: prüfen Sie Host und Netzwerk, ob er läuft und, bei ssh://, ob `ssh` sich ohne Rückfrage anmelden kann
error-socket-permission = Keine Berechtigung für den Docker-Socket: Ihr Benutzer ist wahrscheinlich nicht in der Gruppe docker
error-timeout = Der Docker-Daemon hat nicht rechtzeitig geantwortet
help-remote-heading = Entfernter Docker-Daemon
help-remote-custom = Benutzerdefinierte Befehle laufen auf DIESEM Rechner, nicht auf dem entfernten.
help-remote-compose = Compose: aus der Ferne funktionieren nur restart und down (die Dateien liegen auf dem anderen Rechner, daher gibt es auch kein «Compose-Datei bearbeiten»).
custom-remote-note = Er läuft auf diesem Rechner, nicht auf dem entfernten Daemon.
compose-remote-target = Auf dem entfernten Daemon { $host }

error-hosts = Ungültige Serverdatei { $path }
error-hosts-read = Die Serverdatei { $path } kann nicht gelesen werden
error-host-unknown = Unbekannter Server { $name }. Verfügbar: { $available }
hosts-unknown = Unbekannter Schlüssel in der Serverdatei ignoriert: { $key }
hosts-permissions = Zu offene Berechtigungen für { $path } (Modus { $mode })
print-hosts-file = # Serverdatei: { $path }
print-host = # Server: { $name } { $url }

key-settings = Server / Einstellungen bearbeiten
key-theme = Farbschema
key-hosts = mit anderem Server verbinden
key-menu = Menü
settings-menu-title = Bearbeiten
settings-edit-hosts = Die Server bearbeiten (hosts.toml)
settings-edit-config = Die Konfiguration bearbeiten (config.toml)
settings-language = Sprache
settings-theme = Farbschema
language-menu-title = Sprache
theme-menu-title = Farbschema
hosts-menu-title = Server
main-menu-title = Menü
language-saved = Sprache gespeichert; sie ändert sich nach einem Neustart von bitacle-node.
settings-invalid-title = Die Datei ist nicht gültig
settings-edit-again = Erneut bearbeiten
settings-discard = Meine Änderungen verwerfen
settings-hosts-applied = Server neu geladen: { $n ->
    [one] { $n } Server
   *[other] { $n } Server
}.
settings-hosts-restart = Der verwendete Server hat sich geändert: starten Sie bitacle-node neu, um sich mit ihm zu verbinden.
settings-config-applied = Konfiguration neu geladen.
settings-config-restart = Neu laden abgeschlossen; die Sprache ändert sich erst nach einem Neustart von bitacle-node.
settings-failed = Der Editor konnte nicht geöffnet werden: { $message }
template-hosts =
    # Benannte Docker-Server: verwenden Sie sie mit --host NAME.
    # Diese Datei ist privat (Modus 600). Schreiben Sie nie ein Passwort in eine URL.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Produktion"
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
    # Konfiguration von bitacle-node. Jede Zeile ist optional; ein Wert hier wird von der Kommandozeile überschrieben.
    #
    # language = "de"
    # hide_stopped = false
    # show_self = false
    # mouse = true
    # color = "auto"   # auto, always oder never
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
settings-no-path = Für diese Datei gibt es keinen Ort: setzen Sie $HOME oder $XDG_CONFIG_HOME.

# Menü eines Elements (Tastatur x, Rechtsklick)
action-compose = Compose...
action-bulk = Gruppenaktionen...
action-tools = Werkzeuge...
action-jump = Zugehörige anzeigen: { $kind }
action-copy-id = ID kopieren
action-copy-name = Namen kopieren
action-copy-image = Image kopieren (repo:tag)
action-filter-by = Nach { $value } filtern
menu-empty = Keine Aktionen für dieses Element
copied = In die Zwischenablage kopiert (benötigt OSC-52-Unterstützung im Terminal)

action-alias = Label bearbeiten
alias-editing = Label: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = das Label des Elements ändern
key-columns = Spalten ein-, ausblenden und in der Größe ändern
enter-no-containers = Kein Container verwendet dieses Element
enter-no-volumes = Dieser Container hat keine Volumes

help-state-on = an
help-state-off = aus
key-settings-where = Einstellungen: die Bearbeiten-Taste oben ({ $key }) öffnet die Konfiguration und die Server; dort lassen sich die Tasten neu belegen.
history-size = GRÖSSE
history-command = BEFEHL
sub-project-logs = Projekt-Logs
processes-container = CONTAINER
key-stderr = stderr-Zeilen ein-/ausblenden
key-search-case = Suche: Groß-/Kleinschreibung an/aus
key-scroll-horizontal = seitlich scrollen
logs-format-invalid = Ungültiges Zeitstempelformat { $format }; der Standard wird verwendet
