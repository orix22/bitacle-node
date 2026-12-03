# Texts of bitacle-node, Polish.

tab-images = Obrazy
tab-services = Usługi
tab-containers = Kontenery
tab-volumes = Woluminy
tab-networks = Sieci

col-tags = TAGI
col-size = ROZMIAR
col-used-by = UŻYWANY PRZEZ
col-project = PROJEKT
col-service = USŁUGA
col-running = DZIAŁA
col-name = NAZWA
col-image = OBRAZ
col-status = STATUS
col-ports = PORTY
col-driver = STEROWNIK
col-scope = ZASIĘG
col-containers = KONTENERY

title-running =
    { $n ->
        [one] { $n } działający kontener
        [few] { $n } działające kontenery
        [many] { $n } działających kontenerów
       *[other] { $n } działającego kontenera
    }
host-local = lokalny

help-title = Pomoc
help-close = Zamknij
button-accept = Zastosuj
button-cancel = Anuluj
help-context-global = Globalne
help-context-tables = Tabele
help-context-detail = Panel szczegółów i logi
help-context-menus = Menu i potwierdzenia
help-context-mouse = Mysz
key-help = pomoc
key-quit = wyjdź
key-quit-ctrl = wyjdź (także podczas pisania lub w oknie podręcznym)
key-tabs = karty
key-tab-step = poprzednia / następna karta
key-back = wstecz
key-actions = akcje
key-bulk = akcje grupowe
key-bulk-example = Akcje grupowe ({ $key }): zastosuj jedną akcję do całej grupy kontenerów, np. zatrzymaj wszystkie kontenery projektu X.
key-compose = compose
key-rebuild = przebuduj
key-prune = narzędzia czyszczenia
key-shell = powłoka (nowy proces)
key-web = web
key-attach = podłącz (proces główny)
key-timestamps = znaczniki czasu
key-mouse = mysz
key-redraw = przerysuj ekran
key-move = przesuń
key-move-fast = szybki ruch (10 wierszy)
key-first-last = pierwszy / ostatni wiersz
key-follow = śledź
key-jump-images = powiązane obrazy
key-jump-services = powiązane usługi
key-jump-containers = powiązane kontenery
key-jump-volumes = powiązane woluminy
key-jump-networks = powiązane sieci
key-sort = sortuj
key-unsort = anuluj sortowanie
key-filter = filtruj
key-hide-stopped = ukryj zatrzymane
key-clear-filter = usuń filtr
key-view = widok
key-subview = poprzedni / następny podwidok
key-subview-direct = podwidok według numeru
key-subview-to = podwidok: { $prev } > { $next }
key-focus = fokus
key-leave-focus = opuść fokus
key-size = rozmiar panelu
key-hide-panel = ukryj panel
key-scroll = przewiń
key-top-bottom = początek / koniec (z fokusem)
key-search = szukaj w logach (z fokusem)
key-next-match = następne/poprzednie trafienie
key-save-logs = zapisz logi
key-save-logs-note = Zapis zapisuje wiersze zawarte w panelu (nie całą historię) do nowego pliku w ~/.local/share/bitacle-node/logs (lub [logs] dir); nic nie jest nigdy nadpisywane
key-stats-note = Statystyki są odczytywane co interval sekund (stats interval i detail_interval, domyślnie 5); wykresy przechowują history próbek, więc obejmują history x interval sekund
key-menu-move = poruszaj się po menu
key-menu-choose = wybierz
key-menu-confirm = potwierdź zaznaczony przycisk (destrukcyjny zaczyna od Nie)
key-menu-cancel = anuluj (także n); Tab lub strzałki: zmień przycisk
mouse-tab = Kliknij kartę: otwórz ją
mouse-row = Kliknij wiersz: zaznacz go
mouse-double = Dwukrotne kliknięcie wiersza: przejdź do niego (Enter)
mouse-wheel = Kółko: poruszaj się po tabeli, przewijaj panel lub tę pomoc
mouse-header = Kliknij tytuł kolumny: sortuj według niej
mouse-path = Kliknij fragment ścieżki w tytule: wróć do niego
mouse-subview = Kliknij widok panelu: pokaż go
mouse-border = Przeciągnij krawędź panelu: zmień jego rozmiar
mouse-filter = Kliknij filtr: pisz w nim
mouse-search = Kliknij pasek wyszukiwania lub jego strzałki: pisz lub przechodź po trafieniach
mouse-right = Kliknij wiersz prawym przyciskiem: menu akcji dla niego
mouse-menu = Kliknij opcję menu lub Tak / Nie: wybierz ją
mouse-help = Kliknij poza tym oknem lub Zamknij: zamknij je
mouse-toggle = { $key } wyłącza mysz, aby zaznaczać tekst (lub Shift + przeciągnięcie)
mouse-off = mysz wyłączona ({ $key } ją włącza)
error-line = błąd: { $message }

