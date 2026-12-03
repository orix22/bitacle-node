# Текстове на bitacle-node, български.

tab-images = Образи
tab-services = Услуги
tab-containers = Контейнери
tab-volumes = Томове
tab-networks = Мрежи

col-tags = ЕТИКЕТИ
col-size = РАЗМЕР
col-used-by = ИЗПОЛЗВАН ОТ
col-project = ПРОЕКТ
col-service = УСЛУГА
col-running = СТАРТИРАНИ
col-name = ИМЕ
col-image = ОБРАЗ
col-status = СЪСТОЯНИЕ
col-ports = ПОРТОВЕ
col-driver = ДРАЙВЕР
col-scope = ОБХВАТ
col-containers = КОНТЕЙНЕРИ

title-running =
    { $n ->
        [one] { $n } работещ контейнер
       *[other] { $n } работещи контейнера
    }
host-local = локален

help-title = Помощ
help-close = Затвори
button-accept = Приложи
button-cancel = Отказ
help-context-global = Общи
help-context-tables = Таблици
help-context-detail = Панел с подробности и логове
help-context-menus = Менюта и потвърждения
help-context-mouse = Мишка
key-help = помощ
key-quit = изход
key-quit-ctrl = изход (и при въвеждане или в изскачащ прозорец)
key-tabs = раздели
key-tab-step = предишен / следващ раздел
key-back = назад
key-actions = действия
key-bulk = групови действия
key-bulk-example = Групови действия ({ $key }): едно действие върху цяла група контейнери, напр. спиране на всички контейнери на проекта X.
key-compose = compose
key-rebuild = преизграждане
key-prune = инструменти за почистване
key-shell = шел (нов процес)
key-web = уеб
key-attach = свързване (главен процес)
key-timestamps = часови марки
key-mouse = мишка
key-redraw = прерисуване на екрана
key-move = движение
key-move-fast = бързо движение (10 реда)
key-first-last = първи / последен ред
key-follow = следване
key-jump-images = свързани образи
key-jump-services = свързани услуги
key-jump-containers = свързани контейнери
key-jump-volumes = свързани томове
key-jump-networks = свързани мрежи
key-sort = сортиране
key-unsort = без сортиране
key-filter = филтър
key-hide-stopped = скрий спрените
key-clear-filter = премахване на филтъра
key-view = изглед
key-subview = предишен / следващ подизглед
key-subview-direct = подизглед по номер
key-subview-to = подизглед: { $prev } > { $next }
key-focus = фокус
key-leave-focus = напускане на фокуса
key-size = размер на панела
key-hide-panel = скриване на панела
key-scroll = превъртане
key-top-bottom = начало / край (с фокус)
key-search = търсене в логовете (с фокус)
key-next-match = следващо/предишно съвпадение
key-save-logs = запис на логовете
key-save-logs-note = Записът пише редовете, които панелът държи (не цялата история), в нов файл в ~/.local/share/bitacle-node/logs (или [logs] dir); нищо никога не се презаписва
key-stats-note = Статистиката се чете на всеки interval секунди (stats interval и detail_interval, по подразбиране 5); графиките пазят history отчета, затова покриват history x interval секунди
key-menu-move = движение в менюто
key-menu-choose = избор
key-menu-confirm = потвърждава избрания бутон (опасните започват на Не)
key-menu-cancel = отказ (и n); Tab или стрелки: смяна на бутона
mouse-tab = Щракване върху раздел: отваря го
mouse-row = Щракване върху ред: избира го
mouse-double = Двойно щракване върху ред: следва го (Enter)
mouse-wheel = Колелце: движение в таблицата, превъртане на панела или на тази помощ
mouse-header = Щракване върху заглавие на колона: сортира по нея
mouse-path = Щракване върху част от пътя в заглавието: връща се към нея
mouse-subview = Щракване върху изглед на панела: показва го
mouse-border = Влачене на края на панела: променя размера му
mouse-filter = Щракване върху филтъра: пишете в него
mouse-search = Щракване върху лентата за търсене или стрелките: писане или преминаване между съвпаденията
mouse-right = Десен бутон върху ред: меню с действия за него
mouse-menu = Щракване върху опция от меню или Да / Не: избира я
mouse-help = Щракване извън този прозорец или върху Затвори: затваря го
mouse-toggle = { $key } изключва мишката, за да се избира текст (или Shift + влачене)
mouse-off = мишката е изключена ({ $key } я включва)
error-line = грешка: { $message }

