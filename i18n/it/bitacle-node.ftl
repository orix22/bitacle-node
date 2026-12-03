# Texts of bitacle-node, Italian.

tab-images = Immagini
tab-services = Servizi
tab-containers = Container
tab-volumes = Volumi
tab-networks = Reti

col-tags = TAG
col-size = DIMENSIONE
col-used-by = USATO DA
col-project = PROGETTO
col-service = SERVIZIO
col-running = IN ESECUZIONE
col-name = NOME
col-image = IMMAGINE
col-status = STATO
col-ports = PORTE
col-driver = DRIVER
col-scope = AMBITO
col-containers = CONTAINER

title-running =
    { $n ->
        [one] { $n } container in esecuzione
       *[other] { $n } container in esecuzione
    }
host-local = locale

help-title = Aiuto
help-close = Chiudi
button-accept = Accetta
button-cancel = Annulla
help-context-global = Globale
help-context-tables = Tabelle
help-context-detail = Pannello di dettaglio e log
help-context-menus = Menu e conferme
help-context-mouse = Mouse
key-help = aiuto
key-quit = esci
key-quit-ctrl = esci (anche durante la digitazione o in un popup)
key-tabs = schede
key-tab-step = scheda precedente / successiva
key-back = indietro
key-actions = azioni
key-bulk = azioni di gruppo
key-bulk-example = Azioni di gruppo ({ $key }): applica un'azione a un intero gruppo di container, ad es. fermare tutti i container del progetto X.
key-compose = compose
key-rebuild = ricostruisci
key-prune = strumenti di pulizia
key-shell = shell (nuovo processo)
key-web = web
key-attach = collega (processo principale)
key-timestamps = timestamp
key-mouse = mouse
key-redraw = ridisegna lo schermo
key-move = spostati
key-move-fast = spostamento rapido (10 righe)
key-first-last = prima / ultima riga
key-follow = segui
key-jump-images = immagini correlate
key-jump-services = servizi correlati
key-jump-containers = container correlati
key-jump-volumes = volumi correlati
key-jump-networks = reti correlate
key-sort = ordina
key-unsort = non ordinare
key-filter = filtra
key-hide-stopped = nascondi fermi
key-clear-filter = rimuovi il filtro
key-view = vista
key-subview = sottovista precedente / successiva
key-subview-direct = sottovista per numero
key-subview-to = sottovista: { $prev } > { $next }
key-focus = focus
key-leave-focus = lascia il focus
key-size = dimensione pannello
key-hide-panel = nascondi pannello
key-scroll = scorri
key-top-bottom = inizio / fine (con il focus)
key-search = cerca nei log (con il focus)
key-next-match = corrispondenza successiva/precedente
key-save-logs = salva i log
key-save-logs-note = Il salvataggio scrive le righe contenute nel pannello (non tutta la cronologia) in un nuovo file in ~/.local/share/bitacle-node/logs (o [logs] dir); nulla viene mai sovrascritto
key-stats-note = Le statistiche vengono lette ogni interval secondi (stats interval e detail_interval, 5 per impostazione predefinita); i grafici conservano history campioni, quindi coprono history x interval secondi
key-menu-move = spostati nel menu
key-menu-choose = scegli
key-menu-confirm = conferma il pulsante selezionato (uno distruttivo parte su No)
key-menu-cancel = annulla (anche n); Tab o frecce: cambia pulsante
mouse-tab = Clic su una scheda: aprila
mouse-row = Clic su una riga: selezionala
mouse-double = Doppio clic su una riga: seguila (Enter)
mouse-wheel = Rotella: spostati nella tabella, scorri il pannello o questo aiuto
mouse-header = Clic sul titolo di una colonna: ordina per essa
mouse-path = Clic su una parte del percorso del titolo: torna lì
mouse-subview = Clic su una vista del pannello: mostrala
mouse-border = Trascina il bordo del pannello: ridimensionalo
mouse-filter = Clic sul filtro: scrivi al suo interno
mouse-search = Clic sulla barra di ricerca o sulle sue frecce: scrivi o scorri le corrispondenze
mouse-right = Clic destro su una riga: menu delle azioni per essa
mouse-menu = Clic su un'opzione di un menu o su Sì / No: sceglila
mouse-help = Clic fuori da questa finestra o su Chiudi: chiudila
mouse-toggle = { $key } disattiva il mouse per selezionare il testo (oppure Shift + trascina)
mouse-off = mouse disattivato ({ $key } lo attiva)
error-line = errore: { $message }

