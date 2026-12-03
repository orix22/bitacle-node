# bitacle-node-en testuak, euskaraz.

tab-images = Irudiak
tab-services = Zerbitzuak
tab-containers = Edukiontziak
tab-volumes = Bolumenak
tab-networks = Sareak

col-tags = ETIKETAK
col-size = TAMAINA
col-used-by = ERABILTZAILEAK
col-project = PROIEKTUA
col-service = ZERBITZUA
col-running = MARTXAN
col-name = IZENA
col-image = IRUDIA
col-status = EGOERA
col-ports = PORTUAK
col-driver = CONTROLADOREA
col-scope = EREMUA
col-containers = EDUKIONTZIAK

title-running =
    { $n ->
        [one] { $n } edukiontzi martxan
       *[other] { $n } edukiontzi martxan
    }
host-local = lokala

help-title = Laguntza
help-close = Itxi
button-accept = Onartu
button-cancel = Utzi
help-context-global = Orokorra
help-context-tables = Taulak
help-context-detail = Xehetasun-panela eta erregistroak
help-context-menus = Menuak eta berrespenak
help-context-mouse = Sagua
key-help = laguntza
key-quit = irten
key-quit-ctrl = irten (idazten ari zarela edo leiho gainerakor batean ere)
key-tabs = fitxak
key-tab-step = aurreko / hurrengo fitxa
key-back = atzera
key-actions = ekintzak
key-bulk = talde-ekintzak
key-bulk-example = Talde-ekintzak ({ $key }): ekintza bat edukiontzi-talde oso bati aplikatu, adib. X proiektuko edukiontzi guztiak gelditu.
key-compose = compose
key-rebuild = berreraiki
key-prune = garbiketa-tresnak
key-shell = shell (prozesu berria)
key-web = weba
key-attach = atxiki (prozesu nagusia)
key-timestamps = denbora-zigiluak
key-mouse = sagua
key-redraw = pantaila berriz marraztu
key-move = mugitu
key-move-fast = mugimendu azkarra (10 lerro)
key-first-last = lehen / azken errenkada
key-follow = jarraitu
key-jump-images = erlazionatutako irudiak
key-jump-services = erlazionatutako zerbitzuak
key-jump-containers = erlazionatutako edukiontziak
key-jump-volumes = erlazionatutako bolumenak
key-jump-networks = erlazionatutako sareak
key-sort = ordenatu
key-unsort = ordena desegin
key-filter = iragazi
key-hide-stopped = gelditutakoak ezkutatu
key-clear-filter = iragazkia kendu
key-view = ikuspegia
key-subview = aurreko / hurrengo azpikuspegia
key-subview-direct = azpikuspegia zenbakiz
key-subview-to = azpikuspegia: { $prev } > { $next }
key-focus = fokua
key-leave-focus = fokutik irten
key-size = panelaren tamaina
key-hide-panel = panela ezkutatu
key-scroll = korritu
key-top-bottom = hasiera / amaiera (fokuarekin)
key-search = erregistroetan bilatu (fokuarekin)
key-next-match = hurrengo/aurreko emaitza
key-save-logs = erregistroak gorde
key-save-logs-note = Gordetzean panelak dituen lerroak (ez historia osoa) ~/.local/share/bitacle-node/logs (edo [logs] dir) karpetako fitxategi berri batean idazten dira; ez da ezer gainidazten
key-stats-note = Estatistikak interval segundoro irakurtzen dira (stats interval eta detail_interval, lehenespenez 5); grafikoek history lagin gordetzen dituzte, beraz history x interval segundo hartzen dituzte
key-menu-move = menuan mugitu
key-menu-choose = aukeratu
key-menu-confirm = fokua duen botoia berretsi (suntsitzaileak Ez-en hasten dira)
key-menu-cancel = utzi (n ere); Tab edo geziak: botoia aldatu
mouse-tab = Klik fitxa batean: ireki
mouse-row = Klik errenkada batean: hautatu
mouse-double = Klik bikoitza errenkada batean: jarraitu (Enter)
mouse-wheel = Gurpila: taulan mugitu, panela edo laguntza hau korritu
mouse-header = Klik zutabe baten izenburuan: haren arabera ordenatu
mouse-path = Klik izenburuko bidearen zati batean: bertara itzuli
mouse-subview = Klik panelaren ikuspegi batean: erakutsi
mouse-border = Panelaren ertza arrastatu: tamaina aldatu
mouse-filter = Klik iragazkian: idatzi
mouse-search = Klik bilaketa-barran edo bere geziatan: idatzi edo emaitzetan zehar ibili
mouse-right = Eskuineko klik errenkada batean: haren ekintzen menua
mouse-menu = Klik menuko aukera batean edo Bai / Ez-en: aukeratu
mouse-help = Klik leiho honetatik kanpo edo Itxi-n: itxi
mouse-toggle = { $key }-k sagua desaktibatzen du testua hautatzeko (edo Shift + arrastatu)
mouse-off = sagua desaktibatuta ({ $key }-k aktibatzen du)
error-line = errorea: { $message }

