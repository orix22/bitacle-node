# Textos do bitacle-node, português.

tab-images = Imagens
tab-services = Serviços
tab-containers = Contentores
tab-volumes = Volumes
tab-networks = Redes

col-tags = ETIQUETAS
col-size = TAMANHO
col-used-by = USADO POR
col-project = PROJETO
col-service = SERVIÇO
col-running = EM EXECUÇÃO
col-name = NOME
col-image = IMAGEM
col-status = ESTADO
col-ports = PORTAS
col-driver = DRIVER
col-scope = ÂMBITO
col-containers = CONTENTORES

title-running =
    { $n ->
        [one] { $n } contentor em execução
       *[other] { $n } contentores em execução
    }
host-local = local

help-title = Ajuda
help-close = Fechar
button-accept = Aceitar
button-cancel = Cancelar
help-context-global = Global
help-context-tables = Tabelas
help-context-detail = Painel de detalhe e registos
help-context-menus = Menus e confirmações
help-context-mouse = Rato
key-help = ajuda
key-quit = sair
key-quit-ctrl = sair (também ao escrever ou numa janela)
key-tabs = separadores
key-tab-step = separador anterior / seguinte
key-back = voltar
key-actions = ações
key-bulk = ações em grupo
key-bulk-example = Ações em grupo ({ $key }): aplicar uma ação a um grupo inteiro de contentores, p. ex. parar todos os contentores do projeto X.
key-compose = compose
key-rebuild = reconstruir
key-prune = ferramentas de limpeza
key-shell = shell (novo processo)
key-web = web
key-attach = anexar (processo principal)
key-timestamps = marcas de tempo
key-mouse = rato
key-redraw = redesenhar o ecrã
key-move = mover
key-move-fast = movimento rápido (10 linhas)
key-first-last = primeira / última linha
key-follow = seguir
key-jump-images = imagens relacionadas
key-jump-services = serviços relacionados
key-jump-containers = contentores relacionados
key-jump-volumes = volumes relacionados
key-jump-networks = redes relacionadas
key-sort = ordenar
key-unsort = desordenar
key-filter = filtrar
key-hide-stopped = ocultar parados
key-clear-filter = remover o filtro
key-view = vista
key-subview = subvista anterior / seguinte
key-subview-direct = subvista por número
key-subview-to = subvista: { $prev } > { $next }
key-focus = foco
key-leave-focus = sair do foco
key-size = tamanho do painel
key-hide-panel = ocultar painel
key-scroll = deslocar
key-top-bottom = início / fim (com o foco)
key-search = pesquisar nos registos (com o foco)
key-next-match = ocorrência seguinte/anterior
key-save-logs = guardar registos
key-save-logs-note = Ao guardar, as linhas que o painel contém (não todo o histórico) são escritas num novo ficheiro em ~/.local/share/bitacle-node/logs (ou [logs] dir); nunca se substitui nada
key-stats-note = As estatísticas são lidas a cada interval segundos (stats interval e detail_interval, 5 por omissão); os gráficos guardam history amostras, por isso cobrem history x interval segundos
key-menu-move = mover no menu
key-menu-choose = escolher
key-menu-confirm = confirmar o botão em foco (um destrutivo começa em Não)
key-menu-cancel = cancelar (n também); Tab ou setas: mudar de botão
mouse-tab = Clicar num separador: abri-lo
mouse-row = Clicar numa linha: selecioná-la
mouse-double = Duplo clique numa linha: segui-la (Enter)
mouse-wheel = Roda: mover na tabela, deslocar o painel ou esta ajuda
mouse-header = Clicar no título de uma coluna: ordenar por ela
mouse-path = Clicar numa parte do caminho do título: voltar a ela
mouse-subview = Clicar numa vista do painel: mostrá-la
mouse-border = Arrastar a borda do painel: redimensioná-lo
mouse-filter = Clicar no filtro: escrever nele
mouse-search = Clicar na barra de pesquisa ou nas suas setas: escrever ou percorrer as ocorrências
mouse-right = Clique direito numa linha: menu de ações para ela
mouse-menu = Clicar numa opção de um menu ou em Sim / Não: escolhê-la
mouse-help = Clicar fora desta janela ou em Fechar: fechá-la
mouse-toggle = { $key } desliga o rato para selecionar texto (ou Shift + arrastar)
mouse-off = rato desligado ({ $key } liga-o)
error-line = erro: { $message }