error-docker-timeout = Docker non ha risposto entro { $secs } s
error-connect = connessione al demone Docker
error-list-containers = elenco dei container
error-list-images = elenco delle immagini
error-list-volumes = elenco dei volumi
error-list-networks = elenco delle reti
error-read-events = lettura degli eventi del terminale
error-event-sources = sorgenti di eventi interrotte

sub-inspect = Ispeziona
sub-logs = Log
sub-history = Cronologia
sub-usage = Utilizzo
sub-containers = Container
sub-config = Configurazione

detail-empty = Nulla di selezionato
detail-loading = Caricamento...
detail-none = Niente da mostrare
detail-no-logs = Ancora nessuna riga di log
detail-following = in corso
config-none = Nessuna etichetta Compose
usage-size = Dimensione: { $size }
usage-refs =
    { $n ->
        [one] Usato da { $n } container
       *[other] Usato da { $n } container
    }
usage-unavailable = non disponibile
usage-unknown = Utilizzo non riportato dal demone
usage-not-in-use = Non in uso: la dimensione di un volume può essere letta solo mentre un container lo usa

error-inspect = ispezione dell'elemento
error-history = lettura della cronologia dell'immagine
error-usage = lettura dell'uso del disco
error-logs = lettura dei log

sub-stats = Statistiche
sub-processes = Processi
stats-waiting = In attesa del primo campione...
stats-cpu = CPU { $pct } %
stats-memory = Memoria { $used }
stats-memory-limit = Memoria { $used } / { $limit }
stats-network = Rete  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Disco  lettura { $read }  scrittura { $write }
link-connecting = o connessione
link-reconnecting = o riconnessione tra { $secs } s
error-stats = lettura delle statistiche
error-stopped = Il container non ha processi perché è fermo
error-stopped-stats = Il container non ha statistiche perché è fermo
error-paused = Il container è in pausa: non ha processi né statistiche finché non viene ripreso
error-gone = L'elemento non esiste più
error-forbidden = Docker ha rifiutato la richiesta (permesso negato)
error-conflict = L'elemento è in uno stato che non lo consente
error-top = elenco dei processi

col-memory = MEMORIA

action-shell = Shell (nuovo processo)
action-attach = Collega (processo principale)
action-start = Avvia
action-stop = Ferma
action-restart = Riavvia
action-pause = Pausa
action-unpause = Riprendi
action-web = Apri nel browser
action-remove = Rimuovi
menu-title = Azioni: { $name }
columns-menu-title = Colonne
columns-menu-hint = Enter mostra/nascondi, Sinistra/Destra larghezza, r reimposta
confirm-title = Conferma
alert-title = Avviso
confirm-yes = Enter: conferma
confirm-no = Esc: annulla
confirm-container-shell = Aprire una shell (un NUOVO processo) nel container { $name }? Digita exit per tornare.
confirm-container-attach = Collegarsi all'input e all'output del processo principale (PID 1) del container { $name }? Un servizio normale non vi scrive nulla: uno schermo vuoto non è un errore.
attach-warning = Ctrl-P Ctrl-Q lo lascia in esecuzione. Ctrl-D o exit possono fermare il processo principale (e il container).
attach-header = { $name } - processo principale. Ctrl-P Ctrl-Q per uscire.
attach-silence = Nessun output dal processo principale (è normale). Ctrl-P Ctrl-Q per uscire.
attach-no-tty = Questo container non ha TTY: l'output potrebbe apparire non formattato.
confirm-container-start = Avviare il container { $name }?
confirm-container-stop = Fermare il container { $name }?
confirm-container-restart = Riavviare il container { $name }?
confirm-container-pause = Mettere in pausa il container { $name }?
confirm-container-unpause = Riprendere il container { $name }?
confirm-container-remove = Rimuovere il container { $name }? I suoi dati nel container andranno persi.
confirm-image-remove = Rimuovere l'immagine { $name }?
confirm-volume-remove = Rimuovere il volume { $name }? I suoi dati andranno persi.
confirm-network-remove = Rimuovere la rete { $name }?
impact-container-privileged = Questo container è PRIVILEGIATO: una shell al suo interno ha un accesso quasi completo all'host.
impact-none = Nient'altro è interessato.
impact-image-used =
    { $n ->
        [one] Usata da { $n } container: { $names }
       *[other] Usata da { $n } container: { $names }
    }