error-docker-timeout = Docker nie odpowiedział w ciągu { $secs } s
error-connect = łączenie z demonem Docker
error-list-containers = pobieranie listy kontenerów
error-list-images = pobieranie listy obrazów
error-list-volumes = pobieranie listy woluminów
error-list-networks = pobieranie listy sieci
error-read-events = odczyt zdarzeń terminala
error-event-sources = źródła zdarzeń zatrzymały się

sub-inspect = Inspekcja
sub-logs = Logi
sub-history = Historia
sub-usage = Użycie
sub-containers = Kontenery
sub-config = Konfiguracja

detail-empty = Nic nie zaznaczono
detail-loading = Ładowanie...
detail-none = Nic do pokazania
detail-no-logs = Brak jeszcze wierszy logów
detail-following = śledzenie
config-none = Brak etykiet Compose
usage-size = Rozmiar: { $size }
usage-refs =
    { $n ->
        [one] Używany przez { $n } kontener
        [few] Używany przez { $n } kontenery
        [many] Używany przez { $n } kontenerów
       *[other] Używany przez { $n } kontenera
    }
usage-unavailable = niedostępne
usage-unknown = Demon nie podał użycia
usage-not-in-use = Nieużywany: rozmiar woluminu można odczytać tylko wtedy, gdy używa go kontener

error-inspect = inspekcja elementu
error-history = odczyt historii obrazu
error-usage = odczyt użycia dysku
error-logs = odczyt logów

sub-stats = Statystyki
sub-processes = Procesy
stats-waiting = Oczekiwanie na pierwszą próbkę...
stats-cpu = CPU { $pct } %
stats-memory = Pamięć { $used }
stats-memory-limit = Pamięć { $used } / { $limit }
stats-network = Sieć  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Dysk  odczyt { $read }  zapis { $write }
link-connecting = o łączenie
link-reconnecting = o ponowne łączenie za { $secs } s
error-stats = odczyt statystyk
error-stopped = Kontener nie ma procesów, ponieważ jest zatrzymany
error-stopped-stats = Kontener nie ma statystyk, ponieważ jest zatrzymany
error-paused = Kontener jest wstrzymany: nie ma procesów ani statystyk, dopóki nie zostanie wznowiony
error-gone = Element już nie istnieje
error-forbidden = Docker odrzucił żądanie (brak uprawnień)
error-conflict = Element jest w stanie, który na to nie pozwala
error-top = pobieranie listy procesów

col-memory = PAMIĘĆ