error-docker-timeout = Docker не отговори в рамките на { $secs } s
error-connect = свързване с демона на Docker
error-list-containers = изброяване на контейнерите
error-list-images = изброяване на образите
error-list-volumes = изброяване на томовете
error-list-networks = изброяване на мрежите
error-read-events = четене на събитията на терминала
error-event-sources = източниците на събития спряха

sub-inspect = Инспекция
sub-logs = Логове
sub-history = История
sub-usage = Използване
sub-containers = Контейнери
sub-config = Конфигурация

detail-empty = Нищо не е избрано
detail-loading = Зареждане...
detail-none = Няма какво да се покаже
detail-no-logs = Още няма редове в лога
detail-following = следване
config-none = Няма етикети на Compose
usage-size = Размер: { $size }
usage-refs =
    { $n ->
        [one] Използван от { $n } контейнер
       *[other] Използван от { $n } контейнера
    }
usage-unavailable = не е налично
usage-unknown = Демонът не докладва използването
usage-not-in-use = Не се използва: размерът на том може да се прочете само докато го използва контейнер

error-inspect = инспектиране на елемента
error-history = четене на историята на образа
error-usage = четене на използваното дисково пространство
error-logs = четене на логовете

sub-stats = Статистика
sub-processes = Процеси
stats-waiting = Изчакване на първата проба...
stats-cpu = CPU { $pct } %
stats-memory = Памет { $used }
stats-memory-limit = Памет { $used } / { $limit }
stats-network = Мрежа  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Диск  четене { $read }  запис { $write }
link-connecting = o свързване
link-reconnecting = o повторно свързване след { $secs } s
error-stats = четене на статистиката
error-stopped = Контейнерът няма процеси, защото е спрян
error-stopped-stats = Контейнерът няма статистика, защото е спрян
error-paused = Контейнерът е в пауза: няма процеси и статистика, докато не бъде възобновен
error-gone = Елементът вече не съществува
error-forbidden = Docker отхвърли заявката (отказан достъп)
error-conflict = Елементът е в състояние, което не позволява това
error-top = изброяване на процесите

col-memory = ПАМЕТ

action-shell = Шел (нов процес)
action-attach = Свързване (главен процес)
action-start = Стартиране
action-stop = Спиране
action-restart = Рестартиране
action-pause = Пауза
action-unpause = Възобновяване
action-web = Отваряне в браузъра
action-remove = Премахване
menu-title = Действия: { $name }
columns-menu-title = Колони
columns-menu-hint = Enter показва/скрива, Наляво/Надясно ширина, r нулира
confirm-title = Потвърждение
alert-title = Известие
confirm-yes = Enter: потвърждаване
confirm-no = Esc: отказ
confirm-container-shell = Да се отвори шел (НОВ процес) в контейнер { $name }? Въведете exit, за да се върнете.
confirm-container-attach = Да се свържете с входа и изхода на главния процес (PID 1) на контейнер { $name }? Обикновена услуга не пише нищо там: празен екран не е грешка.
attach-warning = Ctrl-P Ctrl-Q го освобождава и го оставя да работи. Ctrl-D или exit могат да спрат главния процес (и контейнера).
attach-header = { $name } - главен процес. Ctrl-P Ctrl-Q за изход.
attach-silence = Няма изход от главния процес (това е нормално). Ctrl-P Ctrl-Q за изход.
attach-no-tty = Този контейнер няма TTY: изходът може да изглежда неформатиран.
confirm-container-start = Да се стартира ли контейнер { $name }?
confirm-container-stop = Да се спре ли контейнер { $name }?
confirm-container-restart = Да се рестартира ли контейнер { $name }?
confirm-container-pause = Да се постави ли в пауза контейнер { $name }?
confirm-container-unpause = Да се възобнови ли контейнер { $name }?
confirm-container-remove = Да се премахне ли контейнер { $name }? Данните му в контейнера се губят.
confirm-image-remove = Да се премахне ли образ { $name }?
confirm-volume-remove = Да се премахне ли том { $name }? Данните му се губят.
confirm-network-remove = Да се премахне ли мрежа { $name }?
impact-container-privileged = Този контейнер е ПРИВИЛЕГИРОВАН: шел в него има почти пълен достъп до хоста.
impact-none = Нищо друго не се засяга.
impact-image-used =
    { $n ->
        [one] Използван от { $n } контейнер: { $names }
       *[other] Използван от { $n } контейнера: { $names }
    }