error-docker-timeout = O Docker não respondeu em { $secs } s
error-connect = ligar ao daemon do Docker
error-list-containers = listar os contentores
error-list-images = listar as imagens
error-list-volumes = listar os volumes
error-list-networks = listar as redes
error-read-events = ler os eventos do terminal
error-event-sources = as fontes de eventos pararam

sub-inspect = Inspecionar
sub-logs = Registos
sub-history = Histórico
sub-usage = Utilização
sub-containers = Contentores
sub-config = Configuração

detail-empty = Nada selecionado
detail-loading = A carregar...
detail-none = Nada para mostrar
detail-no-logs = Ainda sem linhas de registo
detail-following = a seguir
config-none = Sem etiquetas Compose
usage-size = Tamanho: { $size }
usage-refs =
    { $n ->
        [one] Usado por { $n } contentor
       *[other] Usado por { $n } contentores
    }
usage-unavailable = não disponível
usage-unknown = Utilização não comunicada pelo daemon
usage-not-in-use = Não está em uso: o tamanho de um volume só pode ser lido enquanto um contentor o usa

error-inspect = inspecionar o elemento
error-history = ler o histórico da imagem
error-usage = ler a utilização do disco
error-logs = ler os registos

sub-stats = Estatísticas
sub-processes = Processos
stats-waiting = A aguardar a primeira amostra...
stats-cpu = CPU { $pct } %
stats-memory = Memória { $used }
stats-memory-limit = Memória { $used } / { $limit }
stats-network = Rede  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Disco  leitura { $read }  escrita { $write }
link-connecting = o a ligar
link-reconnecting = o a religar em { $secs } s
error-stats = ler as estatísticas
error-stopped = O contentor não tem processos porque está parado
error-stopped-stats = O contentor não tem estatísticas porque está parado
error-paused = O contentor está em pausa: não tem processos nem estatísticas até ser retomado
error-gone = O elemento já não existe
error-forbidden = O Docker recusou o pedido (permissão negada)
error-conflict = O elemento está num estado que não permite isto
error-top = listar os processos

col-memory = MEMÓRIA

action-shell = Shell (novo processo)
action-attach = Anexar (processo principal)
action-start = Iniciar
action-stop = Parar
action-restart = Reiniciar
action-pause = Pausar
action-unpause = Retomar
action-web = Abrir no navegador
action-remove = Remover
menu-title = Ações: { $name }
columns-menu-title = Colunas
columns-menu-hint = Enter mostrar/ocultar, Esquerda/Direita largura, r repor
confirm-title = Confirmar
alert-title = Aviso
confirm-yes = Enter: confirmar
confirm-no = Esc: cancelar
confirm-container-shell = Abrir uma shell (um NOVO processo) no contentor { $name }? Escreva exit para voltar.
confirm-container-attach = Anexar à entrada e saída do processo principal (PID 1) do contentor { $name }? Um serviço normal não escreve nada ali: um ecrã em branco não é um erro.
attach-warning = Ctrl-P Ctrl-Q larga-o e deixa-o em execução. Ctrl-D ou exit pode parar o processo principal (e o contentor).
attach-header = { $name } - processo principal. Ctrl-P Ctrl-Q para sair.
attach-silence = Sem saída do processo principal (é normal). Ctrl-P Ctrl-Q para sair.
attach-no-tty = Este contentor não tem TTY: a saída pode parecer sem formato.
confirm-container-start = Iniciar o contentor { $name }?
confirm-container-stop = Parar o contentor { $name }?
confirm-container-restart = Reiniciar o contentor { $name }?
confirm-container-pause = Pausar o contentor { $name }?
confirm-container-unpause = Retomar o contentor { $name }?
confirm-container-remove = Remover o contentor { $name }? Os seus dados no contentor perdem-se.
confirm-image-remove = Remover a imagem { $name }?
confirm-volume-remove = Remover o volume { $name }? Os seus dados perdem-se.
confirm-network-remove = Remover a rede { $name }?
impact-container-privileged = Este contentor é PRIVILEGIADO: uma shell nele tem acesso quase total ao anfitrião.
impact-none = Nada mais é afetado.
impact-image-used =
    { $n ->
        [one] Usada por { $n } contentor: { $names }
       *[other] Usada por { $n } contentores: { $names }
    }