action-shell = Powłoka (nowy proces)
action-attach = Podłącz (proces główny)
action-start = Uruchom
action-stop = Zatrzymaj
action-restart = Uruchom ponownie
action-pause = Wstrzymaj
action-unpause = Wznów
action-web = Otwórz w przeglądarce
action-remove = Usuń
menu-title = Akcje: { $name }
columns-menu-title = Kolumny
columns-menu-hint = Enter pokaż/ukryj, Lewo/Prawo szerokość, r resetuj
confirm-title = Potwierdź
alert-title = Powiadomienie
confirm-yes = Enter: potwierdź
confirm-no = Esc: anuluj
confirm-container-shell = Otworzyć powłokę (NOWY proces) w kontenerze { $name }? Wpisz exit, aby wrócić.
confirm-container-attach = Podłączyć się do wejścia i wyjścia procesu głównego (PID 1) kontenera { $name }? Zwykła usługa niczego tam nie zapisuje: pusty ekran nie jest błędem.
attach-warning = Ctrl-P Ctrl-Q puszcza go i pozostawia uruchomionym. Ctrl-D lub exit może zatrzymać proces główny (i kontener).
attach-header = { $name } - proces główny. Ctrl-P Ctrl-Q, aby wyjść.
attach-silence = Brak danych wyjściowych z procesu głównego (to normalne). Ctrl-P Ctrl-Q, aby wyjść.
attach-no-tty = Ten kontener nie ma TTY: dane wyjściowe mogą wyglądać na niesformatowane.
confirm-container-start = Uruchomić kontener { $name }?
confirm-container-stop = Zatrzymać kontener { $name }?
confirm-container-restart = Uruchomić ponownie kontener { $name }?
confirm-container-pause = Wstrzymać kontener { $name }?
confirm-container-unpause = Wznowić kontener { $name }?
confirm-container-remove = Usunąć kontener { $name }? Jego dane w kontenerze zostaną utracone.
confirm-image-remove = Usunąć obraz { $name }?
confirm-volume-remove = Usunąć wolumin { $name }? Jego dane zostaną utracone.
confirm-network-remove = Usunąć sieć { $name }?
impact-container-privileged = Ten kontener jest PRIVILEGED: powłoka w nim ma niemal pełny dostęp do hosta.
impact-none = Nic więcej nie jest dotknięte.
impact-image-used =
    { $n ->
        [one] Używany przez { $n } kontener: { $names }
        [few] Używany przez { $n } kontenery: { $names }
        [many] Używany przez { $n } kontenerów: { $names }
       *[other] Używany przez { $n } kontenera: { $names }
    }
impact-volume-used =
    { $n ->
        [one] Zamontowany przez { $n } kontener: { $names }
        [few] Zamontowany przez { $n } kontenery: { $names }
        [many] Zamontowany przez { $n } kontenerów: { $names }
       *[other] Zamontowany przez { $n } kontenera: { $names }
    }
impact-network-used =
    { $n ->
        [one] Połączona z { $n } kontenerem: { $names }
        [few] Połączona z { $n } kontenerami: { $names }
        [many] Połączona z { $n } kontenerami: { $names }
       *[other] Połączona z { $n } kontenerem: { $names }
    }
impact-container-service = Należy do usługi { $service }, która może go uruchomić ponownie.

filter-active = filtr: { $text }
filter-editing = filtr: { $text }_
filter-hide-stopped = zatrzymane ukryte
error-shell = Nie udało się otworzyć powłoki w kontenerze
error-attach = Nie udało się podłączyć do kontenera

tools-builder-prune = Pamięć podręczna budowania: nieużywana
tools-builder-prune-all = Pamięć podręczna budowania: cała
tools-builder-prune-old = Pamięć podręczna budowania: starsza niż 24 godziny
tools-image-prune-all = Obrazy bez kontenera
tools-system-prune-all = Wszystko, co nieużywane (system prune -a)
tools-confirm-builder-prune = Usunąć pamięć podręczną budowania, której nikt nie używa? (docker builder prune)
tools-confirm-builder-prune-all = Usunąć CAŁĄ pamięć podręczną budowania? Kolejne budowania zaczną od zera. (docker builder prune -a)
tools-confirm-builder-prune-old = Usunąć pamięć podręczną budowania starszą niż 24 godziny? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Usunąć każdy obraz, którego nie używa żaden kontener, z tagiem lub bez? (docker image prune -a)
tools-confirm-system-prune-all = Usunąć WSZYSTKIE zatrzymane kontenery, nieużywane sieci, nieużywane obrazy i całą pamięć podręczną budowania? Woluminy zostają. (docker system prune -a)
tools-host-local = Na: ta maszyna
tools-host-remote = Na: { $host }
tools-size = Miejsce do zwolnienia: co najmniej { $size }
tools-size-unknown = Miejsce do zwolnienia nie jest znane z góry.
tools-armed = TEGO NIE MOŻNA COFNĄĆ. Naciśnij tak jeszcze raz, aby wykonać.
tools-done = Czyszczenie zakończone: zwolniono { $size }
tools-failed = Część czyszczenia się nie powiodła: { $errors }

