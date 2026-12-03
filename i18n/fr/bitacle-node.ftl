# Textes de bitacle-node, français.

tab-images = Images
tab-services = Services
tab-containers = Conteneurs
tab-volumes = Volumes
tab-networks = Réseaux

col-tags = TAGS
col-size = TAILLE
col-used-by = UTILISÉ PAR
col-project = PROJET
col-service = SERVICE
col-running = EN COURS
col-name = NOM
col-image = IMAGE
col-status = ÉTAT
col-ports = PORTS
col-driver = PILOTE
col-scope = PORTÉE
col-containers = CONTENEURS

title-running =
    { $n ->
        [0] { $n } conteneur en cours d'exécution
        [one] { $n } conteneur en cours d'exécution
       *[other] { $n } conteneurs en cours d'exécution
    }
host-local = local

help-title = Aide
help-close = Fermer
button-accept = Accepter
button-cancel = Annuler
help-context-global = Global
help-context-tables = Tableaux
help-context-detail = Panneau de détail et journaux
help-context-menus = Menus et confirmations
help-context-mouse = Souris
key-help = aide
key-quit = quitter
key-quit-ctrl = quitter (aussi pendant la saisie ou dans une fenêtre)
key-tabs = onglets
key-tab-step = onglet précédent / suivant
key-back = retour
key-actions = actions
key-bulk = actions de groupe
key-bulk-example = Actions de groupe ({ $key }) : appliquer une action à tout un groupe de conteneurs, p. ex. arrêter tous les conteneurs du projet X.
key-compose = compose
key-rebuild = reconstruire
key-prune = outils de nettoyage
key-shell = shell (nouveau processus)
key-web = web
key-attach = attacher (processus principal)
key-timestamps = horodatages
key-mouse = souris
key-redraw = redessiner l'écran
key-move = déplacer
key-move-fast = déplacement rapide (10 lignes)
key-first-last = première / dernière ligne
key-follow = suivre
key-jump-images = images liées
key-jump-services = services liés
key-jump-containers = conteneurs liés
key-jump-volumes = volumes liés
key-jump-networks = réseaux liés
key-sort = trier
key-unsort = annuler le tri
key-filter = filtrer
key-hide-stopped = masquer les arrêtés
key-clear-filter = retirer le filtre
key-view = vue
key-subview = sous-vue précédente / suivante
key-subview-direct = sous-vue par numéro
key-subview-to = sous-vue : { $prev } > { $next }
key-focus = focus
key-leave-focus = quitter le focus
key-size = taille du panneau
key-hide-panel = masquer le panneau
key-scroll = défiler
key-top-bottom = début / fin (avec le focus)
key-search = chercher dans les journaux (avec le focus)
key-next-match = résultat suivant/précédent
key-save-logs = enregistrer les journaux
key-save-logs-note = L'enregistrement écrit les lignes que contient le panneau (pas tout l'historique) dans un nouveau fichier de ~/.local/share/bitacle-node/logs (ou [logs] dir) ; rien n'est jamais écrasé
key-stats-note = Les statistiques sont lues toutes les interval secondes (stats interval et detail_interval, 5 par défaut) ; les sparklines conservent history échantillons, donc elles couvrent history x interval secondes
key-menu-move = se déplacer dans le menu
key-menu-choose = choisir
key-menu-confirm = valider le bouton ayant le focus (un bouton destructif commence sur Non)
key-menu-cancel = annuler (n aussi) ; Tab ou flèches : changer de bouton
mouse-tab = Clic sur un onglet : l'ouvrir
mouse-row = Clic sur une ligne : la sélectionner
mouse-double = Double-clic sur une ligne : l'ouvrir (Entrée)
mouse-wheel = Molette : se déplacer dans le tableau, faire défiler le panneau ou cette aide
mouse-header = Clic sur un titre de colonne : trier selon celle-ci
mouse-path = Clic sur un élément du chemin du titre : y revenir
mouse-subview = Clic sur une vue du panneau : l'afficher
mouse-border = Glisser la bordure du panneau : le redimensionner
mouse-filter = Clic sur le filtre : y écrire
mouse-search = Clic sur la barre de recherche ou ses flèches : saisir ou parcourir les résultats
mouse-right = Clic droit sur une ligne : menu des actions pour celle-ci
mouse-menu = Clic sur une option d'un menu ou sur Oui / Non : la choisir
mouse-help = Clic en dehors de cette fenêtre ou sur Fermer : la fermer
mouse-toggle = { $key } désactive la souris pour sélectionner du texte (ou Maj + glisser)
mouse-off = souris désactivée ({ $key } l'active)
error-line = erreur : { $message }

error-docker-timeout = Docker n'a pas répondu en { $secs } s
error-connect = connexion au démon Docker
error-list-containers = liste des conteneurs
error-list-images = liste des images
error-list-volumes = liste des volumes
error-list-networks = liste des réseaux
error-read-events = lecture des événements du terminal
error-event-sources = les sources d'événements se sont arrêtées

sub-inspect = Inspection
sub-logs = Journaux
sub-history = Historique
sub-usage = Utilisation
sub-containers = Conteneurs
sub-config = Configuration

detail-empty = Rien n'est sélectionné
detail-loading = Chargement...
detail-none = Rien à afficher
detail-no-logs = Pas encore de lignes de journal
detail-following = suivi
config-none = Aucune étiquette Compose
usage-size = Taille : { $size }
usage-refs =
    { $n ->
        [0] Utilisé par { $n } conteneur
        [one] Utilisé par { $n } conteneur
       *[other] Utilisé par { $n } conteneurs
    }
usage-unavailable = non disponible
usage-unknown = Utilisation non indiquée par le démon
usage-not-in-use = Non utilisé : la taille d'un volume ne peut être lue que lorsqu'un conteneur l'utilise

error-inspect = inspection de l'élément
error-history = lecture de l'historique de l'image
error-usage = lecture de l'utilisation du disque
error-logs = lecture des journaux

sub-stats = Statistiques
sub-processes = Processus
stats-waiting = En attente du premier échantillon...
stats-cpu = CPU { $pct } %
stats-memory = Mémoire { $used }
stats-memory-limit = Mémoire { $used } / { $limit }
stats-network = Réseau  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Disque  lecture { $read }  écriture { $write }
link-connecting = o connexion
link-reconnecting = o reconnexion dans { $secs } s
error-stats = lecture des statistiques
error-stopped = Le conteneur n'a pas de processus car il est arrêté
error-stopped-stats = Le conteneur n'a pas de statistiques car il est arrêté
error-paused = Le conteneur est en pause : il n'a ni processus ni statistiques tant qu'il n'est pas repris
error-gone = L'élément n'existe plus
error-forbidden = Docker a refusé la requête (permission refusée)
error-conflict = L'élément est dans un état qui ne le permet pas
error-top = liste des processus

col-memory = MÉMOIRE

action-shell = Shell (nouveau processus)
action-attach = Attacher (processus principal)
action-start = Démarrer
action-stop = Arrêter
action-restart = Redémarrer
action-pause = Mettre en pause
action-unpause = Reprendre
action-web = Ouvrir dans le navigateur
action-remove = Supprimer
menu-title = Actions : { $name }
columns-menu-title = Colonnes
columns-menu-hint = Entrée afficher/masquer, Gauche/Droite largeur, r réinitialiser
confirm-title = Confirmer
alert-title = Avis
confirm-yes = Entrée : confirmer
confirm-no = Échap : annuler
confirm-container-shell = Ouvrir un shell (un NOUVEAU processus) dans le conteneur { $name } ? Tapez exit pour revenir.
confirm-container-attach = S'attacher à l'entrée et à la sortie du processus principal (PID 1) du conteneur { $name } ? Un service normal n'y écrit rien : un écran vide n'est pas une erreur.
attach-warning = Ctrl-P Ctrl-Q le lâche en le laissant tourner. Ctrl-D ou exit peut arrêter le processus principal (et le conteneur).
attach-header = { $name } - processus principal. Ctrl-P Ctrl-Q pour quitter.
attach-silence = Aucune sortie du processus principal (c'est normal). Ctrl-P Ctrl-Q pour quitter.
attach-no-tty = Ce conteneur n'a pas de TTY : la sortie peut sembler mal formatée.
confirm-container-start = Démarrer le conteneur { $name } ?
confirm-container-stop = Arrêter le conteneur { $name } ?
confirm-container-restart = Redémarrer le conteneur { $name } ?
confirm-container-pause = Mettre en pause le conteneur { $name } ?
confirm-container-unpause = Reprendre le conteneur { $name } ?
confirm-container-remove = Supprimer le conteneur { $name } ? Ses données dans le conteneur sont perdues.
confirm-image-remove = Supprimer l'image { $name } ?
confirm-volume-remove = Supprimer le volume { $name } ? Ses données sont perdues.
confirm-network-remove = Supprimer le réseau { $name } ?
impact-container-privileged = Ce conteneur est PRIVILÉGIÉ : un shell dedans a un accès quasi complet à l'hôte.
impact-none = Rien d'autre n'est affecté.
impact-image-used =
    { $n ->
        [0] Utilisée par { $n } conteneur : { $names }
        [one] Utilisée par { $n } conteneur : { $names }
       *[other] Utilisée par { $n } conteneurs : { $names }
    }
impact-volume-used =
    { $n ->
        [0] Monté par { $n } conteneur : { $names }
        [one] Monté par { $n } conteneur : { $names }
       *[other] Monté par { $n } conteneurs : { $names }
    }
impact-network-used =
    { $n ->
        [0] Connecté à { $n } conteneur : { $names }
        [one] Connecté à { $n } conteneur : { $names }
       *[other] Connecté à { $n } conteneurs : { $names }
    }
impact-container-service = Il appartient au service { $service }, qui peut le redémarrer.

filter-active = filtre : { $text }
filter-editing = filtre : { $text }_
filter-hide-stopped = arrêtés masqués
error-shell = Impossible d'ouvrir un shell dans le conteneur
error-attach = Impossible de s'attacher au conteneur

tools-builder-prune = Cache de build : inutilisé
tools-builder-prune-all = Cache de build : tout
tools-builder-prune-old = Cache de build : plus de 24 heures
tools-image-prune-all = Images sans conteneur
tools-system-prune-all = Tout ce qui est inutilisé (system prune -a)
tools-confirm-builder-prune = Supprimer le cache de build que rien n'utilise ? (docker builder prune)
tools-confirm-builder-prune-all = Supprimer TOUT le cache de build ? Les prochains builds repartent de zéro. (docker builder prune -a)
tools-confirm-builder-prune-old = Supprimer le cache de build de plus de 24 heures ? (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Supprimer toutes les images qu'aucun conteneur n'utilise, avec ou sans tag ? (docker image prune -a)
tools-confirm-system-prune-all = Supprimer TOUS les conteneurs arrêtés, les réseaux inutilisés, les images inutilisées et tout le cache de build ? Les volumes sont conservés. (docker system prune -a)
tools-host-local = Sur : cette machine
tools-host-remote = Sur : { $host }
tools-size = Espace à libérer : au moins { $size }
tools-size-unknown = L'espace à libérer n'est pas connu à l'avance.
tools-armed = CELA NE PEUT PAS ÊTRE ANNULÉ. Appuyez de nouveau sur oui pour l'exécuter.
tools-done = Nettoyage terminé : { $size } libérés
tools-failed = Une partie du nettoyage a échoué : { $errors }

prune-menu-title = Nettoyer
prune-containers = Conteneurs arrêtés
prune-images = Images inutilisées
prune-volumes = Volumes inutilisés
prune-networks = Réseaux inutilisés
prune-confirm-containers =
    { $n ->
        [0] Supprimer { $n } conteneur arrêté ?
        [one] Supprimer { $n } conteneur arrêté ?
       *[other] Supprimer { $n } conteneurs arrêtés ?
    }
prune-confirm-images =
    { $n ->
        [0] Supprimer { $n } image inutilisée ?
        [one] Supprimer { $n } image inutilisée ?
       *[other] Supprimer { $n } images inutilisées ?
    }
prune-confirm-volumes =
    { $n ->
        [0] Supprimer { $n } volume inutilisé ? Ses données sont perdues.
        [one] Supprimer { $n } volume inutilisé ? Ses données sont perdues.
       *[other] Supprimer { $n } volumes inutilisés ? Leurs données sont perdues.
    }
prune-confirm-networks =
    { $n ->
        [0] Supprimer { $n } réseau inutilisé ?
        [one] Supprimer { $n } réseau inutilisé ?
       *[other] Supprimer { $n } réseaux inutilisés ?
    }
prune-more = ... et { $n } de plus
prune-size = Espace à libérer : { $size }
prune-empty-containers = Il n'y a aucun conteneur arrêté à nettoyer.
prune-empty-images = Il n'y a aucune image inutilisée à nettoyer.
prune-empty-volumes = Il n'y a aucun volume inutilisé à nettoyer.
prune-empty-networks = Il n'y a aucun réseau inutilisé à nettoyer.
prune-done =
    { $n ->
        [0] { $n } élément supprimé
        [one] { $n } élément supprimé
       *[other] { $n } éléments supprimés
    }
prune-failed =
    { $n ->
        [0] { $n } élément n'a pas pu être supprimé : { $errors }
        [one] { $n } élément n'a pas pu être supprimé : { $errors }
       *[other] { $n } éléments n'ont pas pu être supprimés : { $errors }
    }

bulk-menu-title = Actions de groupe
bulk-menu-intro = Vous choisirez un groupe ; l'action touche tous ses conteneurs.
bulk-more = ... et { $n } de plus
bulk-group-project = Projet Compose { $name } ({ $n } conteneurs)
bulk-group-service = Service Compose { $name } ({ $n } conteneurs)
bulk-group-visible = Conteneurs visibles ({ $n })
bulk-stop = Arrêter
bulk-restart = Redémarrer
bulk-pause = Mettre en pause
bulk-unpause = Reprendre
bulk-remove = Supprimer les arrêtés
bulk-confirm-stop =
    { $n ->
        [0] Arrêter { $n } conteneur de { $group } ?
        [one] Arrêter { $n } conteneur de { $group } ?
       *[other] Arrêter { $n } conteneurs de { $group } ?
    }
bulk-confirm-restart =
    { $n ->
        [0] Redémarrer { $n } conteneur de { $group } ?
        [one] Redémarrer { $n } conteneur de { $group } ?
       *[other] Redémarrer { $n } conteneurs de { $group } ?
    }
bulk-confirm-pause =
    { $n ->
        [0] Mettre en pause { $n } conteneur de { $group } ?
        [one] Mettre en pause { $n } conteneur de { $group } ?
       *[other] Mettre en pause { $n } conteneurs de { $group } ?
    }
bulk-confirm-unpause =
    { $n ->
        [0] Reprendre { $n } conteneur de { $group } ?
        [one] Reprendre { $n } conteneur de { $group } ?
       *[other] Reprendre { $n } conteneurs de { $group } ?
    }
bulk-confirm-remove =
    { $n ->
        [0] Supprimer { $n } conteneur arrêté de { $group } ?
        [one] Supprimer { $n } conteneur arrêté de { $group } ?
       *[other] Supprimer { $n } conteneurs arrêtés de { $group } ?
    }
bulk-note-none = Il n'y a rien ici sur quoi appliquer des actions de groupe.
bulk-note-nothing = Aucun conteneur du groupe n'est dans un état auquel cette action s'applique.
bulk-done =
    { $n ->
        [0] Fait sur { $n } conteneur
        [one] Fait sur { $n } conteneur
       *[other] Fait sur { $n } conteneurs
    }
bulk-failed =
    { $n ->
        [0] { $n } conteneur en échec : { $errors }
        [one] { $n } conteneur en échec : { $errors }
       *[other] { $n } conteneurs en échec : { $errors }
    }

compose-title = Compose
compose-menu-title = Projet Compose { $project }
compose-up-project = Up : tout le projet
compose-up-service = Up : service { $name }
compose-rebuild = Reconstruire et up : service { $name }
compose-restart = Redémarrer : service { $name }
compose-down = Down : tout le projet
compose-edit = Modifier le fichier Compose
compose-edit-pick-title = Quel fichier Compose ?
compose-confirm-up-project = Démarrer tous les services du projet { $project } ?
compose-confirm-up-service = Démarrer le service du projet { $project } ?
compose-confirm-rebuild = Reconstruire l'image et recréer le service du projet { $project } ?
compose-confirm-restart = Redémarrer le service du projet { $project } ?
compose-confirm-down = Arrêter et supprimer les conteneurs et les réseaux du projet { $project } ? Les volumes et les images sont conservés.
compose-recreate = Recréer : service { $name }
compose-down-volumes = Down et supprimer les volumes : tout le projet
compose-confirm-recreate = Recréer le conteneur du service du projet { $project } (même image, sans reconstruction) ?
compose-confirm-down-volumes = Arrêter et supprimer les conteneurs, les réseaux ET LES VOLUMES du projet { $project } ? Les données des volumes sont perdues définitivement.
compose-volumes = Volumes qui seront supprimés ({ $n }) :
compose-volumes-none = Aucun volume nommé utilisé par le projet n'est connu ; les volumes seulement déclarés dans le fichier Compose sont aussi supprimés.
compose-command = Commande : { $command }
compose-running = en cours
compose-exited = code de sortie { $code }
compose-failed = exécution impossible : { $message }
compose-close = n'importe quelle touche ferme
compose-done = Commande Compose terminée
compose-exit = La commande Compose s'est terminée avec le code de sortie { $code }
compose-note-no-tool = Compose n'est pas disponible : ni `docker compose` ni `docker-compose` n'ont pu être exécutés.
compose-note-no-project = La sélection n'a pas de projet Compose (ou pas de service sur lequel agir).
compose-note-no-directory = Le répertoire du projet n'est pas sur cette machine, donc Compose ne peut pas y être exécuté.
compose-note-needs-files = Le fichier Compose est sur l'autre machine, donc cette action n'est pas disponible avec un démon distant.
compose-note-remote-plugin = Avec un démon distant, seul le plugin `docker compose` peut être utilisé (pas `docker-compose`).
compose-note-no-editor = Aucun éditeur n'est défini : définissez $VISUAL ou $EDITOR.
compose-note-busy = Une commande Compose est encore en cours.
edit-not-editable = Impossible de modifier { $path } : { $why }

web-none = Aucun port TCP publié à ouvrir
web-menu-title = Ouvrir dans le navigateur
error-open-browser = ouverture du navigateur
error-config = Fichier de configuration { $path } invalide
error-config-read = Impossible de lire le fichier de configuration { $path }
config-unknown =
    { $n ->
        [0] Option inconnue ignorée dans la configuration : { $names }
        [one] Option inconnue ignorée dans la configuration : { $names }
       *[other] Options inconnues ignorées dans la configuration : { $names }
    }

custom-confirm = Exécuter la commande personnalisée { $name } ?
custom-attach-note = Elle prend le contrôle du terminal jusqu'à sa fin.
custom-done = Commande personnalisée terminée
custom-exit = La commande personnalisée s'est terminée avec le code de sortie { $code }

cli-help =
    bitacle-node { $version } - une interface terminal pour Docker

    Utilisation : bitacle-node [options]

    Options :
      --config <file>   Lire ce fichier de configuration au lieu de celui par défaut
      --print-config    Afficher la configuration effective et quitter
      --host <name|url> Démon Docker : un nom du fichier hosts, ou une URL (comme DOCKER_HOST)
      --hosts <file>    Fichier hosts des serveurs nommés (par défaut : hosts.toml à côté de la configuration)
      --list-hosts      Lister les serveurs configurés et quitter
      --color [<when>]  Couleurs : auto (par défaut : un terminal sans NO_COLOR ni TERM=dumb), always ou never ; --no-color est never
      --logs-dir <dir>  Répertoire où vont les journaux enregistrés (absolu, sans .. ; remplace [logs] dir)
      --lang <code>     Langue des textes (remplace la configuration et la locale)
      --list-languages  Lister les langues (code, nom propre, état) et quitter
      --status <icon|text>  Comment l'ÉTAT du conteneur est dessiné (remplace [ui] status)
      --theme <name>  Thème de couleurs : dark (par défaut), light, mono, nord, dracula, gruvbox-dark... tous dans le menu Y (remplace [theme] name)
      --theme-<name> <value>  Une couleur du thème, p. ex. --theme-accent cyan (nom, #RRGGBB ou reset) ; --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Secondes entre les lectures des statistiques du tableau (1-3600, 5 par défaut)
      --stats-detail-interval <s>  Secondes entre les lectures des statistiques du détail (1-3600, 5 par défaut)
      --stats-table / --no-stats-table  Surveiller ou non les colonnes de statistiques du tableau
      --hide-stopped / --no-hide-stopped  Démarrer avec les éléments arrêtés masqués ou non
      --show-self / --no-show-self  Afficher ou non le conteneur dans lequel tourne bitacle-node
      --mouse / --no-mouse  Capturer la souris ou non
      --logs-timestamps / --no-logs-timestamps  Les journaux commencent avec des horodatages ou non
      --logs-tail <n>   Lignes de journal demandées en premier (remplace [logs] tail)
      --logs-since <t>  Seulement les journaux plus récents que cela (30s, 10m, 2h, 1d ; remplace [logs] since)
      --logs-timezone <name>  Fuseau horaire des heures des journaux (nom IANA ; défaut : TZ, sinon UTC)
      --logs-timestamp-format <fmt>  Format strftime des heures des journaux (défaut %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Affiche ou masque les lignes stderr des journaux
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  La recherche dans les journaux respecte la casse ou non
      --stats-history <n>  Échantillons conservés pour les graphiques (2-3600)
      --key <action=key>  Réassigner une action, p. ex. --key quit=ctrl+x (répétable)
      --set <key=value>  N'importe quelle option de la configuration, p. ex. --set logs.tail=50 (répétable)
      --save / --no-save  Mémoriser (ou non) les changements faits dans le programme (par défaut : mémoriser)
      --reset-state     Supprimer d'abord le fichier des changements mémorisés
      -h, --help        Afficher cette aide et quitter
      -V, --version     Afficher la version et quitter

    Les statistiques sont demandées un conteneur à la fois, réparties sur l'intervalle.
    L'option d'historique ([stats] history) est un nombre d'échantillons : les sparklines couvrent history x interval.
cli-error-value = Valeur invalide pour { $option } : { $why }
print-state-file = # fichier d'état (changements faits dans le programme) : { $path }
state-corrupt = L'état enregistré { $path } est ignoré : { $message }
state-save-failed = Impossible d'enregistrer l'état : { $message }
origin-default = défaut
origin-file = fichier
origin-saved = enregistré
origin-cli = ligne de commande
cli-error-unknown = Option inconnue : { $option }
cli-error-missing = L'option { $option } nécessite une valeur
cli-error-lang = Langue { $lang } non prise en charge (utilisez l'une de : { $supported })
cli-error-interval = Nombre de secondes invalide : { $value } (utilisez 1-3600 ; décimales permises)

search-count =
    { $total ->
        [0] Aucun résultat
       *[other] { $current }/{ $total }
    }
search-prev = < précédent
search-next = suivant >

action-save-logs = Enregistrer les journaux
save-logs-done = Journaux enregistrés dans { $path }
save-logs-failed = Impossible d'enregistrer les journaux : { $message }
save-logs-none = Ouvrez les journaux (d) pour les enregistrer
save-logs-no-dir = Pas de répertoire de données : définissez HOME ou XDG_DATA_HOME
filter-field-all = tout
filter-field-name = nom
filter-field-image = image
filter-field-status = état
filter-field-ports = ports
key-filter-field = changer le champ du filtre
jump-none = Aucun élément lié ({ $kind }) pour { $name }

help-context-status = Symboles d'état (colonne ÉTAT ; symboles ASCII simples)
status-help-running = en cours (vert)
status-help-unhealthy = en cours mais défaillant (rouge)
status-help-starting = en cours, vérification de santé en démarrage (jaune)
status-help-paused = en pause (jaune)
status-help-restarting = redémarre (jaune)
status-help-created = créé, jamais démarré (gris)
status-help-exited = terminé : gris si le code est 0, rouge avec le code sinon (x 137 | 5 min)
status-help-dead = mort (rouge)
status-unit-second = s
status-unit-minute = min
status-unit-hour = h
status-unit-day = j
status-unit-week = sem
status-unit-month = mois
status-unit-year = an
status-under-second = <1 s
cli-error-status = --status invalide : { $value } (utilisez icon ou text)
cli-error-color = --color invalide : { $value } (utilisez auto, always ou never)

error-host-tls = Cette version de bitacle-node ne peut pas utiliser TLS (https:// ou DOCKER_TLS_VERIFY) pour { $host } : utilisez ssh:// ou un simple tcp:// sur un réseau de confiance.
error-host-scheme = L'hôte Docker { $host } n'est pas pris en charge : utilisez unix://, tcp://, http:// ou ssh://.
error-unreachable = Impossible de joindre le démon Docker : vérifiez l'hôte, le réseau, qu'il est en marche et, pour ssh://, que `ssh` peut se connecter sans rien demander
error-socket-permission = Pas la permission d'utiliser le socket Docker : votre utilisateur n'est probablement pas dans le groupe docker
error-timeout = Le démon Docker n'a pas répondu à temps
help-remote-heading = Démon Docker distant
help-remote-custom = Les commandes personnalisées s'exécutent sur CETTE machine, pas sur la machine distante.
help-remote-compose = Compose : seuls restart et down fonctionnent à distance (les fichiers sont sur l'autre machine, donc pas non plus de « Modifier le fichier Compose »).
custom-remote-note = Elle s'exécute sur cette machine, pas sur le démon distant.
compose-remote-target = Sur le démon distant { $host }

error-hosts = Fichier hosts { $path } invalide
error-hosts-read = Impossible de lire le fichier hosts { $path }
error-host-unknown = Serveur { $name } inconnu. Disponibles : { $available }
hosts-unknown = Clé inconnue ignorée dans le fichier hosts : { $key }
hosts-permissions = Permissions trop ouvertes sur { $path } (mode { $mode })
print-hosts-file = # fichier hosts : { $path }
print-host = # hôte : { $name } { $url }

key-settings = modifier serveurs / paramètres
key-theme = thème de couleurs
key-hosts = se connecter à un autre serveur
key-menu = menu
settings-menu-title = Modifier
settings-edit-hosts = Modifier les serveurs (hosts.toml)
settings-edit-config = Modifier la configuration (config.toml)
settings-language = Langue
settings-theme = Thème
language-menu-title = Langue
theme-menu-title = Thème de couleurs
hosts-menu-title = Serveurs
main-menu-title = Menu
language-saved = Langue enregistrée ; elle change après le redémarrage de bitacle-node.
settings-invalid-title = Le fichier n'est pas valide
settings-edit-again = Modifier à nouveau
settings-discard = Abandonner mes modifications
settings-hosts-applied = Serveurs rechargés : { $n ->
    [0] { $n } serveur
    [one] { $n } serveur
   *[other] { $n } serveurs
}.
settings-hosts-restart = Le serveur utilisé a changé : redémarrez bitacle-node pour vous y connecter.
settings-config-applied = Configuration rechargée.
settings-config-restart = Rechargement effectué ; la langue ne change qu'après le redémarrage de bitacle-node.
settings-failed = Impossible d'ouvrir l'éditeur : { $message }
template-hosts =
    # Serveurs Docker nommés : utilisez-les avec --host NAME.
    # Ce fichier est privé (mode 600). Ne mettez jamais de mot de passe dans une URL.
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
    # Configuration de bitacle-node. Chaque ligne est facultative ; une valeur ici est remplacée par la ligne de commande.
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
settings-no-path = Il n'y a pas d'emplacement pour ce fichier : définissez $HOME ou $XDG_CONFIG_HOME.

# Menu d'un élément (clavier x, clic droit)
action-compose = Compose...
action-bulk = Actions de groupe...
action-tools = Outils...
action-jump = Afficher les éléments liés : { $kind }
action-copy-id = Copier l'ID
action-copy-name = Copier le nom
action-copy-image = Copier l'image (repo:tag)
action-filter-by = Filtrer par { $value }
menu-empty = Aucune action pour cet élément
copied = Copié dans le presse-papiers (nécessite la prise en charge d'OSC 52 par le terminal)

action-alias = Modifier l'étiquette
alias-editing = Étiquette : { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = changer l'étiquette de l'élément
key-columns = afficher, masquer et redimensionner les colonnes
enter-no-containers = Aucun conteneur n'utilise cet élément
enter-no-volumes = Ce conteneur n'a pas de volumes

help-state-on = activé
help-state-off = désactivé
key-settings-where = Paramètres : la touche de modification ci-dessus ({ $key }) ouvre la configuration et les serveurs ; les touches peuvent y être réassignées.
history-size = TAILLE
history-command = COMMANDE
sub-project-logs = Journaux du projet
processes-container = CONTENEUR
key-stderr = afficher/masquer les lignes stderr
key-search-case = recherche : respecter la casse oui/non
key-scroll-horizontal = défiler horizontalement
logs-format-invalid = Format d'horodatage invalide { $format } ; le format par défaut est utilisé