impact-volume-used =
    { $n ->
        [one] Montato da { $n } container: { $names }
       *[other] Montato da { $n } container: { $names }
    }
impact-network-used =
    { $n ->
        [one] Connessa a { $n } container: { $names }
       *[other] Connessa a { $n } container: { $names }
    }
impact-container-service = Appartiene al servizio { $service }, che potrebbe riavviarlo.

filter-active = filtro: { $text }
filter-editing = filtro: { $text }_
filter-hide-stopped = fermi nascosti
error-shell = Impossibile aprire una shell nel container
error-attach = Impossibile collegarsi al container

tools-builder-prune = Cache di build: inutilizzata
tools-builder-prune-all = Cache di build: tutta
tools-builder-prune-old = Cache di build: più vecchia di 24 ore
tools-image-prune-all = Immagini senza container
tools-system-prune-all = Tutto ciò che è inutilizzato (system prune -a)
tools-confirm-builder-prune = Rimuovere la cache di build che nessuno usa? (docker builder prune)
tools-confirm-builder-prune-all = Rimuovere TUTTA la cache di build? Le prossime build ripartiranno da zero. (docker builder prune -a)
tools-confirm-builder-prune-old = Rimuovere la cache di build più vecchia di 24 ore? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Rimuovere ogni immagine che nessun container usa, con tag o senza? (docker image prune -a)
tools-confirm-system-prune-all = Rimuovere TUTTI i container fermi, le reti inutilizzate, le immagini inutilizzate e l'intera cache di build? I volumi vengono mantenuti. (docker system prune -a)
tools-host-local = Su: questa macchina
tools-host-remote = Su: { $host }
tools-size = Spazio da liberare: almeno { $size }
tools-size-unknown = Lo spazio da liberare non è noto in anticipo.
tools-armed = QUESTO NON PUÒ ESSERE ANNULLATO. Premi di nuovo sì per eseguirlo.
tools-done = Pulizia completata: { $size } liberati
tools-failed = Parte della pulizia non è riuscita: { $errors }

prune-menu-title = Pulisci
prune-containers = Container fermi
prune-images = Immagini inutilizzate
prune-volumes = Volumi inutilizzati
prune-networks = Reti inutilizzate
prune-confirm-containers =
    { $n ->
        [one] Rimuovere { $n } container fermo?
       *[other] Rimuovere { $n } container fermi?
    }
prune-confirm-images =
    { $n ->
        [one] Rimuovere { $n } immagine inutilizzata?
       *[other] Rimuovere { $n } immagini inutilizzate?
    }
prune-confirm-volumes =
    { $n ->
        [one] Rimuovere { $n } volume inutilizzato? I suoi dati andranno persi.
       *[other] Rimuovere { $n } volumi inutilizzati? I loro dati andranno persi.
    }
prune-confirm-networks =
    { $n ->
        [one] Rimuovere { $n } rete inutilizzata?
       *[other] Rimuovere { $n } reti inutilizzate?
    }