impact-volume-used =
    { $n ->
        [one] Монтиран от { $n } контейнер: { $names }
       *[other] Монтиран от { $n } контейнера: { $names }
    }
impact-network-used =
    { $n ->
        [one] Свързана с { $n } контейнер: { $names }
       *[other] Свързана с { $n } контейнера: { $names }
    }
impact-container-service = Принадлежи към услугата { $service }, която може да го стартира отново.

filter-active = филтър: { $text }
filter-editing = филтър: { $text }_
filter-hide-stopped = спрените са скрити
error-shell = Не можа да се отвори шел в контейнера
error-attach = Не можа да се свърже с контейнера

tools-builder-prune = Кеш на изграждането: неизползваният
tools-builder-prune-all = Кеш на изграждането: целият
tools-builder-prune-old = Кеш на изграждането: по-стар от 24 часа
tools-image-prune-all = Образи без контейнер
tools-system-prune-all = Всичко неизползвано (system prune -a)
tools-confirm-builder-prune = Да се премахне ли кешът на изграждането, който никой не използва? (docker builder prune)
tools-confirm-builder-prune-all = Да се премахне ли ЦЕЛИЯТ кеш на изграждането? Следващите изграждания започват от нулата. (docker builder prune -a)
tools-confirm-builder-prune-old = Да се премахне ли кешът на изграждането, по-стар от 24 часа? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Да се премахнат ли всички образи, които никой контейнер не използва, с етикет или без? (docker image prune -a)
tools-confirm-system-prune-all = Да се премахнат ли ВСИЧКИ спрени контейнери, неизползваните мрежи, неизползваните образи и целият кеш на изграждането? Томовете се запазват. (docker system prune -a)
tools-host-local = На: тази машина
tools-host-remote = На: { $host }
tools-size = Място за освобождаване: поне { $size }
tools-size-unknown = Мястото за освобождаване не е известно предварително.
tools-armed = ТОВА НЕ МОЖЕ ДА СЕ ОТМЕНИ. Натиснете да още веднъж, за да се изпълни.
tools-done = Почистването е готово: освободени са { $size }
tools-failed = Част от почистването е неуспешна: { $errors }

prune-menu-title = Почистване
prune-containers = Спрени контейнери
prune-images = Неизползвани образи
prune-volumes = Неизползвани томове
prune-networks = Неизползвани мрежи
prune-confirm-containers =
    { $n ->
        [one] Да се премахне ли { $n } спрян контейнер?
       *[other] Да се премахнат ли { $n } спрени контейнера?
    }
prune-confirm-images =
    { $n ->
        [one] Да се премахне ли { $n } неизползван образ?
       *[other] Да се премахнат ли { $n } неизползвани образа?
    }
prune-confirm-volumes =
    { $n ->
        [one] Да се премахне ли { $n } неизползван том? Данните му се губят.
       *[other] Да се премахнат ли { $n } неизползвани тома? Данните им се губят.
    }
prune-confirm-networks =
    { $n ->
        [one] Да се премахне ли { $n } неизползвана мрежа?
       *[other] Да се премахнат ли { $n } неизползвани мрежи?
    }