impact-volume-used =
    { $n ->
        [one] Montado por { $n } contentor: { $names }
       *[other] Montado por { $n } contentores: { $names }
    }
impact-network-used =
    { $n ->
        [one] Ligada a { $n } contentor: { $names }
       *[other] Ligada a { $n } contentores: { $names }
    }
impact-container-service = Pertence ao serviço { $service }, que pode iniciá-lo novamente.

filter-active = filtro: { $text }
filter-editing = filtro: { $text }_
filter-hide-stopped = parados ocultos
error-shell = Não foi possível abrir uma shell no contentor
error-attach = Não foi possível anexar ao contentor

tools-builder-prune = Cache de build: não usada
tools-builder-prune-all = Cache de build: toda
tools-builder-prune-old = Cache de build: com mais de 24 horas
tools-image-prune-all = Imagens sem contentor
tools-system-prune-all = Tudo o que não está em uso (system prune -a)
tools-confirm-builder-prune = Remover a cache de build que ninguém usa? (docker builder prune)
tools-confirm-builder-prune-all = Remover TODA a cache de build? As próximas builds começam do zero. (docker builder prune -a)
tools-confirm-builder-prune-old = Remover a cache de build com mais de 24 horas? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Remover todas as imagens que nenhum contentor usa, com etiqueta ou sem ela? (docker image prune -a)
tools-confirm-system-prune-all = Remover TODOS os contentores parados, as redes não usadas, as imagens não usadas e toda a cache de build? Os volumes são mantidos. (docker system prune -a)
tools-host-local = Em: esta máquina
tools-host-remote = Em: { $host }
tools-size = Espaço a libertar: pelo menos { $size }
tools-size-unknown = O espaço a libertar não é conhecido de antemão.
tools-armed = ISTO NÃO SE PODE DESFAZER. Prima sim outra vez para executar.
tools-done = Limpeza concluída: { $size } libertados
tools-failed = Parte da limpeza falhou: { $errors }

prune-menu-title = Limpar
prune-containers = Contentores parados
prune-images = Imagens não usadas
prune-volumes = Volumes não usados
prune-networks = Redes não usadas
prune-confirm-containers =
    { $n ->
        [one] Remover { $n } contentor parado?
       *[other] Remover { $n } contentores parados?
    }
prune-confirm-images =
    { $n ->
        [one] Remover { $n } imagem não usada?
       *[other] Remover { $n } imagens não usadas?
    }
prune-confirm-volumes =
    { $n ->
        [one] Remover { $n } volume não usado? Os seus dados perdem-se.
       *[other] Remover { $n } volumes não usados? Os seus dados perdem-se.
    }
prune-confirm-networks =
    { $n ->
        [one] Remover { $n } rede não usada?
       *[other] Remover { $n } redes não usadas?
    }
prune-more = ... e mais { $n }
prune-size = Espaço a libertar: { $size }
prune-empty-containers = Não há contentores parados para limpar.
prune-empty-images = Não há imagens não usadas para limpar.
prune-empty-volumes = Não há volumes não usados para limpar.
prune-empty-networks = Não há redes não usadas para limpar.
prune-done =
    { $n ->
        [one] Removido { $n } elemento
       *[other] Removidos { $n } elementos
    }
