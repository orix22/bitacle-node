# Κείμενα του bitacle-node, ελληνικά.

tab-images = Εικόνες
tab-services = Υπηρεσίες
tab-containers = Κοντέινερ
tab-volumes = Τόμοι
tab-networks = Δίκτυα

col-tags = ΕΤΙΚΕΤΕΣ
col-size = ΜΕΓΕΘΟΣ
col-used-by = ΧΡΗΣΙΜΟΠΟΙΕΙΤΑΙ ΑΠΟ
col-project = ΕΡΓΟ
col-service = ΥΠΗΡΕΣΙΑ
col-running = ΕΚΤΕΛΟΥΝΤΑΙ
col-name = ΟΝΟΜΑ
col-image = ΕΙΚΟΝΑ
col-status = ΚΑΤΑΣΤΑΣΗ
col-ports = ΘΥΡΕΣ
col-driver = ΟΔΗΓΟΣ
col-scope = ΕΥΡΟΣ
col-containers = ΚΟΝΤΕΪΝΕΡ

title-running =
    { $n ->
        [one] { $n } κοντέινερ σε εκτέλεση
       *[other] { $n } κοντέινερ σε εκτέλεση
    }
host-local = τοπικός

help-title = Βοήθεια
help-close = Κλείσιμο
button-accept = Εφαρμογή
button-cancel = Άκυρο
help-context-global = Γενικά
help-context-tables = Πίνακες
help-context-detail = Πάνελ λεπτομερειών και logs
help-context-menus = Μενού και επιβεβαιώσεις
help-context-mouse = Ποντίκι
key-help = βοήθεια
key-quit = έξοδος
key-quit-ctrl = έξοδος (και κατά την πληκτρολόγηση ή σε αναδυόμενο παράθυρο)
key-tabs = καρτέλες
key-tab-step = προηγούμενη / επόμενη καρτέλα
key-back = πίσω
key-actions = ενέργειες
key-bulk = ομαδικές ενέργειες
key-bulk-example = Ομαδικές ενέργειες ({ $key }): μία ενέργεια σε μια ολόκληρη ομάδα κοντέινερ, π.χ. διακοπή όλων των κοντέινερ του έργου X.
key-compose = compose
key-rebuild = επαναδημιουργία
key-prune = εργαλεία εκκαθάρισης
key-shell = shell (νέα διεργασία)
key-web = web
key-attach = σύνδεση (κύρια διεργασία)
key-timestamps = χρονοσφραγίδες
key-mouse = ποντίκι
key-redraw = επανασχεδίαση οθόνης
key-move = μετακίνηση
key-move-fast = γρήγορη κίνηση (10 γραμμές)
key-first-last = πρώτη / τελευταία γραμμή
key-follow = παρακολούθηση
key-jump-images = σχετικές εικόνες
key-jump-services = σχετικές υπηρεσίες
key-jump-containers = σχετικά κοντέινερ
key-jump-volumes = σχετικοί τόμοι
key-jump-networks = σχετικά δίκτυα
key-sort = ταξινόμηση
key-unsort = κατάργηση ταξινόμησης
key-filter = φίλτρο
key-hide-stopped = απόκρυψη σταματημένων
key-clear-filter = αφαίρεση φίλτρου
key-view = προβολή
key-subview = προηγούμενη / επόμενη υποπροβολή
key-subview-direct = υποπροβολή με αριθμό
key-subview-to = υποπροβολή: { $prev } > { $next }
key-focus = εστίαση
key-leave-focus = έξοδος από την εστίαση
key-size = μέγεθος πάνελ
key-hide-panel = απόκρυψη πάνελ
key-scroll = κύλιση
key-top-bottom = αρχή / τέλος (με εστίαση)
key-search = αναζήτηση στα logs (με εστίαση)
key-next-match = επόμενο/προηγούμενο αποτέλεσμα
key-save-logs = αποθήκευση logs
key-save-logs-note = Η αποθήκευση γράφει τις γραμμές που κρατά το πάνελ (όχι ολόκληρο το ιστορικό) σε νέο αρχείο στο ~/.local/share/bitacle-node/logs (ή [logs] dir); τίποτα δεν αντικαθίσταται ποτέ
key-stats-note = Τα στατιστικά διαβάζονται κάθε interval δευτερόλεπτα (stats interval και detail_interval, 5 από προεπιλογή); τα sparklines κρατούν history δείγματα, άρα καλύπτουν history x interval δευτερόλεπτα
key-menu-move = μετακίνηση στο μενού
key-menu-choose = επιλογή
key-menu-confirm = επιβεβαίωση του επιλεγμένου κουμπιού (το καταστροφικό ξεκινά στο Όχι)
key-menu-cancel = ακύρωση (και n); Tab ή βέλη: αλλαγή κουμπιού
mouse-tab = Κλικ σε καρτέλα: την ανοίγει
mouse-row = Κλικ σε γραμμή: την επιλέγει
mouse-double = Διπλό κλικ σε γραμμή: την ακολουθεί (Enter)
mouse-wheel = Τροχός: μετακίνηση στον πίνακα, κύλιση του πάνελ ή αυτής της βοήθειας
mouse-header = Κλικ στον τίτλο στήλης: ταξινόμηση κατά αυτήν
mouse-path = Κλικ σε τμήμα της διαδρομής του τίτλου: επιστροφή σε αυτό
mouse-subview = Κλικ σε προβολή του πάνελ: την εμφανίζει
mouse-border = Σύρσιμο του ορίου του πάνελ: αλλάζει το μέγεθός του
mouse-filter = Κλικ στο φίλτρο: πληκτρολογείτε σε αυτό
mouse-search = Κλικ στη γραμμή αναζήτησης ή στα βέλη της: πληκτρολόγηση ή μετάβαση μεταξύ αποτελεσμάτων
mouse-right = Δεξί κλικ σε γραμμή: μενού ενεργειών γι' αυτήν
mouse-menu = Κλικ σε επιλογή μενού ή Ναι / Όχι: την επιλέγει
mouse-help = Κλικ έξω από αυτό το παράθυρο ή στο Κλείσιμο: το κλείνει
mouse-toggle = το { $key } απενεργοποιεί το ποντίκι για επιλογή κειμένου (ή Shift + σύρσιμο)
mouse-off = ποντίκι ανενεργό (το { $key } το ενεργοποιεί)
error-line = σφάλμα: { $message }