prune-menu-title = Wyczyść
prune-containers = Zatrzymane kontenery
prune-images = Nieużywane obrazy
prune-volumes = Nieużywane woluminy
prune-networks = Nieużywane sieci
prune-confirm-containers =
    { $n ->
        [one] Usunąć { $n } zatrzymany kontener?
        [few] Usunąć { $n } zatrzymane kontenery?
        [many] Usunąć { $n } zatrzymanych kontenerów?
       *[other] Usunąć { $n } zatrzymanego kontenera?
    }
prune-confirm-images =
    { $n ->
        [one] Usunąć { $n } nieużywany obraz?
        [few] Usunąć { $n } nieużywane obrazy?
        [many] Usunąć { $n } nieużywanych obrazów?
       *[other] Usunąć { $n } nieużywanego obrazu?
    }
prune-confirm-volumes =
    { $n ->
        [one] Usunąć { $n } nieużywany wolumin? Jego dane zostaną utracone.
        [few] Usunąć { $n } nieużywane woluminy? Ich dane zostaną utracone.
        [many] Usunąć { $n } nieużywanych woluminów? Ich dane zostaną utracone.
       *[other] Usunąć { $n } nieużywanego woluminu? Jego dane zostaną utracone.
    }
prune-confirm-networks =
    { $n ->
        [one] Usunąć { $n } nieużywaną sieć?
        [few] Usunąć { $n } nieużywane sieci?
        [many] Usunąć { $n } nieużywanych sieci?
       *[other] Usunąć { $n } nieużywanej sieci?
    }
prune-more = ... i { $n } więcej
prune-size = Miejsce do zwolnienia: { $size }
prune-empty-containers = Nie ma zatrzymanych kontenerów do wyczyszczenia.
prune-empty-images = Nie ma nieużywanych obrazów do wyczyszczenia.
prune-empty-volumes = Nie ma nieużywanych woluminów do wyczyszczenia.
prune-empty-networks = Nie ma nieużywanych sieci do wyczyszczenia.
prune-done =
    { $n ->
        [one] Usunięto { $n } element
        [few] Usunięto { $n } elementy
        [many] Usunięto { $n } elementów
       *[other] Usunięto { $n } elementu
    }
prune-failed =
    { $n ->
        [one] Nie udało się usunąć { $n } elementu: { $errors }
        [few] Nie udało się usunąć { $n } elementów: { $errors }
        [many] Nie udało się usunąć { $n } elementów: { $errors }
       *[other] Nie udało się usunąć { $n } elementu: { $errors }
    }

bulk-menu-title = Akcje grupowe
bulk-menu-intro = Wybierzesz grupę; akcja dotyczy wszystkich jej kontenerów.
bulk-more = ... i { $n } więcej
bulk-group-project = Projekt Compose { $name } (kontenery: { $n })
bulk-group-service = Usługa Compose { $name } (kontenery: { $n })
bulk-group-visible = Widoczne kontenery ({ $n })
bulk-stop = Zatrzymaj
bulk-restart = Uruchom ponownie
bulk-pause = Wstrzymaj
bulk-unpause = Wznów
bulk-remove = Usuń zatrzymane
bulk-confirm-stop =
    { $n ->
        [one] Zatrzymać { $n } kontener z { $group }?
        [few] Zatrzymać { $n } kontenery z { $group }?
        [many] Zatrzymać { $n } kontenerów z { $group }?
       *[other] Zatrzymać { $n } kontenera z { $group }?
    }
bulk-confirm-restart =
    { $n ->
        [one] Uruchomić ponownie { $n } kontener z { $group }?
        [few] Uruchomić ponownie { $n } kontenery z { $group }?
        [many] Uruchomić ponownie { $n } kontenerów z { $group }?
       *[other] Uruchomić ponownie { $n } kontenera z { $group }?
    }
bulk-confirm-pause =
    { $n ->
        [one] Wstrzymać { $n } kontener z { $group }?
        [few] Wstrzymać { $n } kontenery z { $group }?
        [many] Wstrzymać { $n } kontenerów z { $group }?
       *[other] Wstrzymać { $n } kontenera z { $group }?
    }