prune-failed =
    { $n ->
        [one] Não foi possível remover { $n } elemento: { $errors }
       *[other] Não foi possível remover { $n } elementos: { $errors }
    }

bulk-menu-title = Ações em grupo
bulk-menu-intro = Vai escolher um grupo; a ação afeta todos os seus contentores.
bulk-more = ... e mais { $n }
bulk-group-project = Projeto Compose { $name } ({ $n } contentores)
bulk-group-service = Serviço Compose { $name } ({ $n } contentores)
bulk-group-visible = Contentores visíveis ({ $n })
bulk-stop = Parar
bulk-restart = Reiniciar
bulk-pause = Pausar
bulk-unpause = Retomar
bulk-remove = Remover os parados
bulk-confirm-stop =
    { $n ->
        [one] Parar { $n } contentor de { $group }?
       *[other] Parar { $n } contentores de { $group }?
    }
bulk-confirm-restart =
    { $n ->
        [one] Reiniciar { $n } contentor de { $group }?
       *[other] Reiniciar { $n } contentores de { $group }?
    }
bulk-confirm-pause =
    { $n ->
        [one] Pausar { $n } contentor de { $group }?
       *[other] Pausar { $n } contentores de { $group }?
    }
bulk-confirm-unpause =
    { $n ->
        [one] Retomar { $n } contentor de { $group }?
       *[other] Retomar { $n } contentores de { $group }?
    }
bulk-confirm-remove =
    { $n ->
        [one] Remover { $n } contentor parado de { $group }?
       *[other] Remover { $n } contentores parados de { $group }?
    }
bulk-note-none = Aqui não há nada a que aplicar ações em grupo.
bulk-note-nothing = Nenhum contentor do grupo está num estado a que esta ação se aplique.
bulk-done =
    { $n ->
        [one] Feito em { $n } contentor
       *[other] Feito em { $n } contentores
    }
bulk-failed =
    { $n ->
        [one] { $n } contentor falhou: { $errors }
       *[other] { $n } contentores falharam: { $errors }
    }

compose-title = Compose
compose-menu-title = Projeto Compose { $project }
compose-up-project = Up: o projeto inteiro
compose-up-service = Up: serviço { $name }
compose-rebuild = Reconstruir e up: serviço { $name }
compose-restart = Reiniciar: serviço { $name }
compose-down = Down: o projeto inteiro
compose-edit = Editar o ficheiro Compose
compose-edit-pick-title = Que ficheiro Compose?
compose-confirm-up-project = Iniciar todos os serviços do projeto { $project }?
compose-confirm-up-service = Iniciar o serviço do projeto { $project }?
compose-confirm-rebuild = Reconstruir a imagem e recriar o serviço do projeto { $project }?
compose-confirm-restart = Reiniciar o serviço do projeto { $project }?
compose-confirm-down = Parar e remover os contentores e as redes do projeto { $project }? Os volumes e as imagens são mantidos.
compose-recreate = Recriar: serviço { $name }
compose-down-volumes = Down e apagar os volumes: todo o projeto
compose-confirm-recreate = Recriar o contentor do serviço do projeto { $project } (a mesma imagem, sem reconstruir)?
compose-confirm-down-volumes = Parar e remover os contentores, as redes E OS VOLUMES do projeto { $project }? Os dados dos volumes perdem-se para sempre.
compose-volumes = Volumes que serão apagados ({ $n }):
compose-volumes-none = Não se conhece nenhum volume com nome em uso pelo projeto; os volumes apenas declarados no ficheiro Compose também são apagados.
compose-command = Comando: { $command }
compose-running = em execução
compose-exited = código de saída { $code }
compose-failed = não foi possível executar: { $message }
compose-close = qualquer tecla fecha
compose-done = Comando Compose concluído
compose-exit = O comando Compose terminou com o código de saída { $code }
compose-note-no-tool = O Compose não está disponível: não foi possível executar nem `docker compose` nem `docker-compose`.
compose-note-no-project = A seleção não tem projeto Compose (ou serviço em que atuar).
compose-note-no-directory = O diretório do projeto não está nesta máquina, por isso não se pode executar o Compose para ele.
compose-note-needs-files = O ficheiro Compose está na outra máquina, por isso esta ação não está disponível com um daemon remoto.
compose-note-remote-plugin = Com um daemon remoto só se pode usar o plugin `docker compose` (não `docker-compose`).
compose-note-no-editor = Nenhum editor definido: defina $VISUAL ou $EDITOR.
compose-note-busy = Um comando Compose ainda está em execução.
edit-not-editable = Não é possível editar { $path }: { $why }