error-docker-timeout = Dockerrek ez du { $secs } s-tan erantzun
error-connect = Docker daemonera konektatzen
error-list-containers = edukiontziak zerrendatzen
error-list-images = irudiak zerrendatzen
error-list-volumes = bolumenak zerrendatzen
error-list-networks = sareak zerrendatzen
error-read-events = terminaleko gertaerak irakurtzen
error-event-sources = gertaera-iturriak gelditu dira

sub-inspect = Ikuskatu
sub-logs = Erregistroak
sub-history = Historia
sub-usage = Erabilera
sub-containers = Edukiontziak
sub-config = Konfigurazioa

detail-empty = Ez dago ezer hautatuta
detail-loading = Kargatzen...
detail-none = Ez dago erakusteko ezer
detail-no-logs = Oraindik ez dago erregistro-lerrorik
detail-following = jarraitzen
config-none = Compose etiketarik ez
usage-size = Tamaina: { $size }
usage-refs =
    { $n ->
        [one] { $n } edukiontzik erabilia
       *[other] { $n } edukiontzik erabilia
    }
usage-unavailable = ez dago erabilgarri
usage-unknown = Daemonak ez du erabilera jakinarazten
usage-not-in-use = Erabili gabe: bolumen baten tamaina edukiontzi batek erabiltzen duen bitartean bakarrik irakur daiteke

error-inspect = elementua ikuskatzen
error-history = irudiaren historia irakurtzen
error-usage = diskoaren erabilera irakurtzen
error-logs = erregistroak irakurtzen

sub-stats = Estatistikak
sub-processes = Prozesuak
stats-waiting = Lehen lagina zain...
stats-cpu = CPU { $pct } %
stats-memory = Memoria { $used }
stats-memory-limit = Memoria { $used } / { $limit }
stats-network = Sarea  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Diskoa  irakurketa { $read }  idazketa { $write }
link-connecting = o konektatzen
link-reconnecting = o berriz konektatzen { $secs } s barru
error-stats = estatistikak irakurtzen
error-stopped = Edukiontziak ez du prozesurik gelditua dagoelako
error-stopped-stats = Edukiontziak ez du estatistikarik gelditua dagoelako
error-paused = Edukiontzia pausatuta dago: ez du prozesurik ez estatistikarik berrekin arte
error-gone = Elementua ez da dagoeneko existitzen
error-forbidden = Dockerrek eskaera ukatu du (baimenik ez)
error-conflict = Elementua ekintza hau onartzen ez duen egoeran dago
error-top = prozesuak zerrendatzen

col-memory = MEMORIA