error-docker-timeout = Το Docker δεν απάντησε σε { $secs } s
error-connect = σύνδεση με τον δαίμονα του Docker
error-list-containers = λίστα κοντέινερ
error-list-images = λίστα εικόνων
error-list-volumes = λίστα τόμων
error-list-networks = λίστα δικτύων
error-read-events = ανάγνωση συμβάντων του τερματικού
error-event-sources = οι πηγές συμβάντων σταμάτησαν

sub-inspect = Επιθεώρηση
sub-logs = Logs
sub-history = Ιστορικό
sub-usage = Χρήση
sub-containers = Κοντέινερ
sub-config = Ρυθμίσεις

detail-empty = Δεν έχει επιλεγεί τίποτα
detail-loading = Φόρτωση...
detail-none = Δεν υπάρχει τίποτα για εμφάνιση
detail-no-logs = Δεν υπάρχουν ακόμη γραμμές log
detail-following = παρακολούθηση
config-none = Χωρίς ετικέτες Compose
usage-size = Μέγεθος: { $size }
usage-refs =
    { $n ->
        [one] Χρησιμοποιείται από { $n } κοντέινερ
       *[other] Χρησιμοποιείται από { $n } κοντέινερ
    }
usage-unavailable = μη διαθέσιμο
usage-unknown = Ο δαίμονας δεν αναφέρει τη χρήση
usage-not-in-use = Δεν χρησιμοποιείται: το μέγεθος ενός τόμου διαβάζεται μόνο όσο τον χρησιμοποιεί κάποιο κοντέινερ

error-inspect = επιθεώρηση του στοιχείου
error-history = ανάγνωση του ιστορικού της εικόνας
error-usage = ανάγνωση της χρήσης του δίσκου
error-logs = ανάγνωση των logs

sub-stats = Στατιστικά
sub-processes = Διεργασίες
stats-waiting = Αναμονή για το πρώτο δείγμα...
stats-cpu = CPU { $pct } %
stats-memory = Μνήμη { $used }
stats-memory-limit = Μνήμη { $used } / { $limit }
stats-network = Δίκτυο  v { $rx }  ^ { $tx }
stats-per-second = { $size }/s
stats-disk = Δίσκος  ανάγνωση { $read }  εγγραφή { $write }
link-connecting = o σύνδεση
link-reconnecting = o επανασύνδεση σε { $secs } s
error-stats = ανάγνωση των στατιστικών
error-stopped = Το κοντέινερ δεν έχει διεργασίες επειδή είναι σταματημένο
error-stopped-stats = Το κοντέινερ δεν έχει στατιστικά επειδή είναι σταματημένο
error-paused = Το κοντέινερ είναι σε παύση: δεν έχει διεργασίες ούτε στατιστικά μέχρι να συνεχιστεί
error-gone = Το στοιχείο δεν υπάρχει πια
error-forbidden = Το Docker απέρριψε το αίτημα (άρνηση πρόσβασης)
error-conflict = Το στοιχείο βρίσκεται σε κατάσταση που δεν το επιτρέπει
error-top = λίστα διεργασιών

col-memory = ΜΝΗΜΗ