prune-more = ... и още { $n }
prune-size = Място за освобождаване: { $size }
prune-empty-containers = Няма спрени контейнери за почистване.
prune-empty-images = Няма неизползвани образи за почистване.
prune-empty-volumes = Няма неизползвани томове за почистване.
prune-empty-networks = Няма неизползвани мрежи за почистване.
prune-done =
    { $n ->
        [one] Премахнат е { $n } елемент
       *[other] Премахнати са { $n } елемента
    }
prune-failed =
    { $n ->
        [one] { $n } елемент не можа да се премахне: { $errors }
       *[other] { $n } елемента не можаха да се премахнат: { $errors }
    }

bulk-menu-title = Групови действия
bulk-menu-intro = Ще изберете група; действието засяга всички нейни контейнери.
bulk-more = ... и още { $n }
bulk-group-project = Проект на Compose { $name } ({ $n } контейнера)
bulk-group-service = Услуга на Compose { $name } ({ $n } контейнера)
bulk-group-visible = Видими контейнери ({ $n })
bulk-stop = Спиране
bulk-restart = Рестартиране
bulk-pause = Пауза
bulk-unpause = Възобновяване
bulk-remove = Премахване на спрените
bulk-confirm-stop =
    { $n ->
        [one] Да се спре ли { $n } контейнер от { $group }?
       *[other] Да се спрат ли { $n } контейнера от { $group }?
    }
bulk-confirm-restart =
    { $n ->
        [one] Да се рестартира ли { $n } контейнер от { $group }?
       *[other] Да се рестартират ли { $n } контейнера от { $group }?
    }
bulk-confirm-pause =
    { $n ->
        [one] Да се постави ли в пауза { $n } контейнер от { $group }?
       *[other] Да се поставят ли в пауза { $n } контейнера от { $group }?
    }
bulk-confirm-unpause =
    { $n ->
        [one] Да се възобнови ли { $n } контейнер от { $group }?
       *[other] Да се възобновят ли { $n } контейнера от { $group }?
    }
bulk-confirm-remove =
    { $n ->
        [one] Да се премахне ли { $n } спрян контейнер от { $group }?
       *[other] Да се премахнат ли { $n } спрени контейнера от { $group }?
    }
bulk-note-none = Тук няма към какво да се приложат групови действия.
bulk-note-nothing = Никой контейнер от групата не е в състояние, към което това действие се прилага.
bulk-done =
    { $n ->
        [one] Изпълнено върху { $n } контейнер
       *[other] Изпълнено върху { $n } контейнера
    }
bulk-failed =
    { $n ->
        [one] { $n } контейнер е неуспешен: { $errors }
       *[other] { $n } контейнера са неуспешни: { $errors }
    }

compose-title = Compose
compose-menu-title = Проект на Compose { $project }
compose-up-project = Up: целият проект
compose-up-service = Up: услуга { $name }
compose-rebuild = Преизграждане и up: услуга { $name }
compose-restart = Рестартиране: услуга { $name }
compose-down = Down: целият проект
compose-edit = Редактиране на файла на Compose
compose-edit-pick-title = Кой файл на Compose?
compose-confirm-up-project = Да се стартира ли всяка услуга на проект { $project }?
compose-confirm-up-service = Да се стартира ли услугата на проект { $project }?
compose-confirm-rebuild = Да се преизгради ли образът и да се създаде отново услугата на проект { $project }?
compose-confirm-restart = Да се рестартира ли услугата на проект { $project }?
compose-confirm-down = Да се спрат и премахнат ли контейнерите и мрежите на проект { $project }? Томовете и образите се запазват.
compose-recreate = Създай отново: услуга { $name }
compose-down-volumes = Down и изтриване на томовете: целият проект
compose-confirm-recreate = Да се създаде ли отново контейнерът на услугата на проект { $project } (същият образ, без прекомпилиране)?
compose-confirm-down-volumes = Да се спрат и премахнат ли контейнерите, мрежите И ТОМОВЕТЕ на проект { $project }? Данните в томовете се губят завинаги.
compose-volumes = Томове, които ще бъдат изтрити ({ $n }):
compose-volumes-none = Не е известен именуван том, използван от проекта; томовете, декларирани само във файла Compose, също се изтриват.
compose-command = Команда: { $command }
compose-running = работи
compose-exited = код на изход { $code }
compose-failed = не можа да се изпълни: { $message }
compose-close = всеки клавиш затваря
compose-done = Командата на Compose приключи
compose-exit = Командата на Compose приключи с код на изход { $code }
compose-note-no-tool = Compose не е наличен: нито `docker compose`, нито `docker-compose` можаха да се изпълнят.
compose-note-no-project = Изборът няма проект на Compose (или няма услуга, върху която да се действа).
compose-note-no-directory = Директорията на проекта не е на тази машина, затова Compose не може да се изпълни за него.
compose-note-needs-files = Файлът на Compose е на другата машина, затова това действие не е налично с отдалечен демон.
compose-note-remote-plugin = С отдалечен демон може да се използва само добавката `docker compose` (не `docker-compose`).
compose-note-no-editor = Няма зададен редактор: задайте $VISUAL или $EDITOR.
compose-note-busy = Все още работи команда на Compose.
edit-not-editable = Не може да се редактира { $path }: { $why }