bulk-confirm-unpause =
    { $n ->
        [one] Wznowić { $n } kontener z { $group }?
        [few] Wznowić { $n } kontenery z { $group }?
        [many] Wznowić { $n } kontenerów z { $group }?
       *[other] Wznowić { $n } kontenera z { $group }?
    }
bulk-confirm-remove =
    { $n ->
        [one] Usunąć { $n } zatrzymany kontener z { $group }?
        [few] Usunąć { $n } zatrzymane kontenery z { $group }?
        [many] Usunąć { $n } zatrzymanych kontenerów z { $group }?
       *[other] Usunąć { $n } zatrzymanego kontenera z { $group }?
    }
bulk-note-none = Nie ma tu nic, do czego można zastosować akcje grupowe.
bulk-note-nothing = Żaden kontener grupy nie jest w stanie, do którego ta akcja ma zastosowanie.
bulk-done =
    { $n ->
        [one] Wykonano na { $n } kontenerze
        [few] Wykonano na { $n } kontenerach
        [many] Wykonano na { $n } kontenerach
       *[other] Wykonano na { $n } kontenerze
    }
bulk-failed =
    { $n ->
        [one] { $n } kontener zakończył się błędem: { $errors }
        [few] { $n } kontenery zakończyły się błędem: { $errors }
        [many] { $n } kontenerów zakończyło się błędem: { $errors }
       *[other] { $n } kontenera zakończyło się błędem: { $errors }
    }

compose-title = Compose
compose-menu-title = Projekt Compose { $project }
compose-up-project = Up: cały projekt
compose-up-service = Up: usługa { $name }
compose-rebuild = Przebuduj i up: usługa { $name }
compose-restart = Uruchom ponownie: usługa { $name }
compose-down = Down: cały projekt
compose-edit = Edytuj plik Compose
compose-edit-pick-title = Który plik Compose?
compose-confirm-up-project = Uruchomić każdą usługę projektu { $project }?
compose-confirm-up-service = Uruchomić usługę projektu { $project }?
compose-confirm-rebuild = Przebudować obraz i utworzyć ponownie usługę projektu { $project }?
compose-confirm-restart = Uruchomić ponownie usługę projektu { $project }?
compose-confirm-down = Zatrzymać i usunąć kontenery i sieci projektu { $project }? Woluminy i obrazy zostają.
compose-recreate = Utwórz ponownie: usługa { $name }
compose-down-volumes = Down i usunięcie wolumenów: cały projekt
compose-confirm-recreate = Utworzyć ponownie kontener usługi projektu { $project } (ten sam obraz, bez przebudowy)?
compose-confirm-down-volumes = Zatrzymać i usunąć kontenery, sieci ORAZ WOLUMENY projektu { $project }? Dane w wolumenach zostaną utracone na zawsze.
compose-volumes = Wolumeny, które zostaną usunięte ({ $n }):
compose-volumes-none = Nie jest znany żaden nazwany wolumen używany przez projekt; wolumeny zadeklarowane tylko w pliku Compose również zostaną usunięte.
compose-command = Polecenie: { $command }
compose-running = działa
compose-exited = kod wyjścia { $code }
compose-failed = nie udało się uruchomić: { $message }
compose-close = dowolny klawisz zamyka
compose-done = Polecenie Compose zakończone
compose-exit = Polecenie Compose zakończyło się kodem wyjścia { $code }
compose-note-no-tool = Compose jest niedostępny: nie udało się uruchomić ani `docker compose`, ani `docker-compose`.
compose-note-no-project = Zaznaczenie nie ma projektu Compose (ani usługi, na której można działać).
compose-note-no-directory = Katalog projektu nie znajduje się na tej maszynie, więc Compose nie może być dla niego uruchomiony.
compose-note-needs-files = Plik Compose znajduje się na drugiej maszynie, więc ta akcja jest niedostępna ze zdalnym demonem.
compose-note-remote-plugin = Ze zdalnym demonem można używać tylko wtyczki `docker compose` (nie `docker-compose`).
compose-note-no-editor = Nie zdefiniowano edytora: ustaw $VISUAL lub $EDITOR.
compose-note-busy = Polecenie Compose nadal działa.
edit-not-editable = Nie można edytować { $path }: { $why }