action-shell = Shell (νέα διεργασία)
action-attach = Σύνδεση (κύρια διεργασία)
action-start = Εκκίνηση
action-stop = Διακοπή
action-restart = Επανεκκίνηση
action-pause = Παύση
action-unpause = Συνέχιση
action-web = Άνοιγμα στο πρόγραμμα περιήγησης
action-remove = Αφαίρεση
menu-title = Ενέργειες: { $name }
columns-menu-title = Στήλες
columns-menu-hint = Enter εμφάνιση/απόκρυψη, Αριστερά/Δεξιά πλάτος, r επαναφορά
confirm-title = Επιβεβαίωση
alert-title = Ειδοποίηση
confirm-yes = Enter: επιβεβαίωση
confirm-no = Esc: ακύρωση
confirm-container-shell = Άνοιγμα shell (ΝΕΑ διεργασία) στο κοντέινερ { $name }; Πληκτρολογήστε exit για να επιστρέψετε.
confirm-container-attach = Σύνδεση στην είσοδο και την έξοδο της κύριας διεργασίας (PID 1) του κοντέινερ { $name }; Μια κανονική υπηρεσία δεν γράφει τίποτα εκεί: μια κενή οθόνη δεν είναι σφάλμα.
attach-warning = Το Ctrl-P Ctrl-Q το αποδεσμεύει και το αφήνει να τρέχει. Το Ctrl-D ή το exit μπορεί να σταματήσει την κύρια διεργασία (και το κοντέινερ).
attach-header = { $name } - κύρια διεργασία. Ctrl-P Ctrl-Q για έξοδο.
attach-silence = Καμία έξοδος από την κύρια διεργασία (είναι φυσιολογικό). Ctrl-P Ctrl-Q για έξοδο.
attach-no-tty = Αυτό το κοντέινερ δεν έχει TTY: η έξοδος μπορεί να φαίνεται αμορφοποίητη.
confirm-container-start = Εκκίνηση του κοντέινερ { $name };
confirm-container-stop = Διακοπή του κοντέινερ { $name };
confirm-container-restart = Επανεκκίνηση του κοντέινερ { $name };
confirm-container-pause = Παύση του κοντέινερ { $name };
confirm-container-unpause = Συνέχιση του κοντέινερ { $name };
confirm-container-remove = Αφαίρεση του κοντέινερ { $name }; Τα δεδομένα του μέσα στο κοντέινερ χάνονται.
confirm-image-remove = Αφαίρεση της εικόνας { $name };
confirm-volume-remove = Αφαίρεση του τόμου { $name }; Τα δεδομένα του χάνονται.
confirm-network-remove = Αφαίρεση του δικτύου { $name };
impact-container-privileged = Αυτό το κοντέινερ είναι ΠΡΟΝΟΜΙΟΥΧΟ: ένα shell σε αυτό έχει σχεδόν πλήρη πρόσβαση στον κεντρικό υπολογιστή.
impact-none = Τίποτε άλλο δεν επηρεάζεται.
impact-image-used =
    { $n ->
        [one] Χρησιμοποιείται από { $n } κοντέινερ: { $names }
       *[other] Χρησιμοποιείται από { $n } κοντέινερ: { $names }
    }
impact-volume-used =
    { $n ->
        [one] Προσαρτημένος από { $n } κοντέινερ: { $names }
       *[other] Προσαρτημένος από { $n } κοντέινερ: { $names }
    }
impact-network-used =
    { $n ->
        [one] Συνδεδεμένο με { $n } κοντέινερ: { $names }
       *[other] Συνδεδεμένο με { $n } κοντέινερ: { $names }
    }
impact-container-service = Ανήκει στην υπηρεσία { $service }, η οποία μπορεί να το ξεκινήσει ξανά.

filter-active = φίλτρο: { $text }
filter-editing = φίλτρο: { $text }_
filter-hide-stopped = τα σταματημένα κρύβονται
error-shell = Δεν ήταν δυνατό το άνοιγμα shell στο κοντέινερ
error-attach = Δεν ήταν δυνατή η σύνδεση με το κοντέινερ

tools-builder-prune = Cache δημιουργίας: αχρησιμοποίητη
tools-builder-prune-all = Cache δημιουργίας: ολόκληρη
tools-builder-prune-old = Cache δημιουργίας: παλαιότερη από 24 ώρες
tools-image-prune-all = Εικόνες χωρίς κοντέινερ
tools-system-prune-all = Όλα τα αχρησιμοποίητα (system prune -a)
tools-confirm-builder-prune = Αφαίρεση του cache δημιουργίας που δεν χρησιμοποιεί κανείς; (docker builder prune)
tools-confirm-builder-prune-all = Αφαίρεση ΟΛΟΚΛΗΡΟΥ του cache δημιουργίας; Οι επόμενες δημιουργίες ξεκινούν από το μηδέν. (docker builder prune -a)
tools-confirm-builder-prune-old = Αφαίρεση του cache δημιουργίας που είναι παλαιότερο από 24 ώρες; (docker builder prune --filter until=24h)
tools-confirm-image-prune-all = Αφαίρεση όλων των εικόνων που δεν χρησιμοποιεί κανένα κοντέινερ, με ετικέτα ή χωρίς; (docker image prune -a)
tools-confirm-system-prune-all = Αφαίρεση ΟΛΩΝ των σταματημένων κοντέινερ, των αχρησιμοποίητων δικτύων, των αχρησιμοποίητων εικόνων και ολόκληρου του cache δημιουργίας; Οι τόμοι διατηρούνται. (docker system prune -a)
tools-host-local = Σε: αυτό το μηχάνημα
tools-host-remote = Σε: { $host }
tools-size = Χώρος προς απελευθέρωση: τουλάχιστον { $size }
tools-size-unknown = Ο χώρος προς απελευθέρωση δεν είναι γνωστός εκ των προτέρων.
tools-armed = ΑΥΤΟ ΔΕΝ ΑΝΑΙΡΕΙΤΑΙ. Πατήστε ναι ξανά για να εκτελεστεί.
tools-done = Η εκκαθάριση ολοκληρώθηκε: απελευθερώθηκαν { $size }
tools-failed = Μέρος της εκκαθάρισης απέτυχε: { $errors }