prune-more = ... e altri { $n }
prune-size = Spazio da liberare: { $size }
prune-empty-containers = Non ci sono container fermi da pulire.
prune-empty-images = Non ci sono immagini inutilizzate da pulire.
prune-empty-volumes = Non ci sono volumi inutilizzati da pulire.
prune-empty-networks = Non ci sono reti inutilizzate da pulire.
prune-done =
    { $n ->
        [one] Rimosso { $n } elemento
       *[other] Rimossi { $n } elementi
    }
prune-failed =
    { $n ->
        [one] { $n } elemento non è stato rimosso: { $errors }
       *[other] { $n } elementi non sono stati rimossi: { $errors }
    }

bulk-menu-title = Azioni di gruppo
bulk-menu-intro = Sceglierai un gruppo; l'azione riguarda tutti i suoi container.
bulk-more = ... e altri { $n }
bulk-group-project = Progetto Compose { $name } ({ $n } container)
bulk-group-service = Servizio Compose { $name } ({ $n } container)
bulk-group-visible = Container visibili ({ $n })
bulk-stop = Ferma
bulk-restart = Riavvia
bulk-pause = Pausa
bulk-unpause = Riprendi
bulk-remove = Rimuovi quelli fermi
bulk-confirm-stop =
    { $n ->
        [one] Fermare { $n } container di { $group }?
       *[other] Fermare { $n } container di { $group }?
    }
bulk-confirm-restart =
    { $n ->
        [one] Riavviare { $n } container di { $group }?
       *[other] Riavviare { $n } container di { $group }?
    }
bulk-confirm-pause =
    { $n ->
        [one] Mettere in pausa { $n } container di { $group }?
       *[other] Mettere in pausa { $n } container di { $group }?
    }
bulk-confirm-unpause =
    { $n ->
        [one] Riprendere { $n } container di { $group }?
       *[other] Riprendere { $n } container di { $group }?
    }
bulk-confirm-remove =
    { $n ->
        [one] Rimuovere { $n } container fermo di { $group }?
       *[other] Rimuovere { $n } container fermi di { $group }?
    }
bulk-note-none = Qui non c'è nulla a cui applicare azioni di gruppo.
bulk-note-nothing = Nessun container del gruppo è in uno stato a cui questa azione si applica.
bulk-done =
    { $n ->
        [one] Fatto su { $n } container
       *[other] Fatto su { $n } container
    }
bulk-failed =
    { $n ->
        [one] { $n } container non riuscito: { $errors }
       *[other] { $n } container non riusciti: { $errors }
    }

compose-title = Compose
compose-menu-title = Progetto Compose { $project }
compose-up-project = Up: l'intero progetto
compose-up-service = Up: servizio { $name }
compose-rebuild = Ricostruisci e up: servizio { $name }
compose-restart = Riavvia: servizio { $name }
compose-down = Down: l'intero progetto
compose-edit = Modifica il file Compose
compose-edit-pick-title = Quale file Compose?
compose-confirm-up-project = Avviare ogni servizio del progetto { $project }?
compose-confirm-up-service = Avviare il servizio del progetto { $project }?
compose-confirm-rebuild = Ricostruire l'immagine e ricreare il servizio del progetto { $project }?
compose-confirm-restart = Riavviare il servizio del progetto { $project }?
compose-confirm-down = Fermare e rimuovere i container e le reti del progetto { $project }? Volumi e immagini vengono mantenuti.
compose-recreate = Ricrea: servizio { $name }
compose-down-volumes = Down ed eliminazione dei volumi: tutto il progetto
compose-confirm-recreate = Ricreare il container del servizio del progetto { $project } (stessa immagine, senza ricostruire)?
compose-confirm-down-volumes = Fermare e rimuovere i container, le reti E I VOLUMI del progetto { $project }? I dati nei volumi vanno persi per sempre.
compose-volumes = Volumi che verranno eliminati ({ $n }):
compose-volumes-none = Nessun volume con nome usato dal progetto è noto; anche i volumi dichiarati solo nel file Compose vengono eliminati.
compose-command = Comando: { $command }
compose-running = in esecuzione
compose-exited = codice di uscita { $code }
compose-failed = impossibile eseguire: { $message }
compose-close = un tasto qualsiasi chiude
compose-done = Comando Compose terminato
compose-exit = Comando Compose terminato con codice di uscita { $code }
compose-note-no-tool = Compose non è disponibile: né `docker compose` né `docker-compose` possono essere eseguiti.
compose-note-no-project = La selezione non ha un progetto Compose (o un servizio su cui agire).
compose-note-no-directory = La directory del progetto non è su questa macchina, quindi Compose non può essere eseguito per essa.
compose-note-needs-files = Il file Compose è sull'altra macchina, quindi questa azione non è disponibile con un demone remoto.
compose-note-remote-plugin = Con un demone remoto si può usare solo il plugin `docker compose` (non `docker-compose`).
compose-note-no-editor = Nessun editor definito: imposta $VISUAL o $EDITOR.
compose-note-busy = Un comando Compose è ancora in esecuzione.
edit-not-editable = Impossibile modificare { $path }: { $why }