action-shell = Shell (prozesu berria)
action-attach = Atxiki (prozesu nagusia)
action-start = Abiarazi
action-stop = Gelditu
action-restart = Berrabiarazi
action-pause = Pausatu
action-unpause = Berrekin
action-web = Nabigatzailean ireki
action-remove = Ezabatu
menu-title = Ekintzak: { $name }
columns-menu-title = Zutabeak
columns-menu-hint = Enter erakutsi/ezkutatu, Ezkerra/Eskuina zabalera, r berrezarri
confirm-title = Berretsi
alert-title = Oharra
confirm-yes = Enter: berretsi
confirm-no = Esc: utzi
confirm-container-shell = Shell bat (prozesu BERRI bat) ireki { $name } edukiontzian? Itzultzeko idatzi exit.
confirm-container-attach = { $name } edukiontziaren prozesu nagusiaren (PID 1) sarrera eta irteerara atxiki? Zerbitzu arrunt batek ez du ezer idazten bertan: pantaila hutsa ez da errorea.
attach-warning = Ctrl-P Ctrl-Q-k askatu egiten du eta martxan uzten du. Ctrl-D edo exit-ek prozesu nagusia (eta edukiontzia) gelditu dezakete.
attach-header = { $name } - prozesu nagusia. Ctrl-P Ctrl-Q irteteko.
attach-silence = Prozesu nagusiak ez du irteerarik (normala da). Ctrl-P Ctrl-Q irteteko.
attach-no-tty = Edukiontzi honek ez du TTYrik: irteerak formaturik gabe ager daiteke.
confirm-container-start = { $name } edukiontzia abiarazi?
confirm-container-stop = { $name } edukiontzia gelditu?
confirm-container-restart = { $name } edukiontzia berrabiarazi?
confirm-container-pause = { $name } edukiontzia pausatu?
confirm-container-unpause = { $name } edukiontzia berrekin?
confirm-container-remove = { $name } edukiontzia ezabatu? Edukiontziko datuak galduko dira.
confirm-image-remove = { $name } irudia ezabatu?
confirm-volume-remove = { $name } bolumena ezabatu? Bere datuak galduko dira.
confirm-network-remove = { $name } sarea ezabatu?
impact-container-privileged = Edukiontzi hau PRIBILEGIATUA da: bertako shell batek ia sarbide osoa du ostalarian.
impact-none = Ez da beste ezer eragiten.
impact-image-used =
    { $n ->
        [one] { $n } edukiontzik erabilia: { $names }
       *[other] { $n } edukiontzik erabilia: { $names }
    }
impact-volume-used =
    { $n ->
        [one] { $n } edukiontzik muntatua: { $names }
       *[other] { $n } edukiontzik muntatua: { $names }
    }
impact-network-used =
    { $n ->
        [one] { $n } edukiontzira konektatua: { $names }
       *[other] { $n } edukiontzira konektatua: { $names }
    }
impact-container-service = { $service } zerbitzuari dagokio, eta honek berriz abiaraz dezake.

filter-active = iragazkia: { $text }
filter-editing = iragazkia: { $text }_
filter-hide-stopped = gelditutakoak ezkutatuta
error-shell = Ezin izan da shell bat ireki edukiontzian
error-attach = Ezin izan da edukiontzira atxiki

tools-builder-prune = Eraikuntza-cachea: erabili gabea
tools-builder-prune-all = Eraikuntza-cachea: guztia
tools-builder-prune-old = Eraikuntza-cachea: 24 ordu baino zaharragoa
tools-image-prune-all = Edukiontzirik gabeko irudiak
tools-system-prune-all = Erabiltzen ez den guztia (system prune -a)
tools-confirm-builder-prune = Inork erabiltzen ez duen eraikuntza-cachea ezabatu? (docker builder prune)
tools-confirm-builder-prune-all = Eraikuntza-cache GUZTIA ezabatu? Hurrengo eraikuntzak hutsetik hasiko dira. (docker builder prune -a)
tools-confirm-builder-prune-old = 24 ordu baino zaharragoa den eraikuntza-cachea ezabatu? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Edukiontzirik erabiltzen ez duen irudi guztiak ezabatu, etiketadunak edo etiketarik gabekoak? (docker image prune -a)
tools-confirm-system-prune-all = Gelditutako edukiontzi GUZTIAK, erabili gabeko sareak, erabili gabeko irudiak eta eraikuntza-cache osoa ezabatu? Bolumenak mantentzen dira. (docker system prune -a)
tools-host-local = Hemen: makina hau
tools-host-remote = Hemen: { $host }
tools-size = Askatuko den lekua: gutxienez { $size }
tools-size-unknown = Askatuko den lekua ez da aldez aurretik ezagutzen.
tools-armed = EZIN DA DESEGIN. Sakatu baiezkoa berriz exekutatzeko.
tools-done = Garbiketa eginda: { $size } askatu dira
tools-failed = Garbiketaren zati batek huts egin du: { $errors }