prune-menu-title = Εκκαθάριση
prune-containers = Σταματημένα κοντέινερ
prune-images = Αχρησιμοποίητες εικόνες
prune-volumes = Αχρησιμοποίητοι τόμοι
prune-networks = Αχρησιμοποίητα δίκτυα
prune-confirm-containers =
    { $n ->
        [one] Αφαίρεση { $n } σταματημένου κοντέινερ;
       *[other] Αφαίρεση { $n } σταματημένων κοντέινερ;
    }
prune-confirm-images =
    { $n ->
        [one] Αφαίρεση { $n } αχρησιμοποίητης εικόνας;
       *[other] Αφαίρεση { $n } αχρησιμοποίητων εικόνων;
    }
prune-confirm-volumes =
    { $n ->
        [one] Αφαίρεση { $n } αχρησιμοποίητου τόμου; Τα δεδομένα του χάνονται.
       *[other] Αφαίρεση { $n } αχρησιμοποίητων τόμων; Τα δεδομένα τους χάνονται.
    }
prune-confirm-networks =
    { $n ->
        [one] Αφαίρεση { $n } αχρησιμοποίητου δικτύου;
       *[other] Αφαίρεση { $n } αχρησιμοποίητων δικτύων;
    }
prune-more = ... και άλλα { $n }
prune-size = Χώρος προς απελευθέρωση: { $size }
prune-empty-containers = Δεν υπάρχουν σταματημένα κοντέινερ για εκκαθάριση.
prune-empty-images = Δεν υπάρχουν αχρησιμοποίητες εικόνες για εκκαθάριση.
prune-empty-volumes = Δεν υπάρχουν αχρησιμοποίητοι τόμοι για εκκαθάριση.
prune-empty-networks = Δεν υπάρχουν αχρησιμοποίητα δίκτυα για εκκαθάριση.
prune-done =
    { $n ->
        [one] Αφαιρέθηκε { $n } στοιχείο
       *[other] Αφαιρέθηκαν { $n } στοιχεία
    }
prune-failed =
    { $n ->
        [one] { $n } στοιχείο δεν ήταν δυνατό να αφαιρεθεί: { $errors }
       *[other] { $n } στοιχεία δεν ήταν δυνατό να αφαιρεθούν: { $errors }
    }

bulk-menu-title = Ομαδικές ενέργειες
bulk-menu-intro = Θα επιλέξετε μια ομάδα· η ενέργεια επηρεάζει όλα τα κοντέινερ της.
bulk-more = ... και άλλα { $n }
bulk-group-project = Έργο Compose { $name } ({ $n } κοντέινερ)
bulk-group-service = Υπηρεσία Compose { $name } ({ $n } κοντέινερ)
bulk-group-visible = Ορατά κοντέινερ ({ $n })
bulk-stop = Διακοπή
bulk-restart = Επανεκκίνηση
bulk-pause = Παύση
bulk-unpause = Συνέχιση
bulk-remove = Αφαίρεση των σταματημένων
bulk-confirm-stop =
    { $n ->
        [one] Διακοπή { $n } κοντέινερ από { $group };
       *[other] Διακοπή { $n } κοντέινερ από { $group };
    }
bulk-confirm-restart =
    { $n ->
        [one] Επανεκκίνηση { $n } κοντέινερ από { $group };
       *[other] Επανεκκίνηση { $n } κοντέινερ από { $group };
    }
bulk-confirm-pause =
    { $n ->
        [one] Παύση { $n } κοντέινερ από { $group };
       *[other] Παύση { $n } κοντέινερ από { $group };
    }
bulk-confirm-unpause =
    { $n ->
        [one] Συνέχιση { $n } κοντέινερ από { $group };
       *[other] Συνέχιση { $n } κοντέινερ από { $group };
    }
bulk-confirm-remove =
    { $n ->
        [one] Αφαίρεση { $n } σταματημένου κοντέινερ από { $group };
       *[other] Αφαίρεση { $n } σταματημένων κοντέινερ από { $group };
    }
bulk-note-none = Εδώ δεν υπάρχει τίποτα στο οποίο να εφαρμοστούν ομαδικές ενέργειες.
bulk-note-nothing = Κανένα κοντέινερ της ομάδας δεν βρίσκεται σε κατάσταση στην οποία εφαρμόζεται αυτή η ενέργεια.
bulk-done =
    { $n ->
        [one] Ολοκληρώθηκε σε { $n } κοντέινερ
       *[other] Ολοκληρώθηκε σε { $n } κοντέινερ
    }