web-none = Nenhuma porta TCP publicada para abrir
web-menu-title = Abrir no navegador
error-open-browser = abrir o navegador
error-config = Ficheiro de configuração inválido { $path }
error-config-read = Não é possível ler o ficheiro de configuração { $path }
config-unknown =
    { $n ->
        [one] Opção desconhecida ignorada na configuração: { $names }
       *[other] Opções desconhecidas ignoradas na configuração: { $names }
    }

custom-confirm = Executar o comando personalizado { $name }?
custom-attach-note = Ocupa o terminal até terminar.
custom-done = Comando personalizado concluído
custom-exit = O comando personalizado terminou com o código de saída { $code }

cli-help =
    bitacle-node { $version } - uma interface de terminal para o Docker

    Utilização: bitacle-node [opções]

    Opções:
      --config <file>   Ler este ficheiro de configuração em vez do predefinido
      --print-config    Imprimir a configuração efetiva e sair
      --host <name|url> Daemon do Docker: um nome do ficheiro de servidores, ou um URL (como DOCKER_HOST)
      --hosts <file>    Ficheiro de servidores com nome (predefinido: hosts.toml junto à configuração)
      --list-hosts      Listar os servidores configurados e sair
      --color [<when>]  Cores: auto (predefinido: um terminal sem NO_COLOR nem TERM=dumb), always ou never; --no-color é never
      --logs-dir <dir>  Diretório onde se guardam os registos (absoluto, sem ..; substitui [logs] dir)
      --lang <code>     Idioma dos textos (substitui a configuração e o locale)
      --list-languages  Listar os idiomas (código, nome próprio, estado) e sair
      --status <icon|text>  Como se desenha o STATUS do contentor (substitui [ui] status)
      --theme <name>  Tema de cores: dark (predefinido), light, mono, nord, dracula, gruvbox-dark... todos no menu Y (substitui [theme] name)
      --theme-<name> <value>  Uma cor do tema, p. ex. --theme-accent cyan (nome, #RRGGBB ou reset); --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Segundos entre leituras das estatísticas da tabela (1-3600, predefinido 5)
      --stats-detail-interval <s>  Segundos entre leituras das estatísticas do detalhe (1-3600, predefinido 5)
      --stats-table / --no-stats-table  Monitorizar ou não as colunas de estatísticas da tabela
      --hide-stopped / --no-hide-stopped  Começar com os elementos parados ocultos ou não
      --show-self / --no-show-self  Mostrar ou não o contentor onde corre o bitacle-node
      --mouse / --no-mouse  Capturar o rato ou não
      --logs-timestamps / --no-logs-timestamps  Os registos começam com marcas de tempo ou não
      --logs-tail <n>   Linhas de registo pedidas primeiro (substitui [logs] tail)
      --logs-since <t>  Só registos mais recentes que isto (30s, 10m, 2h, 1d; substitui [logs] since)
      --logs-timezone <name>  Fuso horário das horas dos logs (nome IANA; predefinição: TZ, senão UTC)
      --logs-timestamp-format <fmt>  Formato strftime das horas dos logs (predefinição %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Mostra ou oculta as linhas de stderr dos logs
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  A pesquisa nos logs distingue maiúsculas ou não
      --stats-history <n>  Amostras guardadas para os gráficos (2-3600)
      --key <action=key>  Reatribuir uma ação, p. ex. --key quit=ctrl+x (repetível)
      --set <key=value>  Qualquer opção da configuração, p. ex. --set logs.tail=50 (repetível)
      --save / --no-save  Lembrar (ou não) as alterações feitas dentro do programa (predefinido: lembrar)
      --reset-state     Apagar primeiro o ficheiro das alterações memorizadas
      -h, --help        Mostrar esta ajuda e sair
      -V, --version     Mostrar a versão e sair

    As estatísticas são pedidas um contentor de cada vez, repartidas pelo intervalo.
    A opção de histórico ([stats] history) é um número de amostras: os gráficos cobrem history x intervalo.
cli-error-value = Valor inválido para { $option }: { $why }
print-state-file = # ficheiro de estado (alterações feitas dentro do programa): { $path }
state-corrupt = A ignorar o estado guardado { $path }: { $message }
state-save-failed = Não foi possível guardar o estado: { $message }
origin-default = predefinido
origin-file = ficheiro
origin-saved = guardado
origin-cli = linha de comandos
cli-error-unknown = Opção desconhecida: { $option }
cli-error-missing = A opção { $option } precisa de um valor
cli-error-lang = Idioma não suportado { $lang } (use um de: { $supported })
cli-error-interval = Número de segundos inválido: { $value } (use 1-3600; decimais permitidos)

search-count =
    { $total ->
        [0] Sem ocorrências
       *[other] { $current }/{ $total }
    }
search-prev = < anterior
search-next = seguinte >

action-save-logs = Guardar registos
save-logs-done = Registos guardados em { $path }
save-logs-failed = Não foi possível guardar os registos: { $message }
save-logs-none = Abra os registos (d) para os guardar
save-logs-no-dir = Sem diretório de dados: defina HOME ou XDG_DATA_HOME
filter-field-all = tudo
filter-field-name = nome
filter-field-image = imagem
filter-field-status = estado
filter-field-ports = portas
key-filter-field = mudar o campo do filtro
jump-none = Sem { $kind } relacionados para { $name }

help-context-status = Símbolos de estado (coluna STATUS; símbolos ASCII simples)
status-help-running = em execução (verde)
status-help-unhealthy = em execução mas com problemas (vermelho)
status-help-starting = em execução, verificação de saúde a iniciar (amarelo)
status-help-paused = em pausa (amarelo)
status-help-restarting = a reiniciar (amarelo)
status-help-created = criado, nunca iniciado (cinzento)
status-help-exited = terminado: cinzento se o código é 0, vermelho com o código caso contrário (x 137 | 5 min)
status-help-dead = morto (vermelho)
status-unit-second = s
status-unit-minute = min
status-unit-hour = h
status-unit-day = d
status-unit-week = sem
status-unit-month = m
status-unit-year = a
status-under-second = <1 s
cli-error-status = --status inválido: { $value } (use icon ou text)
cli-error-color = --color inválido: { $value } (use auto, always ou never)

error-host-tls = Esta compilação do bitacle-node não pode usar TLS (https:// ou DOCKER_TLS_VERIFY) para { $host }: use ssh:// ou um tcp:// simples numa rede de confiança.
error-host-scheme = O anfitrião Docker { $host } não é suportado: use unix://, tcp://, http:// ou ssh://.
error-unreachable = Não é possível contactar o daemon do Docker: verifique o anfitrião, a rede, se está em execução e, para ssh://, se `ssh` consegue iniciar sessão sem perguntar
error-socket-permission = Sem permissão para usar o socket do Docker: o seu utilizador provavelmente não está no grupo docker
error-timeout = O daemon do Docker não respondeu a tempo
help-remote-heading = Daemon Docker remoto
help-remote-custom = Os comandos personalizados executam-se NESTA máquina, não na remota.
help-remote-compose = Compose: só funcionam em remoto reiniciar e down (os ficheiros estão na outra máquina, por isso também não há «Editar o ficheiro Compose»).
custom-remote-note = Executa-se nesta máquina, não no daemon remoto.
compose-remote-target = No daemon remoto { $host }

error-hosts = Ficheiro de servidores inválido { $path }
error-hosts-read = Não é possível ler o ficheiro de servidores { $path }
error-host-unknown = Servidor desconhecido { $name }. Disponíveis: { $available }
hosts-unknown = Chave desconhecida ignorada no ficheiro de servidores: { $key }
hosts-permissions = Permissões demasiado abertas em { $path } (modo { $mode })
print-hosts-file = # ficheiro de servidores: { $path }
print-host = # servidor: { $name } { $url }

key-settings = editar servidores / definições
key-theme = tema de cores
key-hosts = ligar a outro servidor
key-menu = menu
settings-menu-title = Editar
settings-edit-hosts = Editar os servidores (hosts.toml)
settings-edit-config = Editar a configuração (config.toml)
settings-language = Idioma
settings-theme = Tema
language-menu-title = Idioma
theme-menu-title = Tema de cores
hosts-menu-title = Servidores
main-menu-title = Menu
language-saved = Idioma guardado; muda depois de reiniciar o bitacle-node.
settings-invalid-title = O ficheiro não é válido
settings-edit-again = Editar de novo
settings-discard = Descartar as minhas alterações
settings-hosts-applied = Servidores recarregados: { $n ->
    [one] { $n } servidor
   *[other] { $n } servidores
}.
settings-hosts-restart = O servidor em uso mudou: reinicie o bitacle-node para se ligar a ele.
settings-config-applied = Configuração recarregada.
settings-config-restart = Recarga feita; o idioma só muda depois de reiniciar o bitacle-node.
settings-failed = Não foi possível abrir o editor: { $message }
template-hosts =
    # Servidores Docker com nome: use-os com --host NOME.
    # Este ficheiro é privado seu (modo 600). Nunca ponha uma palavra-passe num URL.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Produção"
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
    # Configuração do bitacle-node. Todas as linhas são opcionais; um valor aqui é substituído pela linha de comandos.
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
settings-no-path = Não há lugar para este ficheiro: defina $HOME ou $XDG_CONFIG_HOME.

# Menu de um elemento (teclado x, clique direito)
action-compose = Compose...
action-bulk = Ações em grupo...
action-tools = Ferramentas...
action-jump = Mostrar { $kind } relacionados
action-copy-id = Copiar o ID
action-copy-name = Copiar o nome
action-copy-image = Copiar a imagem (repo:tag)
action-filter-by = Filtrar por { $value }
menu-empty = Sem ações para este elemento
copied = Copiado para a área de transferência (requer suporte OSC 52 no terminal)

action-alias = Editar a etiqueta
alias-editing = Etiqueta: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = mudar a etiqueta do elemento
key-columns = mostrar, ocultar e redimensionar colunas
enter-no-containers = Nenhum contentor usa este elemento
enter-no-volumes = Este contentor não tem volumes

help-state-on = ligado
help-state-off = desligado
key-settings-where = Definições: a tecla de edição acima ({ $key }) abre a configuração e os servidores; as teclas podem ser reatribuídas aí.
history-size = TAMANHO
history-command = COMANDO
sub-project-logs = Logs do projeto
processes-container = CONTENTOR
key-stderr = mostrar/ocultar linhas de stderr
key-search-case = pesquisa: maiúsculas sim/não
key-scroll-horizontal = deslocar na horizontal
logs-format-invalid = Formato de data e hora inválido { $format }; a usar o predefinido