prune-menu-title = Garbitu
prune-containers = Gelditutako edukiontziak
prune-images = Erabili gabeko irudiak
prune-volumes = Erabili gabeko bolumenak
prune-networks = Erabili gabeko sareak
prune-confirm-containers =
    { $n ->
        [one] { $n } gelditutako edukiontzi ezabatu?
       *[other] { $n } gelditutako edukiontzi ezabatu?
    }
prune-confirm-images =
    { $n ->
        [one] { $n } erabili gabeko irudi ezabatu?
       *[other] { $n } erabili gabeko irudi ezabatu?
    }
prune-confirm-volumes =
    { $n ->
        [one] { $n } erabili gabeko bolumen ezabatu? Bere datuak galduko dira.
       *[other] { $n } erabili gabeko bolumen ezabatu? Haien datuak galduko dira.
    }
prune-confirm-networks =
    { $n ->
        [one] { $n } erabili gabeko sare ezabatu?
       *[other] { $n } erabili gabeko sare ezabatu?
    }
prune-more = ... eta { $n } gehiago
prune-size = Askatuko den lekua: { $size }
prune-empty-containers = Ez dago garbitzeko gelditutako edukiontzirik.
prune-empty-images = Ez dago garbitzeko erabili gabeko irudirik.
prune-empty-volumes = Ez dago garbitzeko erabili gabeko bolumenik.
prune-empty-networks = Ez dago garbitzeko erabili gabeko sarerik.
prune-done =
    { $n ->
        [one] { $n } elementu ezabatu da
       *[other] { $n } elementu ezabatu dira
    }
prune-failed =
    { $n ->
        [one] { $n } elementu ezin izan da ezabatu: { $errors }
       *[other] { $n } elementu ezin izan dira ezabatu: { $errors }
    }

bulk-menu-title = Talde-ekintzak
bulk-menu-intro = Talde bat aukeratuko duzu; ekintzak bere edukiontzi guztiei eragiten die.
bulk-more = ... eta { $n } gehiago
bulk-group-project = { $name } Compose proiektua ({ $n } edukiontzi)
bulk-group-service = { $name } Compose zerbitzua ({ $n } edukiontzi)
bulk-group-visible = Ikusgai dauden edukiontziak ({ $n })
bulk-stop = Gelditu
bulk-restart = Berrabiarazi
bulk-pause = Pausatu
bulk-unpause = Berrekin
bulk-remove = Gelditutakoak ezabatu
bulk-confirm-stop =
    { $n ->
        [one] { $group } taldeko { $n } edukiontzi gelditu?
       *[other] { $group } taldeko { $n } edukiontzi gelditu?
    }
bulk-confirm-restart =
    { $n ->
        [one] { $group } taldeko { $n } edukiontzi berrabiarazi?
       *[other] { $group } taldeko { $n } edukiontzi berrabiarazi?
    }
bulk-confirm-pause =
    { $n ->
        [one] { $group } taldeko { $n } edukiontzi pausatu?
       *[other] { $group } taldeko { $n } edukiontzi pausatu?
    }
bulk-confirm-unpause =
    { $n ->
        [one] { $group } taldeko { $n } edukiontzi berrekin?
       *[other] { $group } taldeko { $n } edukiontzi berrekin?
    }
bulk-confirm-remove =
    { $n ->
        [one] { $group } taldeko gelditutako { $n } edukiontzi ezabatu?
       *[other] { $group } taldeko gelditutako { $n } edukiontzi ezabatu?
    }