bulk-failed =
    { $n ->
        [one] { $n } κοντέινερ απέτυχε: { $errors }
       *[other] { $n } κοντέινερ απέτυχαν: { $errors }
    }

compose-title = Compose
compose-menu-title = Έργο Compose { $project }
compose-up-project = Up: ολόκληρο το έργο
compose-up-service = Up: υπηρεσία { $name }
compose-rebuild = Επαναδημιουργία και up: υπηρεσία { $name }
compose-restart = Επανεκκίνηση: υπηρεσία { $name }
compose-down = Down: ολόκληρο το έργο
compose-edit = Επεξεργασία του αρχείου Compose
compose-edit-pick-title = Ποιο αρχείο Compose;
compose-confirm-up-project = Εκκίνηση κάθε υπηρεσίας του έργου { $project };
compose-confirm-up-service = Εκκίνηση της υπηρεσίας του έργου { $project };
compose-confirm-rebuild = Επαναδημιουργία της εικόνας και αναδημιουργία της υπηρεσίας του έργου { $project };
compose-confirm-restart = Επανεκκίνηση της υπηρεσίας του έργου { $project };
compose-confirm-down = Διακοπή και αφαίρεση των κοντέινερ και των δικτύων του έργου { $project }; Οι τόμοι και οι εικόνες διατηρούνται.
compose-recreate = Επαναδημιουργία: υπηρεσία { $name }
compose-down-volumes = Down και διαγραφή των τόμων: ολόκληρο το έργο
compose-confirm-recreate = Να δημιουργηθεί ξανά το κοντέινερ της υπηρεσίας του έργου { $project } (ίδια εικόνα, χωρίς ανακατασκευή);
compose-confirm-down-volumes = Να σταματήσουν και να αφαιρεθούν τα κοντέινερ, τα δίκτυα ΚΑΙ ΟΙ ΤΟΜΟΙ του έργου { $project }; Τα δεδομένα των τόμων χάνονται για πάντα.
compose-volumes = Τόμοι που θα διαγραφούν ({ $n }):
compose-volumes-none = Δεν είναι γνωστός κανένας ονομασμένος τόμος σε χρήση από το έργο· διαγράφονται και οι τόμοι που δηλώνονται μόνο στο αρχείο Compose.
compose-command = Εντολή: { $command }
compose-running = εκτελείται
compose-exited = κωδικός εξόδου { $code }
compose-failed = δεν ήταν δυνατή η εκτέλεση: { $message }
compose-close = οποιοδήποτε πλήκτρο κλείνει
compose-done = Η εντολή Compose ολοκληρώθηκε
compose-exit = Η εντολή Compose τερματίστηκε με κωδικό εξόδου { $code }
compose-note-no-tool = Το Compose δεν είναι διαθέσιμο: ούτε το `docker compose` ούτε το `docker-compose` μπόρεσε να εκτελεστεί.
compose-note-no-project = Η επιλογή δεν έχει έργο Compose (ή υπηρεσία στην οποία να ενεργήσει).
compose-note-no-directory = Ο κατάλογος του έργου δεν βρίσκεται σε αυτό το μηχάνημα, οπότε δεν μπορεί να εκτελεστεί το Compose για αυτό.
compose-note-needs-files = Το αρχείο Compose βρίσκεται στο άλλο μηχάνημα, οπότε αυτή η ενέργεια δεν είναι διαθέσιμη με απομακρυσμένο δαίμονα.
compose-note-remote-plugin = Με απομακρυσμένο δαίμονα μπορεί να χρησιμοποιηθεί μόνο το πρόσθετο `docker compose` (όχι το `docker-compose`).
compose-note-no-editor = Δεν έχει οριστεί πρόγραμμα επεξεργασίας: ορίστε το $VISUAL ή το $EDITOR.
compose-note-busy = Μια εντολή Compose εκτελείται ακόμη.
edit-not-editable = Δεν είναι δυνατή η επεξεργασία του { $path }: { $why }

web-none = Δεν υπάρχει δημοσιευμένη θύρα TCP για άνοιγμα
web-menu-title = Άνοιγμα στο πρόγραμμα περιήγησης
error-open-browser = άνοιγμα του προγράμματος περιήγησης
error-config = Μη έγκυρο αρχείο ρυθμίσεων { $path }
error-config-read = Δεν είναι δυνατή η ανάγνωση του αρχείου ρυθμίσεων { $path }
config-unknown =
    { $n ->
        [one] Άγνωστη επιλογή αγνοήθηκε στις ρυθμίσεις: { $names }
       *[other] Άγνωστες επιλογές αγνοήθηκαν στις ρυθμίσεις: { $names }
    }

custom-confirm = Εκτέλεση της προσαρμοσμένης εντολής { $name };
custom-attach-note = Αναλαμβάνει το τερματικό μέχρι να τελειώσει.
custom-done = Η προσαρμοσμένη εντολή ολοκληρώθηκε
custom-exit = Η προσαρμοσμένη εντολή τερματίστηκε με κωδικό εξόδου { $code }