web-none = Brak opublikowanego portu TCP do otwarcia
web-menu-title = Otwórz w przeglądarce
error-open-browser = otwieranie przeglądarki
error-config = Nieprawidłowy plik konfiguracji { $path }
error-config-read = Nie można odczytać pliku konfiguracji { $path }
config-unknown =
    { $n ->
        [one] Nieznana opcja zignorowana w konfiguracji: { $names }
        [few] Nieznane opcje zignorowane w konfiguracji: { $names }
        [many] Nieznane opcje zignorowane w konfiguracji: { $names }
       *[other] Nieznane opcje zignorowane w konfiguracji: { $names }
    }

custom-confirm = Uruchomić polecenie niestandardowe { $name }?
custom-attach-note = Przejmuje terminal do czasu zakończenia.
custom-done = Polecenie niestandardowe zakończone
custom-exit = Polecenie niestandardowe zakończyło się kodem wyjścia { $code }

cli-help =
    bitacle-node { $version } - interfejs terminalowy dla Dockera

    Użycie: bitacle-node [opcje]

    Opcje:
      --config <file>   Odczytaj ten plik konfiguracji zamiast domyślnego
      --print-config    Wypisz obowiązującą konfigurację i zakończ
      --host <name|url> Demon Docker: nazwa z pliku hostów lub URL (jak DOCKER_HOST)
      --hosts <file>    Plik hostów z nazwanymi serwerami (domyślnie: hosts.toml obok konfiguracji)
      --list-hosts      Wypisz skonfigurowane serwery i zakończ
      --color [<when>]  Kolory: auto (domyślnie: terminal bez NO_COLOR ani TERM=dumb), always lub never; --no-color to never
      --logs-dir <dir>  Katalog, do którego trafiają zapisane logi (bezwzględny, bez ..; zastępuje [logs] dir)
      --lang <code>     Język tekstów (zastępuje konfigurację i ustawienia regionalne)
      --list-languages  Wypisz języki (kod, własna nazwa, status) i zakończ
      --status <icon|text>  Jak rysowany jest STATUS kontenera (zastępuje [ui] status)
      --theme <name>  Motyw kolorów: dark (domyślny), light, mono, nord, dracula, gruvbox-dark... wszystkie w menu Y (zastępuje [theme] name)
      --theme-<name> <value>  Jeden kolor motywu, np. --theme-accent cyan (nazwa, #RRGGBB lub reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Sekundy między odczytami statystyk tabeli (1-3600, domyślnie 5)
      --stats-detail-interval <s>  Sekundy między odczytami statystyk szczegółów (1-3600, domyślnie 5)
      --stats-table / --no-stats-table  Monitoruj kolumny statystyk tabeli lub nie
      --hide-stopped / --no-hide-stopped  Zacznij z ukrytymi zatrzymanymi elementami lub nie
      --show-self / --no-show-self  Pokaż lub ukryj kontener, w którym działa bitacle-node
      --mouse / --no-mouse  Przechwytuj mysz lub nie
      --logs-timestamps / --no-logs-timestamps  Logi zaczynają się od znaczników czasu lub nie
      --logs-tail <n>   Wiersze logów żądane na początku (zastępuje [logs] tail)
      --logs-since <t>  Tylko logi nowsze niż to (30s, 10m, 2h, 1d; zastępuje [logs] since)
      --logs-timezone <name>  Strefa czasowa godzin w logach (nazwa IANA; domyślnie: TZ, inaczej UTC)
      --logs-timestamp-format <fmt>  Format strftime godzin w logach (domyślnie %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Pokazuje lub ukrywa linie stderr w logach
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  Szukanie w logach rozróżnia wielkość liter lub nie
      --stats-history <n>  Próbki przechowywane dla wykresów (2-3600)
      --key <action=key>  Przypisz ponownie jedną akcję, np. --key quit=ctrl+x (powtarzalne)
      --set <key=value>  Dowolna opcja konfiguracji, np. --set logs.tail=50 (powtarzalne)
      --save / --no-save  Zapamiętuj (lub nie) zmiany wprowadzone w programie (domyślnie: zapamiętuj)
      --reset-state     Najpierw usuń plik zapamiętanych zmian
      -h, --help        Pokaż tę pomoc i zakończ
      -V, --version     Pokaż wersję i zakończ

    Statystyki są pobierane po jednym kontenerze, rozłożone na cały interwał.
    Opcja history ([stats] history) to liczba próbek: wykresy obejmują history x interval.
cli-error-value = Nieprawidłowa wartość dla { $option }: { $why }
print-state-file = # plik stanu (zmiany wprowadzone w programie): { $path }
state-corrupt = Ignorowanie zapisanego stanu { $path }: { $message }
state-save-failed = Nie udało się zapisać stanu: { $message }
origin-default = domyślne
origin-file = plik
origin-saved = zapisane
origin-cli = wiersz poleceń
cli-error-unknown = Nieznana opcja: { $option }
cli-error-missing = Opcja { $option } wymaga wartości
cli-error-lang = Nieobsługiwany język { $lang } (użyj jednego z: { $supported })
cli-error-interval = Nieprawidłowa liczba sekund: { $value } (użyj 1-3600; dozwolone ułamki dziesiętne)

search-count =
    { $total ->
        [0] Brak trafień
       *[other] { $current }/{ $total }
    }
search-prev = < poprzednie
search-next = następne >

action-save-logs = Zapisz logi
save-logs-done = Logi zapisano w { $path }
save-logs-failed = Nie udało się zapisać logów: { $message }
save-logs-none = Otwórz logi (d), aby je zapisać
save-logs-no-dir = Brak katalogu danych: ustaw HOME lub XDG_DATA_HOME
filter-field-all = wszystko
filter-field-name = nazwa
filter-field-image = obraz
filter-field-status = status
filter-field-ports = porty
key-filter-field = zmień pole filtru
jump-none = Brak powiązanych: { $kind } dla { $name }

help-context-status = Symbole statusu (kolumna STATUS; zwykłe symbole ASCII)
status-help-running = działa (zielony)
status-help-unhealthy = działa, ale niezdrowy (czerwony)
status-help-starting = działa, trwa uruchamianie kontroli zdrowia (żółty)
status-help-paused = wstrzymany (żółty)
status-help-restarting = uruchamia się ponownie (żółty)
status-help-created = utworzony, nigdy nie uruchomiony (szary)
status-help-exited = zakończony: szary, jeśli kod to 0, w przeciwnym razie czerwony z kodem (x 137 | 5 min)
status-help-dead = martwy (czerwony)
status-unit-second = s
status-unit-minute = min
status-unit-hour = godz
status-unit-day = d
status-unit-week = tyg
status-unit-month = mies
status-unit-year = r
status-under-second = <1 s
cli-error-status = Nieprawidłowy --status: { $value } (użyj icon lub text)
cli-error-color = Nieprawidłowy --color: { $value } (użyj auto, always lub never)

error-host-tls = Ta wersja bitacle-node nie może używać TLS (https:// lub DOCKER_TLS_VERIFY) dla { $host }: użyj ssh:// lub zwykłego tcp:// w zaufanej sieci.
error-host-scheme = Host Docker { $host } nie jest obsługiwany: użyj unix://, tcp://, http:// lub ssh://.
error-unreachable = Nie można połączyć się z demonem Docker: sprawdź host, sieć, czy działa oraz, dla ssh://, czy `ssh` może się zalogować bez pytania o cokolwiek
error-socket-permission = Brak uprawnień do używania gniazda Docker: twój użytkownik prawdopodobnie nie należy do grupy docker
error-timeout = Demon Docker nie odpowiedział na czas
help-remote-heading = Zdalny demon Docker
help-remote-custom = Polecenia niestandardowe są uruchamiane na TEJ maszynie, a nie na zdalnej.
help-remote-compose = Compose: zdalnie działają tylko uruchom ponownie i down (pliki są na drugiej maszynie, więc nie ma też «Edytuj plik Compose»).
custom-remote-note = Działa na tej maszynie, a nie na zdalnym demonie.
compose-remote-target = Na zdalnym demonie { $host }

error-hosts = Nieprawidłowy plik hostów { $path }
error-hosts-read = Nie można odczytać pliku hostów { $path }
error-host-unknown = Nieznany serwer { $name }. Dostępne: { $available }
hosts-unknown = Nieznany klucz zignorowany w pliku hostów: { $key }
hosts-permissions = Zbyt szerokie uprawnienia do { $path } (tryb { $mode })
print-hosts-file = # plik hostów: { $path }
print-host = # host: { $name } { $url }

key-settings = edytuj serwery / ustawienia
key-theme = motyw kolorów
key-hosts = połącz z innym serwerem
key-menu = menu
settings-menu-title = Edytuj
settings-edit-hosts = Edytuj serwery (hosts.toml)
settings-edit-config = Edytuj konfigurację (config.toml)
settings-language = Język
settings-theme = Motyw
language-menu-title = Język
theme-menu-title = Motyw kolorów
hosts-menu-title = Serwery
main-menu-title = Menu
language-saved = Język zapisany; zmieni się po ponownym uruchomieniu bitacle-node.
settings-invalid-title = Plik jest nieprawidłowy
settings-edit-again = Edytuj ponownie
settings-discard = Odrzuć moje zmiany
settings-hosts-applied = Serwery załadowane ponownie: { $n ->
    [one] { $n } serwer
    [few] { $n } serwery
    [many] { $n } serwerów
   *[other] { $n } serwera
}.
settings-hosts-restart = Używany serwer się zmienił: uruchom ponownie bitacle-node, aby się z nim połączyć.
settings-config-applied = Konfiguracja załadowana ponownie.
settings-config-restart = Ponowne ładowanie zakończone; język zmieni się dopiero po ponownym uruchomieniu bitacle-node.
settings-failed = Nie udało się otworzyć edytora: { $message }
template-hosts =
    # Nazwane serwery Docker: używaj ich z --host NAZWA.
    # Ten plik jest prywatny dla ciebie (tryb 600). Nigdy nie umieszczaj hasła w URL.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Produkcja"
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
    # Konfiguracja bitacle-node. Każdy wiersz jest opcjonalny; wartość tutaj jest zastępowana przez wiersz poleceń.
    #
    # language = "en"
    # hide_stopped = false
    # show_self = false
    # mouse = true
    # color = "auto"   # auto, always lub never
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
settings-no-path = Nie ma miejsca na ten plik: ustaw $HOME lub $XDG_CONFIG_HOME.

# Menu elementu (klawiatura x, prawy przycisk)
action-compose = Compose...
action-bulk = Akcje grupowe...
action-tools = Narzędzia...
action-jump = Pokaż powiązane: { $kind }
action-copy-id = Kopiuj ID
action-copy-name = Kopiuj nazwę
action-copy-image = Kopiuj obraz (repo:tag)
action-filter-by = Filtruj według { $value }
menu-empty = Brak akcji dla tego elementu
copied = Skopiowano do schowka (wymaga obsługi OSC 52 w terminalu)

action-alias = Edytuj etykietę
alias-editing = Etykieta: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = zmień etykietę elementu
key-columns = pokaż, ukryj i zmień rozmiar kolumn
enter-no-containers = Żaden kontener nie używa tego elementu
enter-no-volumes = Ten kontener nie ma woluminów

help-state-on = wł.
help-state-off = wył.
key-settings-where = Ustawienia: powyższy klawisz edycji ({ $key }) otwiera konfigurację i serwery; klawisze można tam przypisać ponownie.
history-size = ROZMIAR
history-command = POLECENIE
sub-project-logs = Logi projektu
processes-container = KONTENER
key-stderr = pokaż/ukryj linie stderr
key-search-case = szukanie: rozróżnianie wielkości liter tak/nie
key-scroll-horizontal = przewijanie w poziomie
logs-format-invalid = Nieprawidłowy format znacznika czasu { $format }; używany jest domyślny