bulk-note-none = Hemen ez dago talde-ekintzak aplikatzeko ezer.
bulk-note-nothing = Taldeko edukiontzi batek ere ez dago ekintza hau aplika daitekeen egoeran.
bulk-done =
    { $n ->
        [one] { $n } edukiontzitan eginda
       *[other] { $n } edukiontzitan eginda
    }
bulk-failed =
    { $n ->
        [one] { $n } edukiontzik huts egin du: { $errors }
       *[other] { $n } edukiontzik huts egin dute: { $errors }
    }

compose-title = Compose
compose-menu-title = { $project } Compose proiektua
compose-up-project = Up: proiektu osoa
compose-up-service = Up: { $name } zerbitzua
compose-rebuild = Berreraiki eta up: { $name } zerbitzua
compose-restart = Berrabiarazi: { $name } zerbitzua
compose-down = Down: proiektu osoa
compose-edit = Compose fitxategia editatu
compose-edit-pick-title = Zein Compose fitxategi?
compose-confirm-up-project = { $project } proiektuaren zerbitzu guztiak abiarazi?
compose-confirm-up-service = { $project } proiektuaren zerbitzua abiarazi?
compose-confirm-rebuild = Irudia berreraiki eta { $project } proiektuaren zerbitzua berriz sortu?
compose-confirm-restart = { $project } proiektuaren zerbitzua berrabiarazi?
compose-confirm-down = { $project } proiektuaren edukiontziak eta sareak gelditu eta ezabatu? Bolumenak eta irudiak mantentzen dira.
compose-recreate = Birsortu: { $name } zerbitzua
compose-down-volumes = Down eta bolumenak ezabatu: proiektu osoa
compose-confirm-recreate = { $project } proiektuko zerbitzuaren edukiontzia birsortu (irudi bera, berreraiki gabe)?
compose-confirm-down-volumes = { $project } proiektuko edukiontziak, sareak ETA BOLUMENAK gelditu eta kendu? Bolumenetako datuak betiko galtzen dira.
compose-volumes = Ezabatuko diren bolumenak ({ $n }):
compose-volumes-none = Ez da ezagutzen proiektuak erabiltzen duen izendun bolumenik; Compose fitxategian soilik deklaratutako bolumenak ere ezabatzen dira.
compose-command = Komandoa: { $command }
compose-running = martxan
compose-exited = irteera-kodea { $code }
compose-failed = ezin izan da exekutatu: { $message }
compose-close = edozein teklak ixten du
compose-done = Compose komandoa amaitu da
compose-exit = Compose komandoa { $code } irteera-kodearekin amaitu da
compose-note-no-tool = Compose ez dago erabilgarri: ez `docker compose` ez `docker-compose` ezin izan dira exekutatu.
compose-note-no-project = Hautapenak ez du Compose proiekturik (edo ekintza aplikatzeko zerbitzurik).
compose-note-no-directory = Proiektuaren karpeta ez dago makina honetan, beraz Compose ezin da exekutatu.
compose-note-needs-files = Compose fitxategia beste makinan dago, beraz ekintza hau ez dago erabilgarri urruneko daemon batekin.
compose-note-remote-plugin = Urruneko daemon batekin `docker compose` plugina bakarrik erabil daiteke (ez `docker-compose`).
compose-note-no-editor = Ez dago editorerik definituta: definitu $VISUAL edo $EDITOR.
compose-note-busy = Compose komando bat oraindik martxan dago.
edit-not-editable = Ezin da editatu { $path }: { $why }

web-none = Ez dago irekitzeko argitaratutako TCP portu rik
web-menu-title = Nabigatzailean ireki
error-open-browser = nabigatzailea irekitzen
error-config = Konfigurazio-fitxategi baliogabea { $path }
error-config-read = Ezin da konfigurazio-fitxategia irakurri { $path }
config-unknown =
    { $n ->
        [one] Konfigurazioko aukera ezezagun bat ez ikusi egin da: { $names }
       *[other] Konfigurazioko aukera ezezagunak ez ikusi egin dira: { $names }
    }