cli-help =
    bitacle-node { $version } - μια διεπαφή τερματικού για το Docker

    Χρήση: bitacle-node [επιλογές]

    Επιλογές:
      --config <file>   Ανάγνωση αυτού του αρχείου ρυθμίσεων αντί του προεπιλεγμένου
      --print-config    Εκτύπωση των ισχυουσών ρυθμίσεων και έξοδος
      --host <name|url> Δαίμονας Docker: όνομα από το αρχείο διακομιστών ή URL (όπως το DOCKER_HOST)
      --hosts <file>    Αρχείο με ονομασμένους διακομιστές (προεπιλογή: hosts.toml δίπλα στις ρυθμίσεις)
      --list-hosts      Εμφάνιση των ρυθμισμένων διακομιστών και έξοδος
      --color [<when>]  Χρώματα: auto (προεπιλογή: τερματικό χωρίς NO_COLOR ή TERM=dumb), always ή never; το --no-color είναι never
      --logs-dir <dir>  Κατάλογος για τα αποθηκευμένα logs (απόλυτος, χωρίς ..; υπερισχύει του [logs] dir)
      --lang <code>     Γλώσσα των κειμένων (υπερισχύει των ρυθμίσεων και του locale)
      --list-languages  Εμφάνιση των γλωσσών (κωδικός, δικό τους όνομα, κατάσταση) και έξοδος
      --status <icon|text>  Πώς σχεδιάζεται η ΚΑΤΑΣΤΑΣΗ του κοντέινερ (υπερισχύει του [ui] status)
      --theme <name>  Θέμα χρωμάτων: dark (προεπιλογή), light, mono, nord, dracula, gruvbox-dark... όλα στο μενού Y (υπερισχύει του [theme] name)
      --theme-<name> <value>  Ένα χρώμα του θέματος, π.χ. --theme-accent cyan (όνομα, #RRGGBB ή reset)· --theme-border-type rounded|plain|double|thick
      --stats-interval <s>  Δευτερόλεπτα μεταξύ των αναγνώσεων στατιστικών του πίνακα (1-3600, προεπιλογή 5)
      --stats-detail-interval <s>  Δευτερόλεπτα μεταξύ των αναγνώσεων στατιστικών λεπτομερειών (1-3600, προεπιλογή 5)
      --stats-table / --no-stats-table  Παρακολούθηση των στηλών στατιστικών του πίνακα ή όχι
      --hide-stopped / --no-hide-stopped  Έναρξη με κρυμμένα τα σταματημένα στοιχεία ή όχι
      --show-self / --no-show-self  Εμφάνιση ή όχι του κοντέινερ στο οποίο τρέχει το bitacle-node
      --mouse / --no-mouse  Καταγραφή του ποντικιού ή όχι
      --logs-timestamps / --no-logs-timestamps  Τα logs ξεκινούν με χρονοσφραγίδες ή όχι
      --logs-tail <n>   Γραμμές log που ζητούνται πρώτες (υπερισχύει του [logs] tail)
      --logs-since <t>  Μόνο logs νεότερα από αυτό (30s, 10m, 2h, 1d; υπερισχύει του [logs] since)
      --logs-timezone <name>  Ζώνη ώρας των ωρών των αρχείων καταγραφής (όνομα IANA· προεπιλογή: TZ, αλλιώς UTC)
      --logs-timestamp-format <fmt>  Μορφή strftime των ωρών των αρχείων καταγραφής (προεπιλογή %Y-%m-%d %H:%M:%S)
      --logs-stderr / --no-logs-stderr  Εμφανίζει ή κρύβει τις γραμμές stderr των αρχείων καταγραφής
      --logs-search-case-sensitive / --no-logs-search-case-sensitive  Η αναζήτηση στα αρχεία καταγραφής διακρίνει πεζά/κεφαλαία ή όχι
      --stats-history <n>  Δείγματα που διατηρούνται για τα γραφήματα (2-3600)
      --key <action=key>  Αλλαγή πλήκτρου μιας ενέργειας, π.χ. --key quit=ctrl+x (επαναλαμβανόμενο)
      --set <key=value>  Οποιαδήποτε επιλογή των ρυθμίσεων, π.χ. --set logs.tail=50 (επαναλαμβανόμενο)
      --save / --no-save  Να θυμάται (ή όχι) τις αλλαγές που γίνονται μέσα στο πρόγραμμα (προεπιλογή: να θυμάται)
      --reset-state     Πρώτα διαγραφή του αρχείου με τις αποθηκευμένες αλλαγές
      -h, --help        Εμφάνιση αυτής της βοήθειας και έξοδος
      -V, --version     Εμφάνιση της έκδοσης και έξοδος

    Τα στατιστικά ζητούνται για ένα κοντέινερ τη φορά, κατανεμημένα στο διάστημα.
    Η επιλογή history ([stats] history) είναι ένας αριθμός δειγμάτων: τα γραφήματα καλύπτουν history x interval.
cli-error-value = Μη έγκυρη τιμή για { $option }: { $why }
print-state-file = # αρχείο κατάστασης (αλλαγές που έγιναν μέσα στο πρόγραμμα): { $path }
state-corrupt = Αγνοείται η αποθηκευμένη κατάσταση { $path }: { $message }
state-save-failed = Δεν ήταν δυνατή η αποθήκευση της κατάστασης: { $message }
origin-default = προεπιλογή
origin-file = αρχείο
origin-saved = αποθηκευμένο
origin-cli = γραμμή εντολών
cli-error-unknown = Άγνωστη επιλογή: { $option }
cli-error-missing = Η επιλογή { $option } χρειάζεται τιμή
cli-error-lang = Μη υποστηριζόμενη γλώσσα { $lang } (χρησιμοποιήστε μία από: { $supported })
cli-error-interval = Μη έγκυρος αριθμός δευτερολέπτων: { $value } (χρησιμοποιήστε 1-3600· επιτρέπονται δεκαδικά)

search-count =
    { $total ->
        [0] Κανένα αποτέλεσμα
       *[other] { $current }/{ $total }
    }
search-prev = < προηγούμενο
search-next = επόμενο >

action-save-logs = Αποθήκευση logs
save-logs-done = Τα logs αποθηκεύτηκαν στο { $path }
save-logs-failed = Δεν ήταν δυνατή η αποθήκευση των logs: { $message }
save-logs-none = Ανοίξτε τα logs (d) για να τα αποθηκεύσετε
save-logs-no-dir = Δεν υπάρχει κατάλογος δεδομένων: ορίστε το HOME ή το XDG_DATA_HOME
filter-field-all = όλα
filter-field-name = όνομα
filter-field-image = εικόνα
filter-field-status = κατάσταση
filter-field-ports = θύρες
key-filter-field = αλλαγή πεδίου φίλτρου
jump-none = Δεν υπάρχει σχετικό στοιχείο ({ $kind }) για το { $name }

help-context-status = Σύμβολα κατάστασης (στήλη ΚΑΤΑΣΤΑΣΗ· απλά σύμβολα ASCII)
status-help-running = εκτελείται (πράσινο)
status-help-unhealthy = εκτελείται αλλά μη υγιές (κόκκινο)
status-help-starting = εκτελείται, ο έλεγχος υγείας ξεκινά (κίτρινο)
status-help-paused = σε παύση (κίτρινο)
status-help-restarting = γίνεται επανεκκίνηση (κίτρινο)
status-help-created = δημιουργήθηκε, δεν ξεκίνησε ποτέ (γκρι)
status-help-exited = τερματίστηκε: γκρι αν ο κωδικός είναι 0, αλλιώς κόκκινο με τον κωδικό (x 137 | 5 min)
status-help-dead = νεκρό (κόκκινο)
status-unit-second = δ
status-unit-minute = λ
status-unit-hour = ώ
status-unit-day = ημ
status-unit-week = εβδ
status-unit-month = μ
status-unit-year = ε
status-under-second = <1 δ
cli-error-status = Μη έγκυρο --status: { $value } (χρησιμοποιήστε icon ή text)
cli-error-color = Μη έγκυρο --color: { $value } (χρησιμοποιήστε auto, always ή never)

error-host-tls = Αυτή η έκδοση του bitacle-node δεν μπορεί να χρησιμοποιήσει TLS (https:// ή DOCKER_TLS_VERIFY) για το { $host }: χρησιμοποιήστε ssh:// ή απλό tcp:// σε αξιόπιστο δίκτυο.
error-host-scheme = Ο κεντρικός υπολογιστής Docker { $host } δεν υποστηρίζεται: χρησιμοποιήστε unix://, tcp://, http:// ή ssh://.
error-unreachable = Δεν είναι δυνατή η επικοινωνία με τον δαίμονα του Docker: ελέγξτε τον κεντρικό υπολογιστή, το δίκτυο, ότι εκτελείται και, για ssh://, ότι το `ssh` συνδέεται χωρίς να ρωτά
error-socket-permission = Δεν υπάρχει άδεια χρήσης της υποδοχής (socket) του Docker: ο χρήστης σας πιθανώς δεν ανήκει στην ομάδα docker
error-timeout = Ο δαίμονας του Docker δεν απάντησε εγκαίρως
help-remote-heading = Απομακρυσμένος δαίμονας Docker
help-remote-custom = Οι προσαρμοσμένες εντολές εκτελούνται σε ΑΥΤΟ το μηχάνημα, όχι στο απομακρυσμένο.
help-remote-compose = Compose: εξ αποστάσεως λειτουργούν μόνο τα restart και down (τα αρχεία βρίσκονται στο άλλο μηχάνημα, οπότε δεν υπάρχει ούτε «Επεξεργασία του αρχείου Compose»).
custom-remote-note = Εκτελείται σε αυτό το μηχάνημα, όχι στον απομακρυσμένο δαίμονα.
compose-remote-target = Στον απομακρυσμένο δαίμονα { $host }

error-hosts = Μη έγκυρο αρχείο διακομιστών { $path }
error-hosts-read = Δεν είναι δυνατή η ανάγνωση του αρχείου διακομιστών { $path }
error-host-unknown = Άγνωστος διακομιστής { $name }. Διαθέσιμοι: { $available }
hosts-unknown = Άγνωστο κλειδί αγνοήθηκε στο αρχείο διακομιστών: { $key }
hosts-permissions = Πολύ ανοιχτά δικαιώματα στο { $path } (λειτουργία { $mode })
print-hosts-file = # αρχείο διακομιστών: { $path }
print-host = # διακομιστής: { $name } { $url }

key-settings = επεξεργασία διακομιστών / ρυθμίσεων
key-theme = θέμα χρωμάτων
key-hosts = σύνδεση σε άλλον διακομιστή
key-menu = μενού
settings-menu-title = Επεξεργασία
settings-edit-hosts = Επεξεργασία των διακομιστών (hosts.toml)
settings-edit-config = Επεξεργασία των ρυθμίσεων (config.toml)
settings-language = Γλώσσα
settings-theme = Θέμα
language-menu-title = Γλώσσα
theme-menu-title = Θέμα χρωμάτων
hosts-menu-title = Διακομιστές
main-menu-title = Μενού
language-saved = Η γλώσσα αποθηκεύτηκε· αλλάζει μετά την επανεκκίνηση του bitacle-node.
settings-invalid-title = Το αρχείο δεν είναι έγκυρο
settings-edit-again = Επεξεργασία ξανά
settings-discard = Απόρριψη των αλλαγών μου
settings-hosts-applied = Οι διακομιστές φορτώθηκαν ξανά: { $n ->
    [one] { $n } διακομιστής
   *[other] { $n } διακομιστές
}.
settings-hosts-restart = Ο διακομιστής που χρησιμοποιείται άλλαξε: επανεκκινήστε το bitacle-node για να συνδεθείτε σε αυτόν.
settings-config-applied = Οι ρυθμίσεις φορτώθηκαν ξανά.
settings-config-restart = Η επαναφόρτωση ολοκληρώθηκε· η γλώσσα αλλάζει μόνο μετά την επανεκκίνηση του bitacle-node.
settings-failed = Δεν ήταν δυνατό το άνοιγμα του προγράμματος επεξεργασίας: { $message }
template-hosts =
    # Ονομασμένοι διακομιστές Docker: χρησιμοποιούνται με --host ΟΝΟΜΑ.
    # Αυτό το αρχείο είναι ιδιωτικό (λειτουργία 600). Μην γράφετε ποτέ κωδικό πρόσβασης σε URL.
    #
    # default = "prod"
    #
    # [hosts.prod]
    # url = "ssh://deploy@prod.example.com:22"
    # description = "Παραγωγή"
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
    # Ρυθμίσεις του bitacle-node. Κάθε γραμμή είναι προαιρετική· μια τιμή εδώ υπερισχύεται από τη γραμμή εντολών.
    #
    # language = "el"
    # hide_stopped = false
    # show_self = false
    # mouse = true
    # color = "auto"   # auto, always ή never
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
settings-no-path = Δεν υπάρχει θέση για αυτό το αρχείο: ορίστε το $HOME ή το $XDG_CONFIG_HOME.

# Μενού ενός στοιχείου (πληκτρολόγιο x, δεξί κλικ)
action-compose = Compose...
action-bulk = Ομαδικές ενέργειες...
action-tools = Εργαλεία...
action-jump = Εμφάνιση σχετικών: { $kind }
action-copy-id = Αντιγραφή του ID
action-copy-name = Αντιγραφή του ονόματος
action-copy-image = Αντιγραφή της εικόνας (repo:tag)
action-filter-by = Φιλτράρισμα κατά { $value }
menu-empty = Καμία ενέργεια για αυτό το στοιχείο
copied = Αντιγράφηκε στο πρόχειρο (απαιτεί υποστήριξη OSC 52 από το τερματικό)

action-alias = Επεξεργασία της ετικέτας
alias-editing = Ετικέτα: { $text }_
alias-cell = { $name } «{ $alias }»
key-alias = αλλαγή της ετικέτας του στοιχείου
key-columns = εμφάνιση, απόκρυψη και αλλαγή μεγέθους στηλών
enter-no-containers = Κανένα κοντέινερ δεν χρησιμοποιεί αυτό το στοιχείο
enter-no-volumes = Αυτό το κοντέινερ δεν έχει τόμους

help-state-on = ενεργό
help-state-off = ανενεργό
key-settings-where = Ρυθμίσεις: το πλήκτρο επεξεργασίας παραπάνω ({ $key }) ανοίγει τις ρυθμίσεις και τους διακομιστές· εκεί μπορούν να αλλάξουν τα πλήκτρα.
history-size = ΜΕΓΕΘΟΣ
history-command = ΕΝΤΟΛΗ
sub-project-logs = Αρχεία καταγραφής έργου
processes-container = ΚΟΝΤΕΪΝΕΡ
key-stderr = εμφάνιση/απόκρυψη γραμμών stderr
key-search-case = αναζήτηση: διάκριση πεζών/κεφαλαίων ναι/όχι
key-scroll-horizontal = οριζόντια κύλιση
logs-format-invalid = Μη έγκυρη μορφή χρονοσήμανσης { $format }· χρησιμοποιείται η προεπιλεγμένη