web-none = Няма публикуван TCP порт за отваряне
web-menu-title = Отваряне в браузъра
error-open-browser = отваряне на браузъра
error-config = Невалиден конфигурационен файл { $path }
error-config-read = Конфигурационният файл { $path } не може да се прочете
config-unknown =
    { $n ->
        [one] Неизвестна опция е игнорирана в конфигурацията: { $names }
       *[other] Неизвестни опции са игнорирани в конфигурацията: { $names }
    }

custom-confirm = Да се изпълни ли персонализираната команда { $name }?
custom-attach-note = Поема терминала, докато приключи.
custom-done = Персонализираната команда приключи
custom-exit = Персонализираната команда приключи с код на изход { $code }

cli-help =
    bitacle-node { $version } - терминален интерфейс за Docker

    Употреба: bitacle-node [опции]

    Опции:
      --config <file>   Чете този конфигурационен файл вместо стандартния
      --print-config    Показва ефективната конфигурация и излиза
      --host <name|url> Демон на Docker: име от файла със сървъри или URL (както DOCKER_HOST)
      --hosts <file>    Файл със именувани сървъри (по подразбиране hosts.toml до конфигурацията)
      --list-hosts      Показва конфигурираните сървъри и излиза
      --color [<when>]  Цветове: auto (по подразбиране: терминал без NO_COLOR или TERM=dumb), always или never; --no-color е never
      --logs-dir <dir>  Директория за записаните логове (абсолютна, без ..; замества [logs] dir)
      --lang <code>     Език на текстовете (замества конфигурацията и локала)
      --list-languages  Показва езиците (код, собствено име, състояние) и излиза
      --status <icon|text>  Как се изобразява СЪСТОЯНИЕТО на контейнера (замества [ui] status)
      --theme <name>  Цветова тема: dark (по подразбиране), light, mono, nord, dracula, gruvbox-dark... всички са в менюто Y (замества [theme] name)
      --theme-<name> <value>  Един цвят от темата, напр. --theme-accent cyan (име, #RRGGBB или reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Секунди между четенията на статистиката на таблицата (1-3600, по подразбиране 5)
      --stats-detail-interval <s>  Секунди между четенията на статистиката на подробностите (1-3600, по подразбиране 5)
      --stats-table / --no-stats-table  Следи колоните със статистика на таблицата или не
      --hide-stopped / --no-hide-stopped  Започва със скрити спрени елементи или не
      --show-self / --no-show-self  Показва или не контейнера, в който работи bitacle-node
      --mouse / --no-mouse  Улавя мишката или не
      --logs-timestamps / --no-logs-timestamps  Логовете започват с часови марки или не
      --logs-tail <n>   Първо поискани редове от лога (замества [logs] tail)
      --logs-since <t>  Само логове по-нови от това (30s, 10m, 2h, 1d; замества [logs] since)
      --logs-timezone <name>  Часова зона на часовете в дневниците (име по IANA; по подразбиране: TZ, иначе UTC)
      --logs-timestamp-format <fmt>  Формат strftime на часовете в дневниците (по подразбиране %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Показва или скрива редовете stderr в дневниците
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  Търсенето в дневниците различава главни и малки букви или не
      --stats-history <n>  Проби, пазени за графиките (2-3600)
      --key <action=key>  Преназначава едно действие, напр. --key quit=ctrl+x (повтаряемо)
      --set <key=value>  Всяка опция на конфигурацията, напр. --set logs.tail=50 (повтаряемо)
      --save / --no-save  Запомня (или не) промените, направени в програмата (по подразбиране: запомня)
      --reset-state     Първо изтрива файла със запомнените промени
      -h, --help        Показва тази помощ и излиза
      -V, --version     Показва версията и излиза

    Статистиката се иска за един контейнер наведнъж, разпределена в интервала.
    Опцията history ([stats] history) е брой проби: графиките покриват history x interval.
cli-error-value = Невалидна стойност за { $option }: { $why }
print-state-file = # файл със състоянието (промени, направени в програмата): { $path }
state-corrupt = Запазеното състояние { $path } се игнорира: { $message }
state-save-failed = Състоянието не можа да се запази: { $message }
origin-default = по подразбиране
origin-file = файл
origin-saved = запазено
origin-cli = команден ред
cli-error-unknown = Неизвестна опция: { $option }
cli-error-missing = Опцията { $option } изисква стойност
cli-error-lang = Неподдържан език { $lang } (използвайте един от: { $supported })
cli-error-interval = Невалиден брой секунди: { $value } (използвайте 1-3600; допускат се десетични)

search-count =
    { $total ->
        [0] Няма съвпадения
       *[other] { $current }/{ $total }
    }
search-prev = < предишно
search-next = следващо >

action-save-logs = Запис на логовете
save-logs-done = Логовете са записани в { $path }
save-logs-failed = Логовете не можаха да се запишат: { $message }
save-logs-none = Отворете логовете (d), за да ги запишете
save-logs-no-dir = Няма директория за данни: задайте HOME или XDG_DATA_HOME
filter-field-all = всичко
filter-field-name = име
filter-field-image = образ
filter-field-status = състояние
filter-field-ports = портове
key-filter-field = смяна на полето на филтъра
jump-none = Няма свързан { $kind } за { $name }

help-context-status = Символи за състоянието (колона СЪСТОЯНИЕ; обикновени ASCII символи)
status-help-running = работи (зелено)
status-help-unhealthy = работи, но е нездрав (червено)
status-help-starting = работи, проверката на здравето започва (жълто)
status-help-paused = в пауза (жълто)
status-help-restarting = рестартира се (жълто)
status-help-created = създаден, никога не е стартиран (сиво)
status-help-exited = завършил: сиво, ако кодът е 0, иначе червено с кода (x 137 | 5 min)
status-help-dead = мъртъв (червено)
status-unit-second = s
status-unit-minute = min
status-unit-hour = h
status-unit-day = d
status-unit-week = w
status-unit-month = mo
status-unit-year = y
status-under-second = <1 s
cli-error-status = Невалиден --status: { $value } (използвайте icon или text)
cli-error-color = Невалиден --color: { $value } (използвайте auto, always или never)

error-host-tls = Тази версия на bitacle-node не може да използва TLS (https:// или DOCKER_TLS_VERIFY) за { $host }: използвайте ssh:// или обикновен tcp:// в доверена мрежа.
error-host-scheme = Хостът на Docker { $host } не се поддържа: използвайте unix://, tcp://, http:// или ssh://.
error-unreachable = Демонът на Docker не може да бъде достигнат: проверете хоста, мрежата, дали работи и, за ssh://, дали `ssh` влиза без да пита
error-socket-permission = Няма право да се използва сокетът на Docker: вероятно потребителят ви не е в групата docker
error-timeout = Демонът на Docker не отговори навреме
help-remote-heading = Отдалечен демон на Docker
help-remote-custom = Персонализираните команди се изпълняват на ТАЗИ машина, не на отдалечената.
help-remote-compose = Compose: отдалечено работят само restart и down (файловете са на другата машина, затова няма и «Редактиране на файла на Compose»).
custom-remote-note = Изпълнява се на тази машина, не на отдалечения демон.
compose-remote-target = На отдалечения демон { $host }

error-hosts = Невалиден файл със сървъри { $path }
error-hosts-read = Файлът със сървъри { $path } не може да се прочете
error-host-unknown = Неизвестен сървър { $name }. Налични: { $available }
hosts-unknown = Неизвестен ключ е игнориран във файла със сървъри: { $key }
hosts-permissions = Твърде отворени права за { $path } (режим { $mode })
print-hosts-file = # файл със сървъри: { $path }
print-host = # сървър: { $name } { $url }

key-settings = редактиране на сървъри / настройки
key-theme = цветова тема
key-hosts = свързване към друг сървър
key-menu = меню
settings-menu-title = Редактиране
settings-edit-hosts = Редактиране на сървърите (hosts.toml)
settings-edit-config = Редактиране на конфигурацията (config.toml)
settings-language = Език
settings-theme = Тема
language-menu-title = Език
theme-menu-title = Цветова тема
hosts-menu-title = Сървъри
main-menu-title = Меню
language-saved = Езикът е запазен; променя се след рестартиране на bitacle-node.
settings-invalid-title = Файлът не е валиден
settings-edit-again = Редактиране отново
settings-discard = Отхвърляне на промените ми
settings-hosts-applied = Сървърите са презаредени: { $n ->
    [one] { $n } сървър
   *[other] { $n } сървъра
}.
settings-hosts-restart = Използваният сървър е променен: рестартирайте bitacle-node, за да се свържете с него.
settings-config-applied = Конфигурацията е презаредена.
settings-config-restart = Презареждането е готово; езикът се променя само след рестартиране на bitacle-node.
settings-failed = Редакторът не можа да се отвори: { $message }
template-hosts =
    # Именувани сървъри на Docker: използват се с --host ИМЕ.
    # Този файл е личен (режим 600). Никога не слагайте парола в URL.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Продукция"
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
    # Конфигурация на bitacle-node. Всеки ред е по избор; стойност тук се замества от командния ред.
    #
    # language = "bg"
    # hide_stopped = false
    # show_self = false
    # mouse = true
    # color = "auto"   # auto, always или never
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
settings-no-path = Няма място за този файл: задайте $HOME или $XDG_CONFIG_HOME.

# Меню на елемент (клавиатура x, десен бутон)
action-compose = Compose...
action-bulk = Групови действия...
action-tools = Инструменти...
action-jump = Показване на свързани: { $kind }
action-copy-id = Копиране на ID
action-copy-name = Копиране на името
action-copy-image = Копиране на образа (repo:tag)
action-filter-by = Филтриране по { $value }
menu-empty = Няма действия за този елемент
copied = Копирано в клипборда (нужна е поддръжка на OSC 52 в терминала)

action-alias = Редактиране на етикета
alias-editing = Етикет: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = смяна на етикета на елемента
key-columns = показване, скриване и преоразмеряване на колони
enter-no-containers = Няма контейнери, които използват този елемент
enter-no-volumes = Този контейнер няма томове

help-state-on = вкл.
help-state-off = изкл.
key-settings-where = Настройки: клавишът за редактиране отгоре ({ $key }) отваря конфигурацията и сървърите; там клавишите могат да се преназначават.
history-size = РАЗМЕР
history-command = КОМАНДА
sub-project-logs = Логове на проекта
processes-container = КОНТЕЙНЕР
key-stderr = показване/скриване на редовете stderr
key-search-case = търсене: различаване на главни/малки да/не
key-scroll-horizontal = хоризонтално превъртане
logs-format-invalid = Невалиден формат на времевия печат { $format }; използва се подразбиращият се