custom-confirm = { $name } komando pertsonalizatua exekutatu?
custom-attach-note = Terminalaren kontrola hartzen du amaitu arte.
custom-done = Komando pertsonalizatua amaitu da
custom-exit = Komando pertsonalizatua { $code } irteera-kodearekin amaitu da

cli-help =
    bitacle-node { $version } - Dockerrerako terminal-interfazea

    Erabilera: bitacle-node [aukerak]

    Aukerak:
      --config <file>   Konfigurazio-fitxategi hau irakurri lehenetsiaren ordez
      --print-config    Konfigurazio eraginkorra inprimatu eta irten
      --host <name|url> Docker daemona: ostalari-fitxategiko izen bat edo URL bat (DOCKER_HOST bezala)
      --hosts <file>    Izendun zerbitzarien fitxategia (lehenespena: hosts.toml konfigurazioaren ondoan)
      --list-hosts      Konfiguratutako zerbitzariak zerrendatu eta irten
      --color [<when>]  Koloreak: auto (lehenespena: NO_COLOR edo TERM=dumb gabeko terminala), always edo never; --no-color never da
      --logs-dir <dir>  Gordetako erregistroak joango diren karpeta (absolutua, .. gabe; [logs] dir gainidazten du)
      --lang <code>     Testuen hizkuntza (konfigurazioa eta lokala gainidazten ditu)
      --list-languages  Hizkuntzak zerrendatu (kodea, izen propioa, egoera) eta irten
      --status <icon|text>  Edukiontziaren EGOERA nola marrazten den ([ui] status gainidazten du)
      --theme <name>  Kolore-gaia: dark (lehenetsia), light, mono, nord, dracula, gruvbox-dark... denak Y menuan ([theme] name gainidazten du)
      --theme-<name> <value>  Gaiaren kolore bat, adib. --theme-accent cyan (izena, #RRGGBB edo reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Taulako estatistikak irakurtzen diren segundoak (1-3600, lehenespena 5)
      --stats-detail-interval <s>  Xehetasuneko estatistikak irakurtzen diren segundoak (1-3600, lehenespena 5)
      --stats-table / --no-stats-table  Taulako estatistika-zutabeak monitorizatu edo ez
      --hide-stopped / --no-hide-stopped  Gelditutako elementuak ezkutatuta hasi edo ez
      --show-self / --no-show-self  bitacle-node exekutatzen den edukiontzia erakutsi edo ez
      --mouse / --no-mouse  Sagua harrapatu edo ez
      --logs-timestamps / --no-logs-timestamps  Erregistroak denbora-zigiluekin hasi edo ez
      --logs-tail <n>   Hasieran eskatutako erregistro-lerroak ([logs] tail gainidazten du)
      --logs-since <t>  Hau baino berriagoak diren erregistroak bakarrik (30s, 10m, 2h, 1d; [logs] since gainidazten du)
      --logs-timezone <name>  Egunkarietako orduen ordu-zona (IANA izena; lehenetsia: TZ, bestela UTC)
      --logs-timestamp-format <fmt>  Egunkarietako orduen strftime formatua (lehenetsia %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Egunkarietako stderr lerroak erakusten edo ezkutatzen ditu
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  Egunkarietako bilaketak maiuskulak bereizten ditu edo ez
      --stats-history <n>  Grafikoetarako gordetako laginak (2-3600)
      --key <action=key>  Ekintza bat berriz esleitu, adib. --key quit=ctrl+x (errepikagarria)
      --set <key=value>  Konfigurazioko edozein aukera, adib. --set logs.tail=50 (errepikagarria)
      --save / --no-save  Programaren barruan egindako aldaketak gogoratu (edo ez) (lehenespena: gogoratu)
      --reset-state     Gogoratutako aldaketen fitxategia lehenbizi ezabatu
      -h, --help        Laguntza hau erakutsi eta irten
      -V, --version     Bertsioa erakutsi eta irten

    Estatistikak edukiontziz edukiontzi eskatzen dira, tartean banatuta.
    Historia aukera ([stats] history) lagin kopuru bat da: grafikoek history x interval hartzen dute.
cli-error-value = Balio baliogabea { $option } aukerarako: { $why }
print-state-file = # egoera-fitxategia (programaren barruan egindako aldaketak): { $path }
state-corrupt = Gordetako { $path } egoera ez ikusi egiten: { $message }
state-save-failed = Ezin izan da egoera gorde: { $message }
origin-default = lehenetsia
origin-file = fitxategia
origin-saved = gordea
origin-cli = komando-lerroa
cli-error-unknown = Aukera ezezaguna: { $option }
cli-error-missing = { $option } aukerak balio bat behar du
cli-error-lang = Onartzen ez den hizkuntza { $lang } (erabili hauetako bat: { $supported })
cli-error-interval = Segundo kopuru baliogabea: { $value } (erabili 1-3600; hamartarrak onartzen dira)

search-count =
    { $total ->
        [0] Emaitzarik ez
       *[other] { $current }/{ $total }
    }
search-prev = < aurrekoa
search-next = hurrengoa >

action-save-logs = Erregistroak gorde
save-logs-done = Erregistroak hemen gorde dira: { $path }
save-logs-failed = Ezin izan dira erregistroak gorde: { $message }
save-logs-none = Ireki erregistroak (d) gordetzeko
save-logs-no-dir = Ez dago datu-karpetarik: definitu HOME edo XDG_DATA_HOME
filter-field-all = guztia
filter-field-name = izena
filter-field-image = irudia
filter-field-status = egoera
filter-field-ports = portuak
key-filter-field = iragazkiaren eremua aldatu
jump-none = Ez dago { $name } elementuarekin erlazionatutako { $kind } rik

help-context-status = Egoera-ikurrak (EGOERA zutabea; ASCII ikur soilak)
status-help-running = martxan (berdea)
status-help-unhealthy = martxan baina osasun txarrean (gorria)
status-help-starting = martxan, osasun-egiaztapena hasten (horia)
status-help-paused = pausatuta (horia)
status-help-restarting = berrabiarazten (horia)
status-help-created = sortua, inoiz abiarazi gabe (grisa)
status-help-exited = amaitua: grisa kodea 0 bada, gorria kodearekin bestela (x 137 | 5 min)
status-help-dead = hila (gorria)
status-unit-second = s
status-unit-minute = min
status-unit-hour = h
status-unit-day = e
status-unit-week = a
status-unit-month = hil
status-unit-year = u
status-under-second = <1 s
cli-error-status = --status baliogabea: { $value } (erabili icon edo text)
cli-error-color = --color baliogabea: { $value } (erabili auto, always edo never)

error-host-tls = bitacle-node-en konpilazio honek ezin du TLS erabili (https:// edo DOCKER_TLS_VERIFY) { $host } rako: erabili ssh:// edo tcp:// soila konfiantzazko sare batean.
error-host-scheme = { $host } Docker ostalaria ez da onartzen: erabili unix://, tcp://, http:// edo ssh://.
error-unreachable = Ezin da Docker daemonarekin harremanetan jarri: egiaztatu ostalaria, sarea, martxan dagoela eta, ssh:// kasuan, `ssh`-k galdetu gabe saioa has dezakeela
error-socket-permission = Ez dago Docker socketa erabiltzeko baimenik: seguruenik zure erabiltzailea ez dago docker taldean
error-timeout = Docker daemonak ez du garaiz erantzun
help-remote-heading = Urruneko Docker daemona
help-remote-custom = Komando pertsonalizatuak MAKINA HONETAN exekutatzen dira, ez urrunekoan.
help-remote-compose = Compose: berrabiarazi eta down bakarrik dabiltza urrunetik (fitxategiak beste makinan daude, beraz ez dago «Compose fitxategia editatu» aukerarik ere).
custom-remote-note = Makina honetan exekutatzen da, ez urruneko daemonean.
compose-remote-target = { $host } urruneko daemonean

error-hosts = Zerbitzari-fitxategi baliogabea { $path }
error-hosts-read = Ezin da zerbitzari-fitxategia irakurri { $path }
error-host-unknown = Zerbitzari ezezaguna { $name }. Erabilgarri: { $available }
hosts-unknown = Zerbitzari-fitxategiko gako ezezaguna ez ikusi egin da: { $key }
hosts-permissions = Baimenak irekiegiak { $path } fitxategian (modua { $mode })
print-hosts-file = # zerbitzari-fitxategia: { $path }
print-host = # zerbitzaria: { $name } { $url }

key-settings = zerbitzariak / ezarpenak editatu
key-theme = kolore-gaia
key-hosts = beste zerbitzari batera konektatu
key-menu = menua
settings-menu-title = Editatu
settings-edit-hosts = Zerbitzariak editatu (hosts.toml)
settings-edit-config = Konfigurazioa editatu (config.toml)
settings-language = Hizkuntza
settings-theme = Gaia
language-menu-title = Hizkuntza
theme-menu-title = Kolore-gaia
hosts-menu-title = Zerbitzariak
main-menu-title = Menua
language-saved = Hizkuntza gorde da; bitacle-node berrabiarazi ondoren aldatuko da.
settings-invalid-title = Fitxategia ez da baliozkoa
settings-edit-again = Berriz editatu
settings-discard = Nire aldaketak baztertu
settings-hosts-applied = Zerbitzariak birkargatu dira: { $n ->
    [one] { $n } zerbitzari
   *[other] { $n } zerbitzari
}.
settings-hosts-restart = Erabiltzen ari zen zerbitzaria aldatu da: berrabiarazi bitacle-node harekin konektatzeko.
settings-config-applied = Konfigurazioa birkargatu da.
settings-config-restart = Birkarga eginda; hizkuntza bitacle-node berrabiarazi ondoren soilik aldatzen da.
settings-failed = Ezin izan da editorea ireki: { $message }
template-hosts =
    # Izendun Docker zerbitzariak: erabili --host IZENA rekin.
    # Fitxategi hau zurea da soilik (600 modua). Ez jarri inoiz pasahitzik URL batean.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Produkzioa"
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
    # bitacle-node-en konfigurazioa. Lerro guztiak aukerazkoak dira; hemengo balioa komando-lerroak gainidazten du.
    #
    # language = "en"
    # hide_stopped = false
    # show_self = false
    # mouse = true
    # color = "auto"   # auto, always edo never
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
settings-no-path = Ez dago fitxategi honentzako lekurik: definitu $HOME edo $XDG_CONFIG_HOME.

# Elementu baten menua (teklatua x, eskuineko klik)
action-compose = Compose...
action-bulk = Talde-ekintzak...
action-tools = Tresnak...
action-jump = Erlazionatutako { $kind } erakutsi
action-copy-id = ID-a kopiatu
action-copy-name = Izena kopiatu
action-copy-image = Irudia kopiatu (repo:tag)
action-filter-by = { $value } balioaren arabera iragazi
menu-empty = Ez dago ekintzarik elementu honetarako
copied = Arbelera kopiatu da (terminalak OSC 52 onartu behar du)

action-alias = Etiketa editatu
alias-editing = Etiketa: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = elementuaren etiketa aldatu
key-columns = zutabeak erakutsi, ezkutatu eta tamainaz aldatu
enter-no-containers = Ez dago elementu hau erabiltzen duen edukiontzirik
enter-no-volumes = Edukiontzi honek ez du bolumenik

help-state-on = aktibatuta
help-state-off = desaktibatuta
key-settings-where = Ezarpenak: goiko editatzeko teklak ({ $key }) konfigurazioa eta zerbitzariak irekitzen ditu; teklak hor berriz esleitu daitezke.
history-size = TAMAINA
history-command = KOMANDOA
sub-project-logs = Proiektuaren erregistroak
processes-container = ONTZIA
key-stderr = stderr lerroak erakutsi/ezkutatu
key-search-case = bilaketa: maiuskulak bereiztu bai/ez
key-scroll-horizontal = alboetara korritu
logs-format-invalid = Denbora-marka formatu baliogabea { $format }; lehenetsia erabiltzen da