web-none = Nessuna porta TCP pubblicata da aprire
web-menu-title = Apri nel browser
error-open-browser = apertura del browser
error-config = File di configurazione { $path } non valido
error-config-read = Impossibile leggere il file di configurazione { $path }
config-unknown =
    { $n ->
        [one] Opzione sconosciuta ignorata nella configurazione: { $names }
       *[other] Opzioni sconosciute ignorate nella configurazione: { $names }
    }

custom-confirm = Eseguire il comando personalizzato { $name }?
custom-attach-note = Prende il controllo del terminale finché non termina.
custom-done = Comando personalizzato terminato
custom-exit = Comando personalizzato terminato con codice di uscita { $code }

cli-help =
    bitacle-node { $version } - un'interfaccia da terminale per Docker

    Uso: bitacle-node [opzioni]

    Opzioni:
      --config <file>   Legge questo file di configurazione invece di quello predefinito
      --print-config    Stampa la configurazione effettiva ed esce
      --host <name|url> Demone Docker: un nome del file degli host, o un URL (come DOCKER_HOST)
      --hosts <file>    File degli host con i server con nome (predefinito: hosts.toml accanto alla configurazione)
      --list-hosts      Elenca i server configurati ed esce
      --color [<when>]  Colori: auto (predefinito: un terminale senza NO_COLOR né TERM=dumb), always o never; --no-color è never
      --logs-dir <dir>  Directory dove vanno i log salvati (assoluta, senza ..; sostituisce [logs] dir)
      --lang <code>     Lingua dei testi (sostituisce la configurazione e la localizzazione)
      --list-languages  Elenca le lingue (codice, nome proprio, stato) ed esce
      --status <icon|text>  Come viene disegnato lo STATO del container (sostituisce [ui] status)
      --theme <name>  Tema di colori: dark (predefinito), light, mono, nord, dracula, gruvbox-dark... tutti nel menu Y (sostituisce [theme] name)
      --theme-<name> <value>  Un colore del tema, p. es. --theme-accent cyan (nome, #RRGGBB o reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Secondi tra le letture delle statistiche della tabella (1-3600, predefinito 5)
      --stats-detail-interval <s>  Secondi tra le letture delle statistiche di dettaglio (1-3600, predefinito 5)
      --stats-table / --no-stats-table  Monitora o no le colonne delle statistiche della tabella
      --hide-stopped / --no-hide-stopped  Parte con gli elementi fermi nascosti o no
      --show-self / --no-show-self  Mostra o no il contenitore in cui gira bitacle-node
      --mouse / --no-mouse  Cattura il mouse o no
      --logs-timestamps / --no-logs-timestamps  I log iniziano con i timestamp o no
      --logs-tail <n>   Righe di log richieste all'inizio (sostituisce [logs] tail)
      --logs-since <t>  Solo log più recenti di questo (30s, 10m, 2h, 1d; sostituisce [logs] since)
      --logs-timezone <name>  Fuso orario degli orari dei log (nome IANA; predefinito: TZ, altrimenti UTC)
      --logs-timestamp-format <fmt>  Formato strftime degli orari dei log (predefinito %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Mostra o nasconde le righe stderr dei log
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  La ricerca nei log distingue le maiuscole o no
      --stats-history <n>  Campioni conservati per i grafici (2-3600)
      --key <action=key>  Riassegna un'azione, ad es. --key quit=ctrl+x (ripetibile)
      --set <key=value>  Qualsiasi opzione della configurazione, ad es. --set logs.tail=50 (ripetibile)
      --save / --no-save  Ricorda (o no) le modifiche fatte nel programma (predefinito: ricorda)
      --reset-state     Elimina prima il file delle modifiche ricordate
      -h, --help        Mostra questo aiuto ed esce
      -V, --version     Mostra la versione ed esce

    Le statistiche vengono richieste un container alla volta, distribuite lungo l'intervallo.
    L'opzione history ([stats] history) è un numero di campioni: i grafici coprono history x interval.
cli-error-value = Valore non valido per { $option }: { $why }
print-state-file = # file di stato (modifiche fatte nel programma): { $path }
state-corrupt = Stato salvato { $path } ignorato: { $message }
state-save-failed = Impossibile salvare lo stato: { $message }
origin-default = predefinito
origin-file = file
origin-saved = salvato
origin-cli = riga di comando
cli-error-unknown = Opzione sconosciuta: { $option }
cli-error-missing = L'opzione { $option } richiede un valore
cli-error-lang = Lingua non supportata { $lang } (usa una tra: { $supported })
cli-error-interval = Numero di secondi non valido: { $value } (usa 1-3600; sono ammessi i decimali)

search-count =
    { $total ->
        [0] Nessuna corrispondenza
       *[other] { $current }/{ $total }
    }
search-prev = < precedente
search-next = successiva >

action-save-logs = Salva i log
save-logs-done = Log salvati in { $path }
save-logs-failed = Impossibile salvare i log: { $message }
save-logs-none = Apri i log (d) per salvarli
save-logs-no-dir = Nessuna directory dei dati: imposta HOME o XDG_DATA_HOME
filter-field-all = tutto
filter-field-name = nome
filter-field-image = immagine
filter-field-status = stato
filter-field-ports = porte
key-filter-field = cambia il campo del filtro
jump-none = Nessun { $kind } correlato per { $name }

help-context-status = Simboli di stato (colonna STATO; simboli ASCII semplici)
status-help-running = in esecuzione (verde)
status-help-unhealthy = in esecuzione ma non sano (rosso)
status-help-starting = in esecuzione, health check in avvio (giallo)
status-help-paused = in pausa (giallo)
status-help-restarting = in riavvio (giallo)
status-help-created = creato, mai avviato (grigio)
status-help-exited = terminato: grigio se il codice è 0, altrimenti rosso con il codice (x 137 | 5 min)
status-help-dead = morto (rosso)
status-unit-second = s
status-unit-minute = min
status-unit-hour = h
status-unit-day = g
status-unit-week = sett
status-unit-month = mes
status-unit-year = a
status-under-second = <1 s
cli-error-status = --status non valido: { $value } (usa icon o text)
cli-error-color = --color non valido: { $value } (usa auto, always o never)

error-host-tls = Questa build di bitacle-node non può usare TLS (https:// o DOCKER_TLS_VERIFY) per { $host }: usa ssh:// o un semplice tcp:// su una rete fidata.
error-host-scheme = L'host Docker { $host } non è supportato: usa unix://, tcp://, http:// o ssh://.
error-unreachable = Impossibile raggiungere il demone Docker: controlla l'host, la rete, che sia in esecuzione e, per ssh://, che `ssh` possa accedere senza chiedere nulla
error-socket-permission = Nessun permesso per usare il socket di Docker: probabilmente il tuo utente non è nel gruppo docker
error-timeout = Il demone Docker non ha risposto in tempo
help-remote-heading = Demone Docker remoto
help-remote-custom = I comandi personalizzati vengono eseguiti su QUESTA macchina, non su quella remota.
help-remote-compose = Compose: da remoto funzionano solo riavvia e down (i file sono sull'altra macchina, quindi non c'è nemmeno «Modifica il file Compose»).
custom-remote-note = Viene eseguito su questa macchina, non sul demone remoto.
compose-remote-target = Sul demone remoto { $host }

error-hosts = File degli host { $path } non valido
error-hosts-read = Impossibile leggere il file degli host { $path }
error-host-unknown = Server sconosciuto { $name }. Disponibili: { $available }
hosts-unknown = Chiave sconosciuta ignorata nel file degli host: { $key }
hosts-permissions = Permessi troppo aperti su { $path } (modo { $mode })
print-hosts-file = # file degli host: { $path }
print-host = # host: { $name } { $url }

key-settings = modifica server / impostazioni
key-theme = tema di colori
key-hosts = connetti a un altro server
key-menu = menu
settings-menu-title = Modifica
settings-edit-hosts = Modifica i server (hosts.toml)
settings-edit-config = Modifica la configurazione (config.toml)
settings-language = Lingua
settings-theme = Tema
language-menu-title = Lingua
theme-menu-title = Tema di colori
hosts-menu-title = Server
main-menu-title = Menu
language-saved = Lingua salvata; cambia dopo il riavvio di bitacle-node.
settings-invalid-title = Il file non è valido
settings-edit-again = Modifica di nuovo
settings-discard = Scarta le mie modifiche
settings-hosts-applied = Server ricaricati: { $n ->
    [one] { $n } server
   *[other] { $n } server
}.
settings-hosts-restart = Il server in uso è cambiato: riavvia bitacle-node per connetterti.
settings-config-applied = Configurazione ricaricata.
settings-config-restart = Ricaricamento eseguito; la lingua cambia solo dopo il riavvio di bitacle-node.
settings-failed = Impossibile aprire l'editor: { $message }
template-hosts =
    # Server Docker con nome: usali con --host NOME.
    # Questo file è privato per te (modo 600). Non mettere mai una password in un URL.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Produzione"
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
    # Configurazione di bitacle-node. Ogni riga è facoltativa; un valore qui è sostituito dalla riga di comando.
    #
    # language = "en"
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
settings-no-path = Non c'è posto per questo file: imposta $HOME o $XDG_CONFIG_HOME.

# Menu di un elemento (tastiera x, clic destro)
action-compose = Compose...
action-bulk = Azioni di gruppo...
action-tools = Strumenti...
action-jump = Mostra { $kind } correlati
action-copy-id = Copia l'ID
action-copy-name = Copia il nome
action-copy-image = Copia l'immagine (repo:tag)
action-filter-by = Filtra per { $value }
menu-empty = Nessuna azione per questo elemento
copied = Copiato negli appunti (richiede il supporto OSC 52 nel terminale)

action-alias = Modifica l'etichetta
alias-editing = Etichetta: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = cambia l'etichetta dell'elemento
key-columns = mostra, nascondi e ridimensiona colonne
enter-no-containers = Nessun container usa questo elemento
enter-no-volumes = Questo container non ha volumi

help-state-on = attivo
help-state-off = disattivo
key-settings-where = Impostazioni: il tasto di modifica qui sopra ({ $key }) apre la configurazione e i server; i tasti possono essere riassegnati lì.
history-size = DIMENSIONE
history-command = COMANDO
sub-project-logs = Log del progetto
processes-container = CONTENITORE
key-stderr = mostra/nascondi le righe stderr
key-search-case = ricerca: maiuscole sì/no
key-scroll-horizontal = scorri in orizzontale
logs-format-invalid = Formato di data e ora non valido { $format }; si usa quello predefinito
