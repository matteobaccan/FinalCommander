key-help = Aiuto
key-menu = MenuUt
key-view = Vedi
key-edit = Modif
key-copy = Copia
key-print = Stampa
key-move = Sposta
key-mkdir = FaiDir
key-delete = Elimina
key-pulldown = Config
key-quit = Esci
# The key bar while a modifier is held: FAR's own words, six columns wide.
key-add = Compri
key-extract = Estrai
key-arccmd = ArcCmd
key-edit-new = Edita…
key-rename = Rinomi
key-group = Gruppo
key-selup = SeleSu
key-left = Sinist
key-right = Destra
key-sort-name = Nome
key-sort-ext = Estens
key-sort-write = Scritt
key-sort-size = Lunghe
key-sort-unsort = Disord
key-sort-create = Creazi
key-sort-access = Access
key-sort = Ordina
key-mklink = Linka
key-find = Cerca
key-history = Storia
key-folders = Carte+
key-plugins = PlugIN

list-up = Su
list-folder = Cartella
col-name = Nome
col-ext = Est
col-size = Dimens.
col-allocated = Occupato
col-modified = Modifica
col-created = Creazione
col-accessed = Accesso
col-attr = Attr
col-owner = Proprietario
col-group = Gruppo
col-descr = Descrizione
col-links = Lnk
col-git = Git
descr-title = Descrizione di { $name }
descr-set = { $name } descritto
descr-cleared = descrizione di { $name } tolta
descr-not-here = le descrizioni stanno accanto a una cartella su questa macchina
col-date-time = Data        Ora
panel-list-count = { $count } elementi nella lista
panel-empty = (vuota)
panel-loading = lettura…

prompt-select-mask = Seleziona i file con maschera:
prompt-deselect-mask = Deseleziona i file con maschera:
prompt-goto = Vai alla directory:
prompt-filter = Maschera o parte di un nome:
prompt-search = Ricerca rapida:

dialog-error = Errore
dialog-help-hint = Esc chiude · Backspace torna indietro · Shift+F1 indice · Ctrl+PgSu/PgGiù argomento precedente/successivo · F7 cerca
dialog-help-index = FinalCommander { $version } — Guida
dialog-help-hint-index = Invio apre un argomento · F7 cerca in tutti gli argomenti · Esc chiude
help-search-prompt = Cerca nella guida
help-search-none = Nessuna riga della guida contiene «{ $query }»
help-search-title = «{ $query }» nella guida: { $count } righe
output-search-prompt = Cerca nell'output
output-search-empty = Non è stato ancora stampato niente
output-search-found = Riga { $line } di { $lines }
output-search-wrapped = Riga { $line } di { $lines }, di nuovo dalla più recente
output-search-none = Nessuna riga dell'output contiene «{ $query }»

msg-not-implemented = { $command } non è ancora implementato in questa build
msg-selected = { $count } elementi selezionati
msg-deselected = { $count } elementi deselezionati
msg-mask-invalid = maschera non valida: { $error }
msg-theme = tema: { $name }
msg-font-bigger = font: chiesto al terminale uno più grande
msg-font-smaller = font: chiesto al terminale uno più piccolo
msg-font-reset = font: chiesto al terminale quello iniziale
msg-font-height = font: alto { $height } pixel
msg-font-refused = font: la console non accetta quella dimensione
msg-font-terminal = font: questo terminale tiene il suo — lo zoom è Ctrl+= e Ctrl+-, o Ctrl con la rotella
window-maximised = la finestra è massimizzata — Alt+F9 di nuovo la riporta alla sua dimensione
window-restored = la finestra è tornata alla sua dimensione
window-asked-maximise = ho chiesto al terminale di massimizzare la finestra — non tutti i terminali lo permettono a un programma
window-asked-restore = ho chiesto al terminale di riportare la finestra alla sua dimensione
msg-sort = ordinamento: { $key }{ $reverse }
msg-sort-groups-on = gruppi di ordinamento attivi ({ $count })
msg-sort-groups-off = gruppi di ordinamento disattivati ({ $count })
msg-sort-groups-none = nessun gruppo di ordinamento definito: vedi [[sort_group]] nella configurazione
msg-view = vista: { $mode }
msg-hidden-on = file nascosti visibili
msg-hidden-off = file nascosti non visibili
msg-no-history = cronologia esaurita
msg-tab-last = un pannello ha sempre una scheda
msg-tab-end = la scheda è già a quel capo della riga
tabs-title = Schede
msg-tab-moved = scheda spostata nell’altro pannello
msg-tab-locked = questa scheda è bloccata sulla sua directory
msg-tab-locked-on = scheda bloccata sulla sua directory
msg-tab-locked-off = scheda sbloccata
msg-bookmark-set = scorciatoia { $digit }: { $path }
msg-bookmark-unset = la scorciatoia { $digit } non è impostata
msg-bookmark-added = { $path } aggiunta
msg-bookmark-removed = { $path } rimossa
msg-bookmark-known = quella cartella è già nell’elenco
msg-dirsize = { $path }: { $bytes } in { $files } file
msg-dirsize-many = misuro { $count } cartelle…
usage-title = Occupazione del disco: { $path } · { $size } · Tab: tutto l'albero come mappa
usage-not-here = l'occupazione si misura su un disco, non dentro un archivio o in un elenco di file trovati
msg-dirsize-no-folder = qui non c'è nessuna cartella da misurare

prompt-copy-to = Copia { $what } in:
prompt-move-to = Sposta/rinomina { $what } in:
mkdir-name = Crea la directory
mkdir-enter = Entra nella cartella
prompt-tab-name = Nome della scheda:
prompt-bookmark-name = Nome della cartella:
what-selected = { $count } elementi selezionati
confirm-delete-title = Elimina
confirm-delete-body =
    { $count ->
        [one] Eliminare { $name } ({ $bytes })?
       *[other] Eliminare { $count } elementi ({ $bytes })?
    }
prompt-link = Crea un collegamento a { $name } come:
link-created = { $name } creato
confirm-wipe-title = Cancellazione sicura
confirm-wipe-body =
    { $count ->
        [one] Sovrascrivere ed eliminare { $name } ({ $bytes })?
       *[other] Sovrascrivere ed eliminare { $count } elementi ({ $bytes })?
    }
confirm-wipe-honest = I byte vengono sovrascritti una volta, poi il file viene scollegato. Su SSD, su filesystem copy-on-write o con snapshot, copie precedenti possono sopravvivere — e il nome sopravvive nella directory e nel journal.
job-copy = Copia
job-move = Spostamento
job-delete = Eliminazione
job-wipe = Cancellazione sicura
job-trash = Spostamento nel cestino
job-replace = Sostituzione
job-pack = Compressione
job-rebuild = Scrittura dell'archivio

# ── the attributes dialog (SPEC 10 §3.8) ───────────────────────────────────────────────
attr-title = Attributi del file
attr-count = { $count } elementi selezionati
attr-now = ora { $text } ({ $octal })
attr-owner-read = Il proprietario può leggere
attr-owner-write = Il proprietario può scrivere
attr-owner-exec = Il proprietario può eseguire
attr-group-read = Il gruppo può leggere
attr-group-write = Il gruppo può scrivere
attr-group-exec = Il gruppo può eseguire
attr-other-read = Tutti possono leggere
attr-other-write = Tutti possono scrivere
attr-other-exec = Tutti possono eseguire
attr-setuid = Esegui come il proprietario (setuid)
attr-setgid = Esegui come il gruppo (setgid)
attr-sticky = Solo il proprietario può cancellare (sticky)
attr-readonly = Sola lettura
attr-hidden = Nascosto
attr-system = Sistema
attr-archive = Archivio
attr-temporary = Temporaneo
attr-offline = Non in linea
attr-indexed = L'indicizzatore può leggerlo
attr-compressed = compresso
attr-encrypted = cifrato
attr-sparse = sparso
attr-reparse = un punto di reparse
attr-also = inoltre { $what }
attr-mtime = Modificato
attr-atime = Ultima lettura
attr-btime = Creato
attr-ctime = Record cambiato
attr-btime-readonly = (la data di creazione si può impostare solo su Windows)
attr-utc = Orari in UTC
attr-owner = Proprietario (utente:gruppo)
attr-owner-is = proprietario { $who }
btn-attr-original = Originale
btn-attr-current = Adesso
btn-attr-blank = Vuoto
attr-recursive = E tutto quello che c'è dentro le cartelle
attr-bad-time = `{ $text }` non è una data e ora (AAAA-MM-GG HH:MM:SS)
attr-bad-owner = qui nessun utente o gruppo si chiama `{ $text }`
attr-in-archive = cambiare questo riscrive l'archivio, con tutte le altre voci come stanno
job-attrs = Impostazione attributi

# ── the copy dialog (SPEC 03 §4) ───────────────────────────────────────────────────────
copy-title = Copia
copy-title-move = Rinomina o sposta
copy-target = In
copy-name-several = Sono selezionati più file: non c'è un solo nome da mettere qui
copy-conflict = Se c'è già
copy-conflict-ask = chiedi
copy-conflict-overwrite = sovrascrivi
copy-conflict-newer = sovrascrivi se l'originale è più recente
copy-conflict-skip = salta
copy-conflict-rename = dai alla copia un nome libero
copy-conflict-append = accoda
copy-only-newer = Solo i file più recenti di quelli già lì
copy-filter = Solo i nomi che corrispondono
copy-follow-links = Copia ciò a cui punta il link, non il link
copy-keep-times = Conserva le date
copy-keep-mode = Conserva i permessi
copy-verify = Rileggi ogni file e confrontalo
copy-several = { $count } destinazioni, una dopo l'altra

# ── the terminal (SPEC 06 §4) ──────────────────────────────────────────────────────────
term-started = un terminale con { $shell }
term-hint = Ctrl+Alt+E: torna ai pannelli
term-ended = è terminato — un tasto qualsiasi chiude
job-mkdir = Creazione directory
job-planning = analisi…
job-counters = { $files } / { $filestotal } file · { $bytes } / { $bytestotal }
job-rates = { $speed }/s · { $elapsed } trascorsi · { $eta } rimasti
job-rates-no-eta = { $speed }/s · { $elapsed } trascorsi
job-hint = Esc annulla
job-hint-queue = Esc annulla · B in background
job-queued = { $kind } è in coda, con altri { $ahead } job non finiti · Alt+Shift+F5 li elenca
job-background = { $kind } continua in background · Alt+Shift+F5 elenca i job
job-background-alone = { $kind } continua in background · la riga di stato dice quando finisce
job-asks = { $kind } aspetta una risposta · Alt+Shift+F5
job-paused = { $kind } in pausa
job-resumed = { $kind } riprende
job-retry-nothing = Niente da riprovare
job-still-waiting = Quel job aspetta il suo turno
jobs-title = Job ({ $active } non finiti)
jobs-hint = Enter mostra · Spazio pausa · Canc ferma · F5 riprova · Ctrl+↑↓ ordine · Esc chiude
jobs-quit-title = Ci sono job in corso
jobs-quit-body = Questi job si fermano se il programma esce adesso:
job-state-running = in corso
job-state-paused = in pausa
job-state-asking = chiede
job-state-queued = in attesa
job-state-held = trattenuto
job-state-done = finito
job-state-failed = errori
job-state-cancelled = annullato
job-done = { $kind }: { $files } file, { $bytes }
job-done-renamed = { $kind }: { $files } file spostati senza copiare
job-done-skipped = , { $skipped } saltati
job-done-verified = , { $verified } verificati
job-done-unverified = , { $unverified } non rileggibili qui
job-done-errors = , { $errors } errori
job-cancelled = { $kind } annullata
job-errors-title = Errori
conflict-title = La destinazione esiste
conflict-dst = destinazione  { $path }   { $bytes }
conflict-src = origine       { $path }   { $bytes }
conflict-newer = l'origine è più recente
conflict-older = la destinazione è più recente
btn-overwrite = Sovrascrivi
btn-overwrite-all = Tutti
btn-skip = Salta
btn-skip-all = Salta tutti
btn-retry = Riprova
btn-move = Sposta
btn-delete = Elimina
btn-wipe = Cancella a fondo
btn-copy = Copia
btn-discard = Scarta
btn-kill = Termina
btn-print = Stampa
btn-quit = Esci
btn-play = Esegui
btn-run = Esegui
btn-accept = Accetta
btn-cancel = Annulla
msg-nothing-to-do = niente selezionato
cmd-complete-nothing = non c'è niente con cui completarlo
complete-several = { $count } nomi iniziano così
form-moving = le frecce spostano il dialogo · Invio o Esc lo lascia lì
form-moved = il dialogo resta dove l'hai messo
msg-trash-refused = Il cestino non lo accetta — Shift+Canc lo elimina definitivamente.

# Checksums (SPEC 03 §9)
sum-title = Checksum
sum-algorithm = Hash
sum-one-file = Un solo elenco per tutti
sum-name = Nome
sum-working = { $name }: { $done } di { $total }
sum-verifying = verifica con { $name }
sum-stopped = interrotto
sum-written = { $name } scritto
sum-no-name = l’elenco ha bisogno di un nome
sum-local-only = un checksum può leggere solo un file su questa macchina
print-title = Stampa
print-body = Stampare {$what}?
print-sending = invio alla stampante…
print-sent = inviato alla stampante
print-failed = stampa non riuscita ({$line}): {$error}
print-local-only = si può stampare solo un file su questa macchina
print-no-command = nessun comando di stampa: imposta [print] command, o installa lp o lpr
sum-all-match = tutti { $count } corrispondono
sum-verify-title = Checksum
sum-verify-summary = { $ok } corrispondono, { $bad } no
sum-differs = non corrisponde
sum-missing = non c’è
sum-unreadable = non si può leggere

# Synchronising two directories (SPEC 03 §10)
sync-title = Sincronizza
sync-between = { $left }  ↔  { $right }
sync-recursive = Anche tutto nelle sottodirectory
sync-both-ways = Nei due versi, vince il più recente
sync-delete-extra = Proponi di togliere ciò che l’altro lato non ha
sync-by-content = Confronta i byte, non dimensione e data
sync-filter = Solo i nomi che corrispondono
sync-walking = esamina { $at } — { $pairs } finora
sync-planned = { $copies } da copiare ({ $bytes }), { $deletes } da togliere
sync-hint = Spazio risposta successiva · ← → verso · = lascia · F2 esegui · Esc annulla
sync-hint-walking = Esc interrompe la scansione
sync-nothing-to-do = ogni riga dice di lasciare le cose come stanno
sync-local-only = una sincronizzazione può leggere e scrivere solo su questa macchina
sync-same-directory = i due pannelli sono nella stessa directory

# What to run for a kind of file (SPEC 06 §5)
assoc-none = niente dice come aprire { $name }
usermenu-empty = Nessun menu utente: scrivilo in { $path }
usermenu-last-gone = la voce scelta l'ultima volta non è più in questo menu
usermenu-bad-condition = Condizione non riconosciuta — { $problem }
assoc-desktop = Passalo al sistema
assoc-open-with = Apri { $name } con
assoc-no-pager = nessuna associazione e nessun $PAGER dicono con cosa leggerlo
assoc-no-editor = nessuna associazione e nessun $VISUAL dicono con cosa scriverlo

key-wrap = Ritorno
key-hex = Hex
key-text = Testo
key-dump = Dump
key-doc = Doc
key-search = Cerca
key-code = Codif
key-follow = Segui
viewer-prompt-search = Cerca ({ $mode }):
viewer-prompt-goto = Vai all'offset, oppure NN% :
viewer-not-found = `{ $query }` non trovato
viewer-follow-on = segue la fine del file
viewer-follow-off = modalità segui disattivata
viewer-codepage = codifica: { $name }
viewer-wrap-mode = { $mode }
viewer-no-undo = nessuna posizione precedente
viewer-empty = (file vuoto)
viewer-not-markdown = non è un file Markdown, o è troppo grande da impaginare
viewer-document-too-large = il documento è troppo grande per essere impaginato come testo
viewer-document-unreadable = il testo di questo documento non si può leggere
viewer-sheet-too-large = il testo condiviso della cartella di lavoro è troppo grande per mostrarla come tabella
viewer-sheet-unreadable = questa cartella di lavoro non si può leggere come tabella
viewer-playlist = playlist: { $count } voci
viewer-playlist-missing = playlist: { $count } voci, { $missing } non trovate (segnate con ✗)
qr-shown = codice QR di { $bytes } byte — un tasto qualsiasi lo chiude
qr-too-long = troppo lungo per un codice QR: { $bytes } byte, al massimo { $max } — marca meno testo
qr-empty = niente da mettere in un codice QR
qr-no-room = il codice QR richiede { $cols }×{ $rows } celle: allarga la finestra o marca meno testo
viewer-not-table = non è un file tabellare, o è troppo grande da leggere tutto
viewer-status = { $mode } { $codepage }  { $offset } / { $len }  { $percent }%

key-disasm = Disass
viewer-disasm-failed = impossibile disassemblare { $name }: { $error }
viewer-decompile-running = { $tool } in esecuzione su { $name }…
viewer-decompile-none = qui non c'è nulla che decompili { $format }; installa uno strumento e aggiungi una regola [[decompile]] in fcmd.toml
arc-needs-program = questo archivio lo legge `{ $program }`, che su questa macchina non c'è
arc-one-frame = { $name }: un'immagine ferma — un solo fotogramma, e niente in cui entrare
viewer-decompile-failed = { $tool }: { $error }
viewer-blame-derived = git blame è del file stesso: torna prima al file
viewer-derived = { $producer } di { $name }

key-save = Salva
key-replace = Sostit
editor-prompt-goto = Vai alla riga, oppure riga:colonna :
editor-prompt-save-as = Salva come:
editor-saved = { $name }: salvato, { $bytes } byte
editor-nothing-to-save = { $name } non ha modifiche da salvare
editor-not-found = `{ $query }` non trovato
editor-replaced = { $count } sostituzioni
editor-read-only = { $name } è in sola lettura
editor-readonly-on = sola lettura: le modifiche sono rifiutate
editor-readonly-off = sola lettura disattivata
editor-no-undo = non c'è più nulla da annullare
editor-no-redo = non c'è nulla da ripetere
editor-discard-title = Modifiche non salvate
editor-discard-body = { $name } ha modifiche non salvate. Uscire e perderle?
editor-changed-title = Modificato sul disco
editor-changed-body = { $name } è stato modificato sul disco dopo l'apertura. Sovrascriverlo?
editor-reloaded = { $name } ricaricato dal disco
editor-failed = { $name }: { $error }

# netbox (SPEC 04 §6)
net-sites-title = Connessioni
net-sites-hint = Invio connette · n URL · Ins nuova · F4 modifica · d disconnette · Esc chiude
net-no-sites = Nessun sito. Premi `n` per scrivere un URL, o aggiungi blocchi [[site]] alla configurazione.
net-attempt-title = Connessione
net-attempt-body = Connessione a { $host }…
net-attempt-hint = Esc: smetti di aspettare
net-attempt-failed = Connessione a { $host } non riuscita
net-attempt-back = un tasto qualsiasi: torna alla lista
net-sessions-empty = nessuna sessione — Invio o Shift+F4 ne crea una
net-not-a-stored-session = questa riga è una connessione aperta, non una sessione salvata
net-site-forgotten = { $name } non è più salvata
net-prompt-url = Connetti a:
net-prompt-password = Password di { $user }@{ $host }:
net-prompt-passphrase = Passphrase della chiave di { $user }@{ $host }:
net-connecting = connessione a { $host }…
net-connected = connesso a { $host }
net-disconnected = { $host } disconnesso
net-not-connected = { $host } non è connesso
net-local-panel = questo pannello è su un filesystem locale
net-nothing-pending = nessuna connessione in attesa
net-hostkey-title = Chiave host sconosciuta
net-hostkey-body = { $host } non è in known_hosts. La sua impronta è:
net-hostkey-question = Registrarla e connettersi?
net-hostkey-changed-title = La chiave host è CAMBIATA
net-hostkey-changed-body = { $host } ha risposto con una chiave che non è quella registrata.
net-hostkey-changed-where = Quella registrata sta in { $path }, riga { $line }.
net-hostkey-changed-what = Un server rifatto è identico a qualcuno in mezzo. Qui non si accetta niente: apri il file, leggi la riga, e toglila tu se sai perché è cambiata.
btn-open-file = Apri il file
net-fetching = scarico { $name }…
net-fetch-title = Lettura
net-fetch-hint = Esc interrompe
net-fetch-stopped = { $name }: lettura interrotta
net-viewing-copy = { $name }: copia locale, scaricata per il visualizzatore
net-too-big = { $name } supera { $limit }: alza net.fetch_limit_mb per scaricarlo
net-editing = { $name }: stai modificando una copia locale; il salvataggio la riscrive
net-writing-back = riscrittura di { $name }…
net-written-back = { $name }: riscritto, { $bytes } byte
net-write-back-failed = riscrittura fallita: { $error } — le tue modifiche sono in { $local }
net-changed-title = Cambiato sul server
net-changed-body = { $name } è cambiato sul server dopo lo scaricamento. Sovrascriverlo?
confirm-delete-permanent = Cancellazione definitiva: per questi non c’è cestino.
confirm-trash-title = Sposta nel cestino
confirm-trash-body =
    { $count ->
        [one] Spostare { $name } ({ $bytes }) nel cestino?
       *[other] Spostare { $count } elementi ({ $bytes }) nel cestino?
    }
confirm-trash-where = Vanno dove il sistema tiene i file eliminati, e da lì si possono recuperare.

# ---------------------------------------------------------------- barra dei menu (SPEC 10)
menu-left = &Sinistra
menu-right = &Destra
menu-files = &File
menu-commands = &Comandi
menu-options = &Opzioni
menu-brief = &Breve
menu-medium = &Medio
menu-full = &Completa
menu-detailed = &Dettagliata
menu-owners = Pro&prietari
menu-links = Collegamen&ti
menu-alt-full = Ful&l, dimensioni per esteso
menu-descriptions = D&escrizioni
menu-long-descriptions = Descriz&ioni lunghe
menu-wide = L&arga
menu-info-panel = Pa&nnello informazioni
menu-quick-view = Anteprima &rapida
menu-tree-panel = Pannell&o albero
menu-tab-new = Nuova &scheda
menu-tab-close = C&hiudi la scheda
menu-tab-next = Scheda successi&va
menu-tab-prev = Scheda precedente
menu-tab-move = Sposta la scheda nell’altro pannello
menu-tab-lock = Blocca la scheda sulla sua director&y
menu-tab-name = Dai un nome alla scheda
menu-tab-list = Tutte le schede
menu-sort-modes = Ordinamento
menu-hidden = File nascosti e di sistema
menu-filter = Filtro &file
menu-filter-sets = Filtri con nome
menu-panel-onoff = Pannello sì&/no
menu-reread = Rile&gge
menu-change-drive = Cambia &unità
menu-view = &Visualizza
menu-edit = &Modifica
menu-edit-new = Modifica nuovo &file
menu-copy = &Copia
menu-rename = &Rinomina o sposta
menu-link = Crea co&llegamento
menu-multirename = Rinomina in &blocco…
menu-multirename-undo = Annulla l'ultima rinomina multipla
menu-mkdir = Cr&ea cartella
menu-delete = El&imina
menu-wipe = Cancella in mo&do sicuro
menu-checksum = Chec&ksum…
menu-checksum-verify = Verifica con &un elenco
menu-split = Dividi il file…
menu-combine = Unisci i file
codec-local-only = Codifica e decodifica lavorano sui file di questo disco
codec-stopped = Interrotto: { $written } file scritti
codec-working = Codifica e decodifica: { $done } di { $total }
decode-done = Decodificati: { $written } scritti, { $joined } riuniti dalle parti, { $checked } checksum verificati, { $failed } falliti
editor-codec-decode = Decodifica da { $format }
editor-codec-encode = Codifica in { $format }
editor-codec-heading = Codifica o decodifica
editor-codec-not-text = Quello che { $format } decodifica non è testo: non è stato inserito niente
editor-codec-refused = Non decodificato: { $why }
editor-tool-codec = Codifica o decodifica il blocco
encode-bad-line = `{ $line }` non è una lunghezza di riga
encode-bad-part = `{ $size }` non è una dimensione
encode-done = Codificati { $files } file in { $format }: { $written } scritti, { $failed } falliti
encode-format = Formato
encode-line = Lunghezza della riga
encode-line-hint = Caratteri per riga; 0 tiene tutto su una riga dove il formato lo consente
encode-part = Dividi in parti da
encode-part-hint = Una dimensione come 10M, o vuoto per un solo file
encode-title = Codifica
menu-decode = Decodifica…
menu-encode = Codifica…
viewer-decoded = Decodificato { $format }: { $name }, { $bytes } — Shift+F2 lo salva
viewer-decoded-more = Decodificato { $format }: { $name }, { $bytes }, il primo di { $count } — Shift+F2 lo salva
viewer-decoded-none = Qui non è stato decodificato niente
viewer-decoded-save = Salva il file decodificato come
viewer-decoded-exists = { $name } c'è già: dai un altro nome
viewer-decoded-saved = Salvato { $name }: { $bytes }
viewer-not-encoded = Questo file non è codificato: { $why }
menu-delete-permanent = Elimina definitivamente
menu-archive-add = A&ggiungi all'archivio
menu-archive-extract = E&strai file
menu-archive-commands = C&omandi archivio
menu-archive-test = Verifica archivio
menu-attributes = A&ttributi del file
menu-apply-command = &Applica comando
menu-replace-in-files = Sostituisci nei file…
menu-select-group = Sele&ziona gruppo
menu-select-ext = Seleziona per &questa estensione
menu-unselect-ext = Deseleziona per questa estensione
menu-unselect-group = Deselezio&na gruppo
menu-invert-selection = Inverti selezione
menu-select-all = Seleziona tutto
menu-restore-selection = Ri&pristina selezione
menu-dirsize = Dimensione cartella
menu-find-file = &Trova file
menu-history = Cronolo&gia comandi
menu-view-history = Cronologia viste e modif&iche
menu-folders-history = Cr&onologia cartelle
menu-usage = Occupazione del disco
menu-jobs = Coda dei &job
menu-branch = &Vista a ramo
menu-bookmarks = Cartelle preferite
menu-swap-panels = &Scambia i pannelli
menu-sync-panel = &Allinea l'altro pannello
menu-panels-onoff = Pannelli sì&/no
menu-compare-folders = &Confronta cartelle
menu-sync-folders = Si&ncronizza cartelle
menu-compare-contents = Confronta per contenuto
menu-panelize = Pannello dall'uscita di un comando
menu-view-filtered = Guarda attraverso un comando
menu-learn-keys = Impara i tasti
menu-tunnel = Apri un tunne&l…
menu-tunnels = Tunnel…
menu-link-accept = Link: accetta chiamate sì/no
menu-link-hangup = Link: riaggancia
menu-link-peers = Link: connessioni
link-window-title = Link
link-window-here = Questo computer: { $address }
link-window-share = Condivisa: { $share }, sola lettura
link-window-off = Il Link è spento — Comandi → Link: accetta chiamate
link-window-nobody = Nessuno è connesso
link-window-peer = { $name } · ID { $id } · { $addr } · dalle { $since }
link-window-hint = F8 chiude quella evidenziata · Ctrl+Alt+L tutte · Esc chiude
link-hung-up-one = Link: chiusa la connessione di { $name }
link-calling = chiamata a { $host }: il codice sul suo schermo deve essere { $code }
link-on = Link attivo — questa macchina è l'ID { $id }, condivide { $share } in sola lettura
link-off = Link spento: le chiamate non sono più accettate
link-failed = il Link non è partito: { $error }
link-opened = Link: { $name } sta leggendo { $share } — Ctrl+Alt+L riaggancia
link-closed = Link: { $name } se n'è andato
link-hung-up = Link: chiamate tutte chiuse
link-no-share = il Link condivide una cartella di questo computer: porta prima il pannello su una cartella
link-call-title = Chiamata Link
link-call-from = { $name } (ID { $id }, { $addr }) sta chiamando
link-call-share = e chiede di leggere { $share }, in sola lettura.
link-call-code = Accetta solo se sullo schermo di chi chiama c'è il codice { $code }
link-call-gone = la chiamata Link è rimasta senza risposta
tunnel-title = Tunnel: [locale:]host:porta
tunnel-list-title = Tunnel
tunnel-none = nessun tunnel aperto
tunnel-open = tunnel aperto: { $what }
tunnel-closed = tunnel chiuso
tunnel-failed = { $what }: { $why }
tunnel-needs-connection = un tunnel passa da una connessione: aprine una con Alt+N
s3-profile-title = Profilo AWS per { $service }
s3-profile-env = Ambiente — le variabili AWS_*, altrimenti il profilo default
s3-profile-anonymous = Anonimo — nessuna chiave, per un bucket che chiunque può leggere
s3-profile-no-keys = senza chiavi
s3-profile-hint = Invio: firma le richieste di questo servizio con il profilo; Salva impostazioni lo conserva · Esc
s3-profile-none = nessun object store configurato: aggiungi prima un blocco [[s3]] a fcmd.toml
s3-profile-no-service = quale servizio? entra in uno dei suoi bucket, o metti il cursore sulla sua riga s3:// nelle sessioni
s3-profile-keyless = il profilo { $profile } non contiene una chiave d’accesso: firma in un altro modo (SSO, un ruolo), che parlano solo gli strumenti AWS
s3-profile-set = { $service } ora firma come { $profile }, regione { $region }
s3-profile-set-anonymous = { $service } ora non usa chiavi: legge ciò che è pubblico e non scrive niente
s3-profile-missing = { $service }: nessuna chiave trovata per { $profile }, quindi può leggere solo ciò che è pubblico
s3-link-title = Link a { $name }, valido per
s3-link-hour = 1 ora
s3-link-day = 24 ore
s3-link-week = 7 giorni
s3-link-hint = Invio: firma il link qui e lo copia; chi lo ha può leggere l’oggetto fino ad allora · Esc
s3-link-not-here = un link è a un oggetto: metti il cursore su un file in un bucket
s3-link-copied = link a { $name } copiato negli appunti, valido per { $time }
s3-link-failed = nessun link a { $name }: { $why }
menu-connections = Connessioni
menu-sites-import = Importa sessioni…
menu-disconnect = &Disconnetti
menu-s3-profile = Profilo AWS di un object store…
menu-s3-link = Link condiviso a un oggetto…
menu-user-menu = Menu &utente
menu-associations = Associa&zioni file
menu-folder-shortcuts = Sco&rciatoie cartelle
menu-plugin-commands = Comandi dei &plugin
menu-screens-list = &Elenco schermate
menu-macro-record = Registra una &macro
menu-macro-list = Macro
menu-task-list = Elenco attivit&à
menu-system-settings = Impo&stazioni di sistema
menu-panel-settings = Im&postazioni dei pannelli
menu-interface-settings = Impostaz&ioni dell'interfaccia
menu-languages = &Lingue
menu-themes = Te&mi
menu-confirmations = C&onferme
menu-viewer-settings = Imposta&zioni del visualizzatore
menu-editor-settings = Impostazioni dell'edi&tor
menu-codepages = Ta&belle codici
menu-sort-groups = &Gruppi di ordinamento
menu-mask-groups = Masc&here di file
menu-settings-all = Tutti i pa&rametri
menu-highlighting = &Evidenziazione dei file
menu-plugins-config = Config&urazione dei plugin
menu-help = Aiuto
menu-save-setup = S&alva impostazioni
menu-quit = Esci
opt-natural-sort = Ordine naturale dei numeri
opt-allow-reverse = Consenti ordine inverso
opt-select-folders = Le maschere selezionano anche le cartelle
opt-size-one-filesystem = Le dimensioni delle cartelle restano su un solo file system
cmd-no-network-name = Un percorso su questo disco non ha un nome di rete
opt-trash = Usa il cestino di sistema
opt-system-copy = Usa la copia di sistema
opt-save-history = Conserva la cronologia tra le sessioni
opt-history-lifetime = Durata della cronologia, in giorni
opt-forever = per sempre
opt-fetch-limit = Limite dimensione file remoti
opt-keepalive = Keep-alive SSH
opt-off = spento
opt-show-hidden = Mostra i file nascosti e di sistema
opt-column-titles = Mostra i titoli di colonna
opt-status-line = Mostra la riga di stato
opt-scrollbar = Mostra la barra di scorrimento
opt-free-space = Mostra lo spazio libero
opt-auto-refresh = Aggiorna il pannello da solo
opt-mark-openable = Segna i file che Invio apre (»)
enter-opens-archive = Invio: apri come archivio ({ $format })
enter-opens-message = Invio: apri il messaggio
enter-opens-mailbox = Invio: apri come casella di posta
enter-opens-database = Invio: apri come database
enter-opens-json = Invio: apri come albero
enter-opens-disc = Invio: apri come immagine disco
opt-dirs-first = Prima le cartelle
opt-selected-first = Prima i file selezionati
opt-reverse = Ordine inverso
opt-view = Vista del pannello
opt-sort = Ordina per
opt-quick-search = Ricerca rapida
opt-quick-alt = con Alt
opt-quick-plain = con le lettere
opt-key-bar = Mostra la barra dei tasti
opt-status-bar = Mostra la barra di stato
opt-syntax = Colora i linguaggi riconosciuti
opt-markdown = Markdown impaginato per la lettura
opt-table = Apri .csv e .jsonl come tabella
opt-keymap = Mappa dei tasti
opt-clock = Orologio nell'angolo
opt-window-title = Mostra dove siamo nel titolo della finestra del terminale
opt-mouse = Supporto del mouse
opt-clipboard = Appunti attraverso il terminale (OSC 52)
opt-command-screen = Mostra l'output del comando mentre gira
opt-menu-always = Mostra sempre la barra dei menu
opt-save-exit = Salva le impostazioni all'uscita
opt-confirm-delete = Eliminazione
opt-confirm-overwrite = Sovrascrittura
opt-confirm-exit = Uscita
opt-confirm-editor = Uscita dall'editor con modifiche non salvate
opt-applied = impostazioni applicate
opt-saved = salvato in { $path }
opt-set-title = { $key }
opt-set = { $key } = { $value }
opt-not-a-toggle = Non è un sì-o-no: Invio scrive un valore
opt-settings-hint = ↑↓ scegli · scrivi per filtrare · Invio o F4 valore · Spazio inverti · Canc default · Esc chiudi
opt-language-set = lingua: { $name }
sort-name = Nome
sort-ext = Estensione
sort-size = Dimensione
sort-mtime = Data
sort-btime = Creazione
sort-atime = Ultimo accesso
sort-descr = Descrizione
sort-owner = Proprietario
sort-git = Stato git
key-sort-descr = Descr
key-sort-owner = Propr
sort-none = Non ordinato
sort-set = ordine: { $name }
btn-ok = OK
pick-hint = ↑↓ scegli · scrivi per filtrare · Invio applica · Esc chiude
pick-empty = (niente da scegliere)
# ------------------------------------------------- le tre cronologie (SPEC 06 §6)
hist-pinned = { $line } è fissata · ora niente la spinge fuori
hist-unpinned = { $line } non è più fissata
hist-is-pinned = { $line } è fissata · prima Ins per liberarla
hist-clear-body = Svuotare questa cronologia di tutto ciò che non è fissato?
hist-cleared = la cronologia è vuota, tranne ciò che è fissato
history-hint = ↑↓ scegli · Invio applica · Ins fissa · Maiusc+Canc una · Canc tutte · Esc chiude


# ------------------------------------------------- session editor (SPEC 10 §3.5)
site-new = Nuova connessione
site-edit = Modifica connessione
site-name = Nome
site-host = Host
site-port = Porta
site-user = Utente
link-title = Crea un collegamento
link-name = Il collegamento
link-kind = Tipo
link-kind-relative = simbolico, relativo — resiste allo spostamento dell'albero
link-kind-absolute = simbolico, assoluto — resiste allo spostamento del collegamento
link-kind-hard = fisico — un secondo nome per lo stesso file
menu-colors = &Colori…
palette-title = Colori di { $theme }
palette-hint = Invio un colore · F2 salva · Esc chiude
palette-ask = Un colore per { $key }
palette-bad-color = { $value } non è un colore (un nome, 0–255 o #rrggbb)
palette-saved = i colori sono stati scritti nel tema { $theme }
palette-unsaved = i colori sono cambiati solo sullo schermo — F2 li scrive
opt-viewer-status-line = Mostra la riga in alto (nome e posizione)
opt-viewer-scrollbar = Mostra la barra di scorrimento
opt-viewer-key-bar = Mostra la barra dei tasti
opt-viewer-wrap = Righe lunghe
opt-viewer-wrap-off = non andare a capo
opt-viewer-wrap-char = a capo al bordo
opt-viewer-wrap-word = a capo sulla parola
opt-viewer-tab-width = Larghezza della tabulazione
opt-viewer-remember = Ricorda posizione e codifica di ogni file
opt-editor-tabs = Tabulazioni
opt-editor-tabs-keep = lasciale come sono
opt-editor-tabs-typed = espandi quelle digitate
opt-editor-tabs-all = espandile tutte all'apertura del file
opt-editor-tab-width = Larghezza della tabulazione
opt-editor-auto-indent = Mantieni il rientro della riga sopra
opt-editor-whitespace = Mostra spazi e tabulazioni
opt-editor-cursor-after = Il cursore si ferma dopo il testo trovato
opt-editor-beyond-eol = Il cursore può andare oltre la fine della riga
opt-editor-trim-trailing = Togli gli spazi a fine riga al salvataggio
editor-not-a-character = quel tasto non ha un carattere da inserire
paste-one-line =
    { $count ->
        [one] incollata solo la prima riga · una riga in più non inserita
       *[other] incollata solo la prima riga · { $count } righe in più non inserite
    }
clip-names =
    { $count ->
        [one] un nome negli appunti
       *[other] { $count } nomi negli appunti
    }
clip-paths =
    { $count ->
        [one] un percorso negli appunti
       *[other] { $count } percorsi negli appunti
    }
clip-line = la riga di comando è negli appunti
clip-selection = la selezione è negli appunti
clip-off = gli appunti sono disattivati — `ui.clipboard` nelle impostazioni
history-gone = { $name } non c’è più
hl-new = Nuovo gruppo di colore
hl-edit = Gruppo di colore
# ------------------------------------------------- la schermata delle differenze (SPEC 05 §3)
diff-title = Differenze
menu-diff = Con&fronta due file
diff-needs-two = Metti il cursore su un file in ciascun pannello
diff-not-here = { $name } non è un file su questo disco
diff-too-big = { $name } è più grande di { $most }
diff-same = I due file sono uguali
diff-where = blocco { $at } di { $count } · -{ $removed } +{ $added } righe
diff-no-next = L'ultima differenza
diff-no-previous = La prima differenza
diff-hint = Alt+↑↓ blocchi · Tab lato · F5 prendi · F2 scrivi · U unificato · Shift+F2 patch · W C E ignora · Esc
diff-hint-git = Alt+↑↓ blocchi · S mette il blocco in stage · Tab lato · F5 prendi · F2 scrivi · Esc chiude
diff-hint-git-staged = Alt+↑↓ blocchi · S toglie il blocco dallo stage · Tab lato · F5 prendi · F2 scrivi · Esc chiude
diff-stage-edited = il diff ha unioni non scritte: prima F2, poi S
diff-merged-left = Il file di sinistra ha preso quella differenza
diff-merged-right = Il file di destra ha preso quella differenza
diff-no-hunk-here = Nessuna differenza in cima allo schermo — Alt+↓ ne porta una qui
diff-nothing-to-write = Non è stata presa nessuna differenza
diff-written = { $count } scritti
diff-unwritten = Una differenza presa non è stata scritta — F2 la scrive, Esc di nuovo la lascia
diff-ignore-space-on = Spazi ignorati
diff-ignore-space-off = Gli spazi contano di nuovo
diff-ignore-case-on = Maiuscole ignorate
diff-ignore-case-off = Le maiuscole contano di nuovo
diff-ignore-eol-on = Fine riga ignorata
diff-ignore-eol-off = La fine riga conta di nuovo

grab-hint = ↑↓←→ muovi · Maiusc+↑↓←→ segna · Ctrl+A tutto · Invio copia · Esc chiudi
grab-copied = copiate { $rows } righe dello schermo

# ------------------------------------------------- le code page (SPEC 05 §1.12)
cp-title = Code page
cp-name-title = Come chiamare questa code page
cp-set = Letto come { $name }
menu-panel-names = Code page dei nomi…
names-title = Leggi i nomi come
names-system = Come li dà il sistema
names-set = Nomi letti come { $name }
names-system-set = Nomi come li dà il sistema
names-not-here = Un nome su questo sistema non è byte, quindi non c'è un secondo modo di leggerlo
cp-marked = { $name } è fra quelle che F8 percorre
cp-unmarked = { $name } non è più fra quelle che F8 percorre
cp-hint = ↑↓ scegli · Invio legge così · Ins segna per F8 · F4 rinomina · Esc chiude

# ------------------------------------------------- i gruppi di maschere (SPEC 02 §5b)
mg-title = Gruppo di maschere
mg-name = Nome
mg-mask = Maschere
mg-hint = Ins aggiunge un gruppo, Canc lo toglie, F4 modifica · un `·` segna i tre predefiniti
mg-saved = <{ $name }> è in vigore; Salva impostazioni lo scrive
mg-removed = <{ $name }> non c'è più
mg-bad = <{ $name }>: { $problem }
mg-needs-name = un nome senza spazi, virgole o parentesi angolari
mg-needs-mask = un gruppo che non sta per niente non corrisponde a niente
mg-built-in = <{ $name }> è uno dei tre predefiniti · con F4 gli dai altre maschere

sg-title = Gruppo di ordinamento
sg-name = Nome
sg-mask = Maschere
sg-place = Dove
sg-place-front = davanti agli altri
sg-place-back = dietro agli altri
sg-hint = Ins aggiunge una banda, Canc la toglie, F4 modifica, Ctrl+↑↓ la sposta
sg-saved = La banda è in vigore; Salva impostazioni la scrive
sg-removed = { $name } non c'è più
sg-bad = { $name }: { $problem }
sg-needs-mask = una banda senza maschera non conterrebbe niente
hl-name = Nome
hl-mask = Maschera o maschere
hl-kind = Si applica a
hl-kind-both = file e cartelle
hl-kind-file = solo file
hl-kind-dir = solo cartelle
hl-size = Dimensione (1M-10M, -4K, 1G-)
hl-age = Età in giorni (<=1, >=30, 7-30)
hl-date-field = L’età riguarda
hl-attrs = Attributi (h r x s b, - per "non deve")
hl-fg = Colore (#d7875f, red, file.archive)
hl-bg = Sfondo, nello stesso modo
hl-hint = ↑↓ scegli · Enter/F4 modifica · Ins nuovo · Del elimina · Ctrl+↑↓ sposta · Esc chiudi
hl-saved = gruppo attivo · Opzioni → Salva impostazioni per scriverlo nel file
hl-removed = { $name } eliminato · Opzioni → Salva impostazioni per scriverlo nel file
hl-bad = { $name }: { $problem }
filter-off = Nessun filtro: tutti i nomi
filter-hint = ↑↓ scegli · Invio usa · F4 modifica · Ins nuovo · Canc togli · Esc chiudi
filter-new = Nuovo filtro
filter-edit = Filtro
filter-name-hint = con un nome resta nel menu dei filtri; senza viene usato una volta
filter-applied = filtro attivo: { $name }
filter-cleared = filtro tolto
filter-saved = { $name } è sul pannello e nel menu dei filtri · Opzioni → Salva impostazioni lo scrive nel file
filter-removed = { $name } non c'è più · Opzioni → Salva impostazioni lo scrive nel file
editor-no-block = non c'è niente di selezionato
editor-unique = { $count } righe ripetute tolte
editor-no-bracket = nessuna parentesi qui, o nessuna che le corrisponda
editor-tabs-expanded = tabulazioni espanse su { $lines } righe — il salvataggio le scriverà
site-protocol = Protocollo
site-protocol-sftp = SFTP (su SSH)
site-protocol-ftp = FTP
site-protocol-ftps = FTP con TLS
site-protocol-dav = WebDAV
site-protocol-davs = WebDAV su HTTPS
site-auth = Autenticazione
site-auth-agent = agente SSH
site-auth-key = file di chiave
site-auth-ask = chiedi la password
site-key-file = File di chiave
site-start-dir = Cartella remota
site-group = Gruppo
site-keepalive = Keep-alive (s)
site-compress = Compressione
site-page-session = Sessione
site-page-environment = Ambiente
site-page-directories = Cartelle
site-page-sftp = SFTP
site-password-note = Nessuna password è salvata: viene chiesta al momento della connessione.
site-env-eol = Converti i fine riga (non ancora)
site-env-utf8 = Forza i nomi in UTF-8 (non ancora)
site-jump = Host di salto
site-jump-note = Si arriva passando da questo host: host, utente@host o utente@host:porta. Vuoto significa direttamente al server.
site-sftp-ciphers = Scelta dei cifrari (non ancora)
btn-connect = Connetti
site-needs-host = una connessione ha bisogno di un host
site-needs-key = scegli il file di chiave, o un altro modo di autenticarsi
site-bad-port = `{ $port }` non è un numero
site-stored = connessione salvata: { $name } (Shift+F9 per conservarla)
# ------------------------------------------------- pannello struttura (SPEC 05 §1.8)
key-struct = Strutt
key-markdown = MD
key-table = Tabella
key-filter = Filtro
key-decompile = Decomp
key-next = Avanti
key-prev = Indietr
key-codepages = CodePg
key-goto = VaiA
key-to-panel = Pannel
key-blame = Blame
viewer-structure = Struttura
viewer-structure-hint = ↑↓ riga · Invio vai a · Tab contenuto · Shift+F11 chiude
viewer-structure-hint-tab = Tab porta i tasti qui
viewer-no-structure = niente da decodificare: non è un formato che il pannello conosce
viewer-no-target = questa riga non punta a nessun punto del file
viewer-form-opened = La form, come il testo che ne mostra Delphi. F4 torna ai byte.
viewer-metadata-opened = Il testo intero, impaginato per leggerlo. F4 torna ai byte.
viewer-went-to = spostato a { $offset }
viewer-in-panel = il pannello è su { $name }
viewer-not-in-panel = { $name } non è in questo pannello
viewer-no-more-files = non ci sono altri file nel pannello
editor-unsaved-for-viewer = salva prima: il visualizzatore legge il file su disco
# ------------------------------------------------- riga di comando (SPEC 06 §7)
cmd-running = in corso: { $command }
prompt-panelize = Comando la cui uscita nomina i file
prompt-viewer-filter = Comando di cui leggere l'uscita invece del file
learn-title = Quali tasti manda questo terminale
learn-hint = Premi i tasti. Una casella accesa è arrivata; due Esc escono.
learn-last = ultimo: { $key } — { $command }
learn-unbound = legato a niente
recode-title = Riscrivi come
recode-what = { $count } file
recode-from = Cosa sono ora
recode-to = Scrivili come
recode-auto = deducilo file per file
recode-eol = Fine riga
recode-eol-keep = lasciali come sono
recode-working = riscrivo { $count } file
recode-done = { $changed } riscritti, { $same } già come chiesto, { $failed } rifiutati
menu-recode = Riscrivi come…
panelize-title = { $command }
panelize-done = { $count } file, { $dropped } righe saltate
panelize-nothing = { $command }: nessuna riga nomina un file che esiste
cmd-interrupted = interruzione mandata al comando
cmd-done = { $command } terminato
cmd-failed = { $command } è uscito con { $code }
cmd-busy = c'è già un comando in corso
shell-not-kept = { $shell } non ha segnalato il prompt in tempo: ogni comando ora gira per conto suo, come prima
prompt-apply = Comando da eseguire su ognuno dei { $count } file:
cmd-apply-no-ask = un comando che chiede un valore non si può applicare file per file
cmd-apply-progress = { $command }  ({ $done } di { $total })
cmd-apply-stopped = fermato dopo { $done } di { $total }: { $command } è fallito
cmd-not-remote = un comando ha bisogno di una cartella locale; questo pannello è su un server
cmd-no-history = la cronologia dei comandi è vuota
cmd-no-previous = non c'è un posto dove tornare
cmd-no-such-dir = { $path }: cartella inesistente
cmd-no-such-path = { $path }: file o cartella inesistente
cmd-no-selection = non c'è niente di selezionato
cmd-condition-false = non eseguito: { $command }
cmd-screen-cleared = schermo pulito
cmd-stack-empty = la pila delle cartelle è vuota
cmd-stack-cleared = pila delle cartelle svuotata
cmd-pushed = { $count } cartelle nella pila
cmd-environment = ambiente
cmd-set = { $name } = { $value }
cmd-not-set = { $name } non è impostata
user-screen-title = Output — { $lines } righe, dalla riga { $at }
user-screen-empty = (non è stato eseguito ancora niente)
viewer-no-branch = questa riga non ha un indirizzo da seguire
viewer-no-back = non c'è niente a cui tornare

# ------------------------------------------------- ricerca file (SPEC 06 §1)
folders-title = Trova cartella
folders-reading = Sto leggendo le cartelle…
folders-read = { $count } cartelle
folders-capped = { $count } cartelle, fin dove arriva il limite
folders-local-only = l'elenco delle cartelle è di questa macchina; un server ha la sua cronologia e i preferiti
find-title = Cerca file
find-mask = Maschera o maschere
find-size = Dimensione (100M, 1M-1G, -4K)
find-text = Che contengono il testo
find-case = Distingui maiuscole
find-words = Solo parole intere
find-hex = Il testo sopra è un pattern esadecimale
find-not = File che NON lo contengono
find-scope = Cerca in
find-scope-panel = questa cartella
find-scope-tree = questa cartella e sottocartelle
find-scope-selection = le cartelle selezionate
find-scope-root = dalla radice di questo disco
find-scope-other = l'altro pannello e sottocartelle
find-links = Segui i collegamenti simbolici
find-dirs = Anche le cartelle nei risultati
find-archives = Dentro gli archivi
find-results = Trovati { $count } · esaminati { $files } file e { $dirs } cartelle
find-done = { $count } trovati in { $files } file · { $elapsed }
find-none = nessun risultato
find-stopped = fermato dopo { $files } file
find-hint = ↑↓ scegli · Invio vai · F3 visualizza · F4 modifica · F5 nel pannello · Esc ferma
find-hint-done = ↑↓ scegli · Invio vai · F3 visualizza · F4 modifica · F5 nel pannello · Esc chiudi
find-panelised = { $count } risultati nel pannello
find-needs-mask = serve una maschera: `*` vuol dire tutti i file
find-bad-size = `{ $text }` non è una dimensione — { $error }

# ------------------------------------------------- replace across files
replace-title = Sostituisci nei file
replace-needle = Cerca
replace-with = Sostituisci con
replace-case = Distingui maiuscole
replace-words = Solo parole intere
replace-pattern = Il testo sopra è un'espressione regolare
replace-hex = Entrambi sono byte esadecimali
replace-scope = { $count } file selezionati
replace-needs-needle = non c'è niente da cercare
replace-confirm-title = Sostituzione
replace-confirm-body = Cambierebbero { $count } occorrenze in { $files } file.
replace-nothing = niente da sostituire: nessun file cambierebbe
replace-done = { $count } occorrenze sostituite in { $files } file

# ── archivi (SPEC 04 §4) ────────────────────────────────────────────────────────────────
arc-writing-back = { $name } torna dentro l'archivio
arc-move-out = per portare qualcosa fuori da un archivio, copialo con F5
arc-add-files-only = uno per uno entrano solo i file; Shift+F1 ci mette una cartella intera

rename-title = Rinomina più file
rename-name = Nome
rename-ext = Estensione
rename-search = Cerca
rename-replace = Sostituisci con
rename-regex = Espressione regolare ($1 nella sostituzione)
rename-case = Lettere
rename-case-same = come sono
rename-case-lower = minuscole
rename-case-upper = MAIUSCOLE
rename-case-title = Ogni Parola Maiuscola
rename-case-sentence = Solo la prima lettera
rename-counter = Contatore: inizio, passo, cifre
rename-fields = [N] nome  [E] estensione  [N1-3] parte  [C] contatore  [d] [t] data, ora  [P] cartella
rename-not-in-archive = più file si rinominano in una cartella, non dentro un archivio: lì F6 rinomina una voce
rename-bad-counter = il contatore è fatto di tre numeri interi, inizio, passo, cifre: { $counter } non lo è
rename-cannot = impossibile rinominare: { $why }
rename-problem-empty = non resta nessun nome
rename-problem-invalid = non è un nome che un file possa avere
rename-problem-twice = anche un altro file prende questo nome
rename-problem-exists = c'è già un file con questo nome
rename-more = … e altri { $count }
rename-blocked =
    { $count ->
        [one] un file non può prendere il nuovo nome: nessuno viene rinominato finché non può
       *[other] { $count } file non possono prendere il nuovo nome: nessuno viene rinominato finché non possono
    }
rename-summary = cambiano { $count } su { $total }
rename-nothing = nessun nome cambia
rename-nothing-to-undo = non c'è nessuna rinomina multipla da annullare
rename-done =
    { $count ->
        [one] un file rinominato · si annulla dal menu File
       *[other] { $count } file rinominati · si annullano dal menu File
    }
rename-undone =
    { $count ->
        [one] rimesso un nome
       *[other] rimessi { $count } nomi
    }
pack-title = Aggiungi all'archivio
pack-name = Archivio
pack-format = Formato
pack-level = Compressione
pack-solid = Blocchi solidi (7z: più piccolo, più lento per un file solo)
pack-delete-after = Elimina i file dopo l'archiviazione
pack-level-normal = normale
pack-level-fast = veloce
pack-level-best = massima
pack-scope = { $count } file selezionati
pack-needs-name = l'archivio ha bisogno di un nome
pack-format-read-only = { $format } qui si legge, non si scrive: scegli un altro formato o un altro nome
pack-single-one-file = un { $format } contiene un solo file: scegline uno, oppure usa { $tar } per una cartella o più file
unpack-title = Estrai dall'archivio
unpack-to = Estrai in
unpack-scope = da { $name }
unpack-not-an-archive = non è un archivio che sappiamo leggere

# ── i pannelli speciali (SPEC 02 §7) ────────────────────────────────────────────────────
panel-quick-view = Vista rapida
panel-info = Informazioni
panel-tree = Albero
compare-done = { $left } a sinistra, { $right } a destra sono diversi
cmp-subdirs = Entra nelle sottocartelle
cmp-depth = Fin dove scendere (0 = fino in fondo)
cmp-trees-title = Differenze
cmp-trees-working = confronto gli alberi: { $seen } file, { $read } letti
cmp-trees-done = { $differ } differenti, { $left } solo a sinistra, { $right } solo a destra, su { $pairs } coppie
cmp-trees-same = i due alberi sono uguali ({ $pairs } coppie, { $same } verificate)
menu-duplicates = Trova duplicati
dup-title = File duplicati
dup-working = cerco i duplicati: { $seen } file, { $hashed } letti
dup-done = { $groups } gruppi di copie, { $files } file, { $wasted } sprecati
dup-none = qui niente è copia di qualcos'altro ({ $seen } file)
dup-stopped = fermato dopo { $seen } file
dup-partial = fermato prima della fine
cmp-title = Confronto
cmp-case = Distingui maiuscole e minuscole nei nomi
cmp-size = Una dimensione diversa è una differenza
cmp-time = Una data diversa è una differenza
cmp-seconds = Date entro tanti secondi sono lo stesso momento
cmp-contents = Leggi i byte
cmp-when-time = Leggili solo dove le date sono diverse
cmp-fragment = Leggi solo i primi tanti KiB (0 = tutto)
cmp-ignore-eol = I soli fine riga non sono una differenza
cmp-selected = Solo quello che è selezionato
cmp-stop = Fermati alla prima differenza
cmp-newer = Seleziona solo la copia più recente
menu-compare-setup = Confronto avanzato
compare-contents-eol-ignored = { $count } differiscono solo per i fine riga, ignorati
compare-contents-trusted = { $count } considerati uguali senza leggerli
compare-contents-working = Confronto del contenuto: { $done } di { $total }
compare-contents-done = { $differ } coppie su { $pairs } sono diverse
compare-contents-same = tutte le { $pairs } coppie sono identiche
compare-contents-none = nessun file ha lo stesso nome da entrambe le parti
compare-contents-local = il confronto per contenuto richiede entrambi i pannelli su un filesystem locale
compare-contents-eol = { $count } solo nei fine riga
compare-contents-only = { $count } presenti da una parte sola
compare-contents-unread = { $count } non leggibili
compare-contents-stopped = confronto interrotto
quick-view-directory = { $name } è una directory — F3 la misura
quick-view-not-here = i byte non sono qui: prima F3 li estrae
quick-view-reading = lo leggo dal contenitore…
info-path = Percorso
info-kind = Tipo
info-kind-local = una directory su questa macchina
info-kind-remote = su { $host }
info-kind-archive = dentro { $name }
info-kind-list = un elenco di file
info-device = Disco
info-folder = Cartella
info-device-value = { $total }, { $free } liberi, cluster da { $cluster }
info-slack = Spreco
info-filesystem = Filesystem
info-mount = Montato
info-git = Repository
info-git-clean = come nell'indice
info-git-differing = { $count } su { $tracked } diversi dall'indice
info-git-uncounted = non contati
info-git-merge = merge in corso
info-git-rebase = rebase in corso
info-git-cherry-pick = cherry-pick in corso
info-git-revert = revert in corso
info-git-bisect = bisect in corso
info-memory = Memoria
info-memory-value = { $free } liberi su { $total }
info-memory-total = { $total }
info-contents = Contiene
info-contents-value = { $files } file, { $dirs } directory, { $bytes }
info-selected = Selezionati
info-selected-value = { $count } file, { $bytes }
info-cursor = Cursore
info-size = Dimensione
info-modified = Modificato
info-description = Descrizione
key-mark = Marca
key-asm = Asm
key-block = Blocco
key-screens = Schermi
key-site-edit = ModSes
key-site-new = NuovSes
key-site-forget = CancSes
key-ai-edit = Modif
key-ai-new = Nuovo
key-ai-remove = Togli
key-ai-forget = Togli
key-ai-threads = Storia
hex-needs-a-file = questo buffer non ha un file da cui leggere i byte
hex-save-first = salva prima: i due editor non possono tenersi le modifiche a vicenda

# ── operazioni sui blocchi dell'editor esadecimale (SPEC 05 §2.6) ───────────────────────
hex-block-title = Blocco
hex-op-write = Scrivi i { $size } in un file
hex-op-read = Leggi un file a { $at }
hex-op-insert = Inserisci byte a zero a { $at }
hex-op-copy = Copia byte da un altro punto a { $at }
hex-op-move = Sposta byte da un altro punto a { $at }
hex-op-fill = Riempi i { $size } con un byte
hex-op-xor = XOR dei { $size } con una chiave
hex-op-delete = Elimina i { $size } — da { $was } a { $becomes }
hex-write-title = Scrivi il blocco in
hex-read-title = Quale file leggere
hex-fill-title = Con quale byte riempire (hex)
hex-xor-title = Con quale chiave fare XOR (hex)
hex-insert-title = Quanti byte a zero
hex-copy-title = Copia da dove — offset e lunghezza (hex)
hex-move-title = Sposta da dove — offset e lunghezza (hex)
hex-not-hex = non è una sequenza di cifre esadecimali
hex-not-a-count = non è un numero di byte
hex-not-a-range = non è un offset con una lunghezza in esadecimale
hex-range-outside = l'intervallo è fuori dal file ({ $size })
hex-move-into-itself = un blocco non si può spostare dentro se stesso
hex-filled = { $size } riempiti
hex-xored = XOR su { $size } — non è cifratura
hex-written = { $size } scritti in { $name }
hex-read-done = { $size } letti da { $name }
hex-inserted = inseriti { $size } di zeri
hex-deleted = eliminati { $size }
hex-device = { $name }: dispositivo da { $size }, aperto in sola lettura
asm-title = Assembla a { $at } ({ $arch })
asm-no-arch = { $arch } non è un'architettura che sappiamo assemblare
asm-written = { $text } — { $bytes }
asm-written-longer = { $text } — { $bytes } ({ $grew } byte in più)
screens-title = Schermi
screens-panels = Pannelli
quit-title = Uscire da FinalCommander
quit-body = Uscire?
screens-quit-title = Modifiche non salvate
screens-quit-body = Questi schermi hanno modifiche non scritte:
macro-recording = Registrazione macro · Ctrl+. la ferma
macro-empty = non è stato registrato niente
macro-dropped = registrazione buttata
macro-key-title = Quale tasto
macro-key-body = { $steps } passi registrati. Premi il tasto a cui la macro risponderà, o Esc per buttarla.
macro-describe = A cosa serve la macro su { $key }
macro-saved = macro su { $key } salvata, { $steps } passi
macro-none = nessuna macro registrata · Ctrl+. ne registra una
macro-list-title = Macro
macro-play-title = Come deve essere eseguita
macro-play-once = Una volta, da dove è il cursore
macro-play-each = Una volta per ogni file selezionato
macro-sure-title = Eseguire la macro
macro-sure-body = La macro su { $key } copia, sposta, elimina o sovrascrive. Eseguirla?
macro-too-deep = una macro non può richiamare se stessa all'infinito
plugin-list-title = Comandi dei plugin
plugin-none-title = Nessun plugin installato
plugin-none-open = Apri la cartella dei plugin ({ $dir })
plugin-none-help = Come funzionano i plugin, e dove trovarne
plugin-help-heading = Plugin
plugin-why-off = spento in Opzioni → Configurazione plugin
plugin-why-panel = solo nei pannelli
plugin-why-viewer = solo nel visualizzatore
plugin-why-editor = solo nell'editor
plugin-why-local = serve una cartella sui dischi di questa macchina
plugin-why-files = serve un file sotto il cursore o selezionato
plugin-why-masks = solo per { $masks }
plugin-why-bad-mask = la sua maschera è sbagliata: { $error }
plugin-why-here = serve { $names } in questa cartella
plugin-why-inside = serve { $names } qui o in una cartella sopra
plugin-cannot = { $label }: { $why }
plugin-running = { $label }…
plugin-on-selected = su { $count } file selezionati
plugin-failed = { $id }: { $why }
plugin-unknown-command = un plugin ha chiesto `{ $id }`, che non è un comando
hex-copied = { $size } copiati da { $from }
hex-moved = { $size } spostati da { $from }
menu-calculator = Calcolatrice
menu-terminal = Terminale
calc-title = Calcolatrice
calc-decimal = decimale
calc-hex = esadec.
calc-octal = ottale
calc-binary = binario
calc-characters = caratteri

# The archive commands (Shift+F3) and the two parts of the order that are not the key.
arc-commands-title = Comandi archivio
arc-password = Password per { $name }
arc-op-test = Verifica { $name }
arc-op-extract-here = Estrai { $name } qui
arc-op-extract-to = Estrai { $name } in…
arc-op-delete = Elimina { $name }
arc-op-add = Aggiungi file a un archivio…
job-test = Verifica archivio
msg-dirs-first-on = prima le cartelle
msg-dirs-first-off = cartelle insieme ai file
msg-selected-first-on = prima i file selezionati
msg-selected-first-off = file selezionati in ordine

# The change-drive dialog (Alt+F1, Alt+F2): the type column, and its footer.
drive-fixed = Disco
drive-removable = Rimovibile
drive-optical = Ottico
drive-network = Rete
drive-memory = Memoria
drive-home = Home
drive-connection = Connessione
drive-objects = Object store
drive-netbox = NetBox: sessioni salvate
drive-processes = Elenco processi
drive-temp = Pannello temporaneo
temp-added = { $count } nel pannello temporaneo
proc-none = qui l'elenco dei processi non si legge
drive-programs = Programmi installati
drive-services = Servizi
svc-none = questa macchina non ha un gestore di servizi a cui chiedere
temp-not-a-file = le righe qui non sono file: non c'è niente da cancellare
svc-card = Servizio
svc-card-id = Nome
svc-card-name = Mostrato come
svc-card-state = Stato
svc-card-description = Descrizione
svc-card-pid = Processo
svc-state-running = in esecuzione
svc-state-stopped = fermo
svc-state-failed = fallito
svc-state-other = altro
svc-start-automatic = automatico
svc-start-manual = manuale
svc-start-disabled = disattivato
svc-start-unknown = —
svc-card-start = Avvio
key-service-start-type = TipoAvv
svc-start-title = Quando parte { $name }
svc-start-hint = Invio: imposta; non avvia né ferma nulla · Esc
svc-start-set = { $name }: d'ora in poi avvio { $start }
key-service-start = Avvia
key-service-restart = Riavvia
key-service-stop = Ferma
svc-ask-stop = Fermare { $name }?
svc-ask-restart = Riavviare { $name }?
btn-service-stop = Ferma
btn-service-restart = Riavvia
svc-working = { $name }: sto chiedendo al sistema…
svc-started = { $name } avviato
svc-stopped = { $name } fermato
svc-restarted = { $name } riavviato
svc-needs-root = { $name }: questo richiede root — il programma non lo chiederà al posto tuo
svc-failed = { $name }: { $error }
drive-startup = Avvio automatico
startup-none = non parte niente all'accesso che questo programma veda
startup-on = attivo
startup-off = disattivo
startup-card = Parte all'accesso
startup-card-name = Nome
startup-card-state = Stato
startup-card-command = Comando
startup-card-source = Proviene da
startup-card-file = File
startup-card-publisher = Editore
startup-card-owner = Appartiene a
startup-card-machine = la macchina — cambiarlo può richiedere amministratore o root
key-startup-toggle = On/Off
startup-enabled = { $name } partirà all'accesso
startup-disabled = { $name } non partirà all'accesso
startup-removed = { $name } rimosso
startup-needs-root = { $name }: appartiene alla macchina — cambiarlo richiede amministratore o root, che questo programma non chiederà
startup-cannot = { $name }: il sistema non ha modo di farlo qui
startup-failed = { $name }: { $error }
startup-ask-remove = Togliere { $name } da ciò che parte all'accesso?
startup-remove-note = Disattivarlo con F8 lo tiene, per rimetterlo dopo; questo lo toglie.
startup-no-file = { $where } è nel registro e non ha un file da modificare
prog-none = qui non c'è nulla che dica cosa è installato
prog-card = Programma installato
prog-no-uninstall = nulla dice come rimuovere { $name }
prog-uninstall-ready = il comando che rimuove { $name } è sulla riga di comando, non eseguito
prog-card-name = Nome
prog-card-version = Versione
prog-card-publisher = Produttore
prog-card-size = Spazio su disco
prog-card-installed = Installato
prog-card-location = Cartella
prog-card-uninstall = Si rimuove con
drive-sockets = Elenco socket
sock-none = non c'è nulla in ascolto, o la tabella non è leggibile
sock-no-process = nessuno dice quale processo tiene questa socket
proc-card = Processo
proc-gone = { $name } non è più in esecuzione
proc-card-name = Nome
proc-card-pid = PID
proc-card-parent = Padre
proc-card-user = Utente
proc-card-state = Stato
proc-card-threads = Thread
proc-card-memory = Memoria
proc-card-mapped = Mappata
proc-card-bits = Architettura
proc-card-started = Avviato
proc-card-exe = Eseguibile
proc-card-cwd = Cartella
proc-card-command = Riga di comando
proc-card-group = Gruppo
proc-card-sid = SID
proc-card-priority = Priorità
proc-card-session = Sessione
proc-card-uptime = In esecuzione da
proc-card-cpu-user = Tempo di CPU, suo
proc-card-cpu-kernel = Tempo di CPU, nel kernel
proc-card-handles = Handle aperti
proc-card-faults = Page fault
proc-card-private = Memoria privata
proc-card-swap = In swap
proc-card-io-read = Letti
proc-card-io-write = Scritti
proc-card-memory-peak = Picco working set
proc-card-private-resident = Working set privato
proc-card-swap-peak = Picco file di paging
proc-card-virtual = Memoria virtuale
proc-card-virtual-peak = Picco memoria virtuale
proc-card-paged-pool = Pool paginato
proc-card-nonpaged-pool = Pool non paginato
proc-card-io-other = Altro I/O
proc-card-io-read-ops = Operazioni di lettura
proc-card-io-write-ops = Operazioni di scrittura
proc-card-io-other-ops = Altre operazioni
proc-kill-title = Termina processo
proc-kill-ask = Terminare { $name } [{ $pid }]? Quello che non ha salvato va perso.
proc-killing = Termino { $name }…
proc-killed = { $name } terminato
proc-kill-failed = { $name } non si può terminare: { $why }
proc-card-env = Ambiente
proc-card-modules = Moduli caricati
proc-card-version = Versione
proc-card-description = Descrizione
drives-hint = ↑↓ scegli · 0-9 pannelli · Ctrl+1..9 colonne · F9 tutte · Ctrl+R rileggi
drives-title = Cambio disco: cosa mostrare
drives-col-type = il tipo
drives-col-device = il dispositivo
drives-col-label = l'etichetta
drives-col-fs = il filesystem
drives-col-size = le dimensioni
drives-col-removable = i dischi rimovibili
drives-col-panels = i pannelli che non sono dischi
drives-col-optical = i lettori ottici
drives-col-network = le condivisioni di rete
drives-shown = mostro { $what }
drives-hidden = nascondo { $what }
drives-reread = dischi riletti
bookmarks-hint = Invio vai · Ins aggiungi · Canc togli · F4 rinomina · Esc chiudi

# The search dialog (F7), which asks the whole question in one place.
search-title = Cerca
search-for = Cerca
search-mode = Come
search-mode-text = testo
search-mode-hex = hex
search-mode-regex = espressione regolare
search-case = Maiuscole/minuscole
search-words = Solo parole intere
btn-find-next = Trova successivo
btn-find-prev = Trova precedente
help-chapter-about = Che cos'è
help-chapter-panels = I pannelli
help-chapter-files = File: copia, spostamento, ricerca, archivi
help-chapter-viewer = Il visualizzatore
help-chapter-editor = L'editor, il riquadro esadecimale e l'assemblatore
help-chapter-network = I server
help-chapter-config = Configurazione, tasti e colori
help-chapter-keys = I tasti, come sono assegnati ora
help-chapter-commands = Tutti i comandi, con i loro tasti
help-chapter-options = Tutte le impostazioni, con il loro valore
help-here-panels = I pannelli
help-here-viewer = Il visualizzatore
help-here-editor = L'editor
help-here-hex = L'editor esadecimale
help-here-dialog = Questo dialogo
help-in-english = Questo capitolo non è ancora tradotto nella tua lingua, quindi segue in inglese. I tasti e le impostazioni di cui parla sono gli stessi in ogni lingua.
help-here-topics = Altro su questa schermata — Invio mostra questi argomenti nell'indice
help-about-byline = FinalCommander { $version } — di Matteo Baccan
key-ok = OK
key-cancel = Annulla
key-dialog-move = Sposta
key-tree = Albero
key-config = Config
browse-local-only = un file si sceglie da questa macchina; un percorso su un server si scrive, e Tab lo completa
key-browse = Sfoglia
table-prompt-filter = Righe che contengono
table-sorted = ordinate per { $column }
table-sorted-back = ordinate per { $column }, al contrario
table-unsorted = di nuovo nell'ordine del file
table-filtered = restano { $rows } righe
table-unfiltered = tutte le righe di nuovo
table-marked-only = solo le righe marcate: { $rows }
table-none-marked = nessuna riga è marcata
table-cut-sorted = delle prime { $rows } righe, che sono tutte quelle lette
table-too-many = troppi record per ordinarli o filtrarli qui
table-copied =
    { $rows ->
        [one] una riga negli appunti
       *[other] { $rows } righe negli appunti
    }
table-headed = la prima riga è l'intestazione
table-not-headed = la prima riga è un dato: le colonne si chiamano col loro numero
table-named-fields = questo formato dà un nome ai suoi campi: non c'è intestazione da indovinare
table-sheet = foglio { $at } di { $count }: { $name }
table-one-sheet = questa non è una cartella di lavoro con più di un foglio

# Splitting and combining (SPEC 03 §9)
split-title = Dividi il file
split-target = In
split-size = Ogni pezzo
split-size-hint = 1440K, 700M, 4G — l'ultimo pezzo è quello che resta
split-count = Oppure in
split-count-hint = pezzi — un numero qui vale più della dimensione
split-bad-count = { $count } non è un numero di pezzi: due o più
split-local-file = Dividere e unire funzionano su un file di questa macchina
split-bad-size = «{ $size }» non è una dimensione: scrivila come 700M o 4G
combine-not-a-piece = Non è un pezzo: i pezzi di un file diviso finiscono in .001, .002, … o hanno un .crc
pieces-working = Divisione o unione: { $done } di { $total }
pieces-cancelled = Fermato, e quello che era stato scritto è stato tolto
split-done = { $parts } pezzi scritti, con { $list } accanto
combine-done-checked = { $name } unito da { $parts } pezzi, { $bytes }, e corrisponde al suo .crc
combine-done-unchecked = { $name } unito da { $parts } pezzi, { $bytes } — non c'era un .crc con cui controllarlo
pieces-failed = Non fatto: { $error }

# The branch view (SPEC 02 §3d)
branch-reading = Lettura di tutti i file sotto { $path }…
branch-title = Ramo: { $path }
branch-done = { $count } file, da tutte le cartelle qui sotto · Ctrl+Alt+B torna indietro
branch-truncated = { $count } file, e la lettura si è fermata lì: il ramo è più grande di quanto una lista possa servire
branch-not-here = La vista a ramo è di una cartella, e questo pannello è una lista

## The release check (SPEC 11 §5).
menu-check-update = &Verifica aggiornamenti
opt-update-check = Cerca una nuova versione una volta al giorno
btn-open-page = Apri la pagina
update-checking = Chiedo a GitHub l'ultima versione…
update-title = Aggiornamenti
update-available = È uscito FinalCommander { $version } (questo è il { $current }).
update-available-status = È uscito FinalCommander { $version }: Opzioni → Verifica aggiornamenti
update-current = Questa è l'ultima versione, la { $version }.
update-failed = Impossibile chiedere l'ultima versione: { $why }

## Duplicate files (SPEC 06 §13).
menu-dupes = Trova file duplicati
dupes-title = File duplicati
dupes-recursive = Cerca nelle sottocartelle
dupes-min-size = File più piccolo
dupes-min-size-hint = Una dimensione come la scrivono i filtri: 1, 100K, 5M. I file vuoti non sono mai confrontati.
dupes-select = Seleziona tutte le copie tranne la più vecchia
btn-search = Cerca
dupes-not-here = La ricerca dei duplicati parte da una cartella o da ciò che è selezionato.
dupes-bad-size = Non è una dimensione: { $size }
dupes-looking = Cerco i file duplicati…
dupes-progress = Duplicati: passo { $pass } di 3, { $done }/{ $total }
dupes-none = Nessun duplicato fra { $count } file.
dupes-panel = Duplicati: { $groups } gruppi
dupes-done = { $groups } gruppi di duplicati, { $size } nelle copie.
dupes-truncated = Interrotta: { $groups } gruppi finora, { $size } nelle copie.

## SQLite queries (SPEC 04 §4b).
sql-empty = Scrivi una query dopo sql:, per esempio sql: SELECT * FROM t
sql-no-database = sql: vuole un database SQLite: entraci, o metti il cursore su uno.
sql-running = Eseguo la query…
sql-failed = La query non è riuscita: { $why }

## Asking a language model (SPEC 06 §14).
ai-none = Nessun servizio AI configurato: aggiungi un blocco [[ai]] a fcmd.toml (name, url, model, api, token_env).
ai-title = Chiedi a un'AI
ai-no-thread = nessuna risposta da continuare: chiedi prima con `ai:`, o metti il cursore su una nella cartella delle risposte
ai-nothing-to-explain = niente da spiegare qui: apri un file nel visualizzatore o nell'editor, oppure chiedi subito dopo un comando fallito
ai-explain-question = Che cos'è questo, da { $name }? Spiegalo in breve.
ai-tokens = { $in } token in entrata, { $out } in uscita
ai-none-panel = Ancora nessun servizio AI — F7 ne aggiunge uno
ai-service-removed = { $name } tolto
ai-probing = Login su { $name } a { $host }…
ai-probe-ok = { $host } ha risposto HTTP { $status } in { $ms } ms, { $models } modelli — scrivi una domanda e premi Invio
ai-probe-no-model = (il modello { $model } non è tra questi)
ai-row-context = contesto
ai-row-conversation = conversazione
ai-session-title = AI: { $name } · { $model } — { $files } file nel contesto
ai-context-added = { $count ->
        [one] Un file
       *[other] { $count } file
    } nel contesto
ai-context-nothing = Niente da aggiungere: nel contesto vanno solo file su questo disco
ai-command-ready = il comando è sulla riga — leggilo prima di premere Invio
ai-commit-question = Scrivi un messaggio di commit per le modifiche in staging.
ai-staged-diff = il diff in staging
ai-send-diff = Il diff in staging va a { $host }
ai-send-files = { $count } file, { $size }, saranno inviati a { $host } con la domanda.
ai-asking = Chiedo a { $name }…
ai-busy = { $name } sta pensando… { $secs }s · Esc interrompe
ai-conversation-new = Nuova conversazione: la prossima domanda la apre.
ai-live-empty = Scrivi una domanda sulla riga di comando: va a { $name }, e la conversazione si vede qui man mano.
ai-failed = L'AI non ha risposto: { $why }
ai-stopped = interrotta: la domanda a { $name } è stata lasciata cadere, e non è stato scritto nulla
ai-context-title = File nel contesto
ai-context-all = Tutti
ai-context-dropped = { $count ->
        [one] un file tolto dal contesto
       *[other] { $count } file tolti dal contesto
    }
ai-context-hint = Enter o Canc: lo toglie dal contesto — il file resta sul disco · F3: che cosa parte · Esc
ai-threads-title = Conversazioni
ai-threads-hint = Enter: continua questa conversazione · Esc
ai-thread-resumed = si continua { $name }
ai-next-estimate = prossima ≈ { $tokens }
ai-next-over = prossima ≈ { $tokens }, più di quanto il modello contiene
ai-send-estimate = Circa { $tokens } token in tutto, con la conversazione fin qui.
ai-send-estimate-of = Circa { $tokens } token in tutto, con la conversazione fin qui, sui { $max } che il modello contiene.
ai-send-over = Circa { $tokens } token in tutto: più dei { $max } che il modello contiene, e l'inizio potrebbe essere tagliato. F8 toglie un file.
ai-send-question = La domanda va a { $host }.
btn-send = Invia

## Git (SPEC 06 §15).
menu-git = Git
git-title = Git
git-status = Cosa è cambiato
git-log = Il log
git-blame = Blame di { $name }
git-branches = Branch
git-local-only = git lavora su una cartella di questo disco.
git-running = Chiedo a git…
git-failed = git: { $why }
git-clean = Non è cambiato niente.
git-status-title = Cambiati: { $staged } in staging, { $unstaged } no
git-side-conflict = conflitto
git-side-staged = in staging
git-side-changed = non in staging
git-side-untracked = non tracciato
git-kind-modified = modificato
git-kind-added = nuovo
git-kind-deleted = cancellato
git-kind-renamed = rinominato
git-kind-copied = copiato
git-kind-type = tipo cambiato
git-kind-conflict = da risolvere
git-as-tree = Mostra le modifiche ad albero
git-as-list = Mostra le modifiche come lista
git-version-head = ultimo commit
git-version-index = in staging
git-version-disk = su disco
git-discard-title = Scarta le modifiche
git-discard-body = Buttare via le modifiche di { $count ->
        [one] un file
       *[other] { $count } file
    }?
git-discard-worktree = come nell'indice:
git-discard-both = come nell'ultimo commit:
git-discard-added = fuori dall'indice, resta su disco:
git-discard-trash = nel cestino:
git-discard-warning = Quello che torna come nell'indice o nell'ultimo commit non si può annullare.
git-hint = Invio: scegli · Esc: chiudi

## The editor's character list and word completion.
charmap-title = Caratteri
charmap-hint = Scrivi per restringere (un carattere o il codice, U+00E9) · Invio: inserisci · Esc: indietro
editor-no-completion = Nessun'altra parola del file comincia così.

## A stored session's address, copied (NetBox's Generate URL).
net-url-copied = Copiato { $url }

## The system log (SPEC 06 §16).
menu-syslog = Log di sistema
syslog-reading = Leggo il log di sistema…

## Deleting lines by pattern (FAR #10).
editor-prompt-delete-matching = Togli le righe che corrispondono (! davanti: tieni solo quelle)
editor-lines-deleted = Righe tolte: { $count }

## The copy dialog's size policy (FAR #493).
copy-conflict-size = sovrascrivi se la dimensione è diversa

# Copy dialog: what an error does (FAR's issue #597)
copy-on-error = Se uno non si può copiare
copy-error-ask = Chiedi
copy-error-skip = Saltalo e prosegui
copy-error-stop = Ferma la copia

# Attributes dialog: the times copied from one file to another (FAR's issue #241)
attr-times-copied = Orari copiati: Ctrl+Shift+V li mette nel dialogo di un altro file
attr-times-none = Niente da incollare: prima Ctrl+Shift+C nel dialogo di un file
attr-times-pasted = Orari incollati: OK li imposta

# Editor: replacements kept by name and recent ones (FAR's issue #282)
replace-tpl-title = Sostituzioni
replace-tpl-hint = Enter la esegue · Ins tiene una recente con un nome · Del dimentica una tenuta · Esc
replace-tpl-name = Tieni questa sostituzione come
replace-tpl-kept = Tenuta come {$name}
replace-tpl-empty = Ancora nessuna sostituzione: prima Ctrl+F7

# Panel settings: a view and a sort per folder (FAR's issue #389)
opt-remember-view = Ogni cartella tiene la sua vista e il suo ordinamento

# Session editor: a cap on a copy's speed to or from the site
site-max-kbps = Limite di velocità, KB/s (vuoto: nessuno)

# Session editor: IMAP, read only
site-protocol-imap = IMAP (posta, sola lettura)
site-protocol-imaps = IMAPS (posta su TLS, sola lettura)
site-protocol-link = Link (un altro FinalCommander, rete locale)
site-link-note = Link: l'host è l'ID dell'altra macchina, l'utente la cartella che condivide (vuoto: la prima); con “ask” la password è il suo PIN; su un'altra rete, usa come host il suo indirizzo IP

# The AI services as a list, like the sessions
ai-services-title = Servizi AI
ai-services-hint = Enter: quello a cui chiede ai: · Ins nuovo · F4 modifica · Canc elimina · Esc
ai-service-title = Servizio AI
ai-field-name = Nome
ai-field-api = Protocollo
ai-field-url = Indirizzo
ai-field-model = Modello
ai-field-token-env = Chiave nella variabile
ai-field-token-note = Vuoto: la chiave si chiede una volta per sessione e non si scrive da nessuna parte.
ai-field-system = Cosa gli si dice prima
ai-service-incomplete = Un servizio vuole un nome e un indirizzo
ai-service-default = ai: ora chiede a {$name}
ai-key-prompt = La chiave per {$name} (tenuta fino all'uscita)
ai-api-openai = OpenAI e compatibili
ai-api-anthropic = Anthropic
ai-api-ollama = Ollama (su questa macchina)
menu-ai = Servizi AI

# The secrets file
vault-password = La password del file dei segreti di fcmd
vault-new = Tieni questa chiave nel file cifrato dei segreti di fcmd: scegli la sua password (vuoto: solo per questa sessione)
vault-refused = Il file dei segreti non si è aperto: {$why}

# I programmi esterni
drive-tools = Programmi esterni
drive-ai = AI
drive-git = Git
tools-found = trovato
tools-missing = non installato
tools-summary = { $found } programmi esterni trovati su { $total }; F3 dice a cosa serve ciascuno, F4 installa uno che manca
tools-card = Programma esterno
tools-card-program = Programma
tools-card-where = Dove
tools-card-version = Versione
tools-card-for = Serve per
tools-card-install = Per installarlo
tools-card-why = Perché fcmd lo esegue invece di farlo da sé: F1, "Programmi esterni".
tools-install-any = installa il pacchetto che fornisce { $name } e controlla che sia nel PATH
tools-already = { $name } c'è già
tools-for-archives = archivi: { $what }
tools-for-decompile = Shift+F6 nel visualizzatore su { $what }
tools-for-git = il pannello Git (Ctrl+Alt+G) e il ramo nel prompt
tools-for-video = i fotogrammi di un video nel visualizzatore e nella vista rapida (F3, Ctrl+Q)
tools-for-sound = ascoltare un suono nel visualizzatore (p)
tools-for-open = aprire un link nel browser
tools-for-syslog = Comandi → Log di sistema
tools-for-services = il pannello dei servizi
tools-card-site = Sito
tools-no-package = Nessun gestore di pacchetti di questa macchina risulta avere { $name }. Apro la sua pagina di download?
tools-install-ask = Installo { $name } eseguendo, in un terminale:
tools-install-how = Nel terminale sudo può chiederti la password. Ctrl+Alt+E torna ai pannelli, e Ctrl+R in questo pannello controlla di nuovo.
tools-install-else = Se non riesce: { $url }
tools-install-failed = fcmd: { $name } non è stato installato. Scaricalo da { $url }
tools-installing = installazione di { $name } in un terminale: Ctrl+Alt+E torna ai pannelli, Ctrl+R lì controlla di nuovo
btn-install = Installa

# Configurazione dei plugin
plugins-config-title = Plugin
plugins-config-hint = Invio: attiva o disattiva · F3 cos'è e cosa porta · Esc
plugins-broken = non caricato — F3 dice perché
plugins-cannot-toggle = un plugin che non si è caricato non si può attivare: F3 dice cosa non va
plugins-on = { $id } è attivo: i suoi comandi sono già in Ctrl+Shift+F11
plugins-on-restart = { $id } è attivo: i suoi comandi sono già in Ctrl+Shift+F11, il resto che porta dal prossimo avvio
plugins-off = { $id } è disattivato: i suoi comandi sono usciti da Ctrl+Shift+F11
plugins-off-restart = { $id } è disattivato: i suoi comandi sono usciti da Ctrl+Shift+F11, il resto che porta va via al prossimo avvio
plugins-state-on = attivo
plugins-state-off = disattivato
plugins-card-id = Id
plugins-card-name = Nome
plugins-card-version = Versione
plugins-card-author = Autore
plugins-card-about = Descrizione
plugins-card-dir = Cartella
plugins-card-state = Stato
plugins-card-brings = Porta
plugins-card-commands = Comandi (Ctrl+Shift+F11):
plugins-card-notes = Detto durante il caricamento:
plugins-none = nessun plugin trovato · stanno in { $dir }, una cartella ciascuno con un plugin.toml

# The git panel
git-file-log = Il log di { $name }
git-commit = Committa quello che è in staging…
git-pull = Pull
git-push = Push
git-pushing = Push in corso…
git-pulling = Pull in corso…
git-commit-prompt = Il messaggio del commit
git-commit-empty = Un commit vuole un messaggio.
git-already-on = { $branch } è il branch su cui sei.
git-switch-ask = Passo a { $branch }? I file su cui i due branch non sono d'accordo cambiano su disco.
git-done = git: { $said }
git-branches-title = Branch: { $count }
git-log-title = Log: { $count }
git-log-of-title = Log di { $of }: { $count }
git-browse = Sfoglia un ramo, un tag o un commit…
git-browse-prompt = Il ramo, il tag o il commit da sfogliare
git-tree-place = { $repo }@{ $ref } [{ $commit }, sola lettura] { $path }
git-tree-opened = { $ref } è il commit { $commit }: sola lettura, e resta questo commit se il ramo si sposta.
git-tree-read-only = Questo è un commit mostrato come file: si può leggere e copiare fuori, non modificare.
git-no-git = git non è installato, o non è nel PATH.
git-no-repo = { $path } non è dentro un repository Git.
git-no-ref = { $ref }: nessun ramo, tag o commit con questo nome.
git-bad-ref = «{ $ref }» non è un nome che un ramo, un tag o un commit possa avere.
btn-switch = Passa
key-git = Git
key-git-diff = Diff
key-git-stage = Stage
key-git-unstage = Unstage
key-git-discard = Scarta
key-git-commit = Commit
key-git-show = Mostra
key-git-log = Log
key-git-changes = Modif.
key-git-pull = Pull
key-git-push = Push
key-git-branches = Branch

undo-title = Annulla
btn-undo = Annulla
menu-undo = Annulla l'ultima operazione
menu-strip-meta = Togli i metadati dalle immagini…
undo-nothing = niente da annullare: nessuna copia, spostamento, cancellazione nel cestino o nuova cartella da quando il programma è partito
undo-copy =
    { $count ->
        [one] Manda nel cestino il file creato dalla copia:
       *[other] Manda nel cestino i { $count } file creati dalla copia:
    }
undo-move =
    { $count ->
        [one] Rimetti il file dov'era:
       *[other] Rimetti i { $count } file dov'erano:
    }
undo-trash =
    { $count ->
        [one] Recupera il file dal cestino:
       *[other] Recupera i { $count } file dal cestino:
    }
undo-mkdir = Togli la nuova cartella, se è ancora vuota:
strip-title = { $count ->
        [one] Metadati di un'immagine
       *[other] Metadati di { $count } immagini
    }
strip-all = Tutti — testo, EXIF, XMP, IPTC, commenti, C2PA
strip-ai = Solo quelli scritti da un modello — prompt, workflow, impostazioni
strip-camera = Tutti tranne l’EXIF della fotocamera e il copyright — niente GPS
strip-hint = Enter: li toglie; l'immagine non viene ricodificata, Ctrl+Alt+Z la rimette com'era · Esc
strip-nothing = nessun PNG, WebP o JPEG su questo disco selezionato o sotto il cursore
strip-done = { $count ->
        [one] un'immagine
       *[other] { $count } immagini
    } senza metadati ({ $blocks } blocchi tolti), { $clean } non ne avevano · Ctrl+Alt+Z le rimette com'erano
undo-restore = { $count ->
        [one] Rimetti l'immagine con i suoi metadati:
       *[other] Rimetti le { $count } immagini con i loro metadati:
    }
undo-done =
    { $count ->
        [one] un nome di nuovo dov'era
       *[other] { $count } nomi di nuovo dov'erano
    }
slow-drives = l'elenco dei dischi ha richiesto { $secs } s
slow-drives-late = l'elenco dei dischi ha aspettato { $secs } s: { $drives } non hanno risposto in tempo e sono mostrati senza dettagli — un disco di rete con il server spento?
slow-listing = leggere { $what } ha richiesto { $secs } s
# editor search and undo (0.41)
btn-find-all = Tutte le occorrenze
btn-replace-all = Sostituisci tutto
btn-replace-one = Sostituisci il prossimo
editor-replace-title = Sostituisci
editor-replace-style = Mantieni lo stile (foo → bar, Foo → Bar, FOO → BAR)
editor-replace-groups = In un’espressione regolare $1 e { "${name}" } sono ciò che un gruppo ha catturato, $$ un dollaro
editor-matches-title = Righe con `{ $query }`: { $count }
editor-matches-hint = Scrivi per restringere · Invio: vai alla riga · Esc: indietro


# sorting and extended attributes (0.41)
opt-sort-case = Maiuscole e minuscole nell'ordinamento
opt-sort-case-auto = come fa questo sistema
opt-sort-case-yes = distinguile
opt-sort-case-no = un solo alfabeto
copy-keep-xattrs = Conserva gli attributi estesi

# editor conversions, disk diff and guides (0.41)
editor-convert-title = Scrivi il file come
editor-convert-hint = Scrivi per restringere · Invio: converte (F2 lo scrive, Ctrl+Z lo annulla) · Esc: indietro
editor-convert-eol = Fine riga: { $eol }
editor-convert-bom-on = Byte order mark (BOM): scritto
editor-convert-bom-off = Byte order mark (BOM): non scritto
editor-convert-page = Tabella codici: { $page }
editor-converted-eol = { $name }: al prossimo salvataggio le righe finiranno con { $what }
editor-converted-bom-on = { $name }: il prossimo salvataggio scrive il byte order mark
editor-converted-bom-off = { $name }: il prossimo salvataggio non scrive il byte order mark
editor-converted-page = { $name }: il prossimo salvataggio scrive in { $what }
editor-convert-same = Il file è già scritto così
editor-convert-no-bom = { $page } non ha byte order mark: lo hanno solo UTF-8 e UTF-16
editor-convert-lossy = { $page } non può contenere tutti i caratteri di { $name }: nulla è stato cambiato
editor-convert-reread = Rileggi il file in un'altra code page…
editor-reread-title = Rileggi il file come
editor-reread-hint = Scrivi per restringere · Invio: rilegge il file in quella pagina · Esc: indietro
editor-reread-done = { $name }: riletto come { $page }
editor-reread-modified = { $name } ha modifiche non salvate: salvale (F2) o annullale (Ctrl+Z) prima di rileggerlo
btn-reload = Ricarica
btn-what-changed = Cosa è cambiato
editor-diff-buffer = nell'editor
editor-diff-hint = Questo confronto mostra soltanto cosa è cambiato — Esc torna alla domanda


# job journal and saved syncs (0.41)
journal-left = Copie lasciate a metà dall'ultima sessione: { $count } · Alt+Shift+F6 le elenca
journal-title = Job non finiti
journal-hint = Enter riprende · Canc scarta · Esc chiude
journal-none = Nessun job è rimasto a metà
journal-row = { $kind }: { $what } → { $target } · file fatti: { $done }
journal-row-unreadable = illeggibile: { $file } ({ $error })
journal-unreadable = { $file }: non è un giornale di job che questa versione sa leggere ({ $error }). Alt+Shift+F6 lo elenca, e Canc lì lo toglie
journal-resumed = Riprendo { $kind }: { $done } file erano già fatti
journal-discarded = Il job non finito è stato scartato, con quello che aveva scritto a metà
journal-cannot-resume = Quel giornale non si legge; Canc lo toglie
menu-jobs-left = Job non finiti
sync-report = Scrivi un resoconto in (un file)
sync-name = Salva questa coppia come (un nome)
sync-saved-button = Salvate…
sync-saved-title = Sincronizzazioni salvate
sync-saved-hint = Enter esegue · F4 modifica · Canc dimentica · Esc chiude
sync-saved-none = Nessuna sincronizzazione salvata: dalle un nome nel dialogo (Ctrl+Shift+Y)
sync-saved-removed = { $name } non è più salvata
sync-report-local = Il resoconto deve essere un file su questa macchina
sync-report-written = Il resoconto della sincronizzazione è in { $path }
sync-report-not-written = Non è stato possibile scrivere il resoconto in { $path }: { $error }
sync-report-title = Resoconto della sincronizzazione
sync-report-name = Nome: { $name }
sync-report-left = Sinistra: { $path }
sync-report-right = Destra: { $path }
sync-report-to-right = Copiati da sinistra → a destra: { $count }
sync-report-to-left = Copiati da destra → a sinistra: { $count }
sync-report-cut-right = Tolti a destra: { $count }
sync-report-cut-left = Tolti a sinistra: { $count }
sync-report-skipped = Lasciati stare benché diversi: { $count }
sync-report-failed = Falliti: { $count }
sync-report-stopped = Fermato a metà, quindi questi possono essere stati fatti oppure no: { $count }
sync-report-not-done = Non fatti, perché un passo precedente è fallito o è stato fermato: { $count }
menu-sync-saved = Sincronizzazioni salvate

# hex editor search
hex-replace-title = Sostituisci
hex-replace-with = Sostituisci con
btn-replace = Sostituisci
hex-replace-ask = Sostituire { $was } a { $at } con { $with }?
hex-replace-length = la sostituzione è lunga { $with } byte e la corrispondenza { $was }: sposterebbe tutto quello che segue — premi Ins per passare prima in inserimento

# pixels and video (0.41)
opt-viewer-pixels = Immagini
opt-viewer-pixels-auto = pixel veri dove il terminale li disegna
opt-viewer-pixels-kitty = protocollo grafico di kitty
opt-viewer-pixels-iterm = immagini in linea di iTerm2
opt-viewer-pixels-sixel = sixel
opt-viewer-pixels-off = sempre mezzi blocchi
video-needs-program = questo è un video ({ $what }): i suoi fotogrammi li disegna `{ $program }`, che su questa macchina non c'è — Shift+F11 legge comunque il contenitore
video-no-frame = nessun fotogramma da questo video: { $why }
video-playing = in riproduzione a { $fps } fotogrammi al secondo, senza audio — Spazio mette in pausa
video-paused = in pausa a { $at } — Spazio riprende, PagSu e PagGiù saltano di un decimo
video-ended = il video è finito — Spazio lo fa ripartire
sound-playing = in riproduzione con `{ $player }` — p mette in pausa, Shift+P ferma
sound-paused = in pausa a { $at } — p riprende
sound-stopped = il suono è stato fermato
sound-ended = il suono è finito — p lo fa ripartire
sound-needs-program = un suono si ascolta con `ffplay` (parte di ffmpeg) o con `mpv`, e su questa macchina non c'è nessuno dei due — Alt+F1, Programmi esterni, dice come installarli
sound-not-sound = questo file non è un suono da dare a un lettore
sound-not-local = si può ascoltare solo un file su questo disco: copialo qui prima
sound-failed = non è stato possibile ascoltare il suono: { $why }
sound-player-failed = `{ $player }` non è riuscito a riprodurre questo file


# finding things
menu-saved-searches = Ricerche salvate
drive-searches = Ricerche salvate
find-keys = F2 salva questa ricerca con un nome · F9 quelle salvate
find-save-name = Salva questa ricerca come
find-saved = ricerca salvata come { $name }
find-saved-none = nessuna ricerca salvata: F2 nella finestra di ricerca ne salva una
find-saved-title = Ricerche salvate — Invio apre, F4 modifica, Canc elimina
find-saved-running = ricerca di { $name }…
find-saved-gone = ricerca { $name } eliminata
find-loaded = ricerca { $name } caricata
find-fuzzy = Nome approssimato: le lettere qui sopra, in ordine, il migliore per primo
find-meta = Metadati (artist=bowie; camera=)
find-index = Chiedi all'indice del sistema invece di scorrere (può non vedere i file nuovi)
tools-for-index = l'indice che Alt+F7 può interrogare invece di scorrere il disco
menu-frecent = Cartelle frequenti
frecent-none = nessuna cartella visitata finora
frecent-gone = { $path } tolta dalle cartelle frequenti
frecent-hint = scrivi lettere del percorso · Invio vai · Canc dimentica · Esc chiudi

# ai third round
ai-redact-off = La mascheratura è spenta: tutto parte così com'è
ai-redact-none = Nessun segreto da mascherare
ai-redact-count = Segreti mascherati prima dell'invio: { $count } ({ $kinds })
ai-redacted = segreti mascherati: { $count }
ai-preview-title = Che cosa parte per { $name } ({ $host })
ai-preview-instruction = Istruzione
ai-preview-earlier = La conversazione fin qui
ai-preview-question = La domanda e i suoi file
ai-preview-key = F3 mostra che cosa parte
ai-preview-reading = Leggo che cosa partirebbe…
key-ai-redact = Masch.
ai-redact-now-on = Mascheratura accesa: chiavi, token, chiavi private e password vengono mascherati prima di ogni invio
ai-redact-now-off = Mascheratura spenta: ciò che parte, parte così com'è
ai-panel-redact-on = segreti mascherati
ai-panel-redact-off = segreti non mascherati
key-ai-local = Locale
ai-row-refused = non è questa macchina: rifiutato
ai-panel-local-only = solo locale
ai-local-now-on = Solo locale acceso: un servizio che non è su questa macchina viene rifiutato, e non gli si manda niente
ai-local-now-off = Solo locale spento: si può chiedere a ogni servizio della lista
ai-local-refused = Solo locale è acceso: { $name } risponde da { $host }, che non è questa macchina — non è partito niente (F6 nel pannello AI lo spegne)
ai-rename-prompt = Che cosa devono diventare i { $count } nomi? (a parole)
ai-send-names = L'istruzione e { $count } dei { $total } nomi — solo i nomi, niente dei file — vanno a { $host }.
ai-rename-ready = il modello proposto è nel dialogo: leggi l'anteprima, correggi ciò che non va, e solo OK rinomina
ai-rename-waiting = il modello di rinomina proposto è pronto: Ctrl+Shift+F6 apre il dialogo con quello
ai-rename-unreadable = il modello non ha risposto con un modello di rinomina: la risposta è nella cartella delle risposte (ai:), e niente è stato rinominato
ai-rewrite-prompt = Che cosa deve diventare il blocco marcato? (a parole)
ai-rewrite-no-block = marca prima un blocco (Shift+frecce): la riscrittura sostituisce esattamente ciò che è marcato, e un blocco a colonna non ha una forma in cui tornare
ai-rewrite-read-only = qui questo file è in sola lettura: una riscrittura non avrebbe dove andare
ai-rewrite-before = il blocco
ai-rewrite-after = come l'ha riscritto il modello
ai-rewrite-hint = La riscrittura del modello, a confronto col blocco — Enter la mette al posto del blocco, Esc lascia il blocco com'è
diff-hint-rewrite = Enter sostituisce il blocco · Esc lo lascia
ai-rewrite-applied = il blocco è stato sostituito dalla riscrittura del modello — un solo Ctrl+Z lo rimette
ai-rewrite-left = il blocco è rimasto com'è
ai-rewrite-stale = il blocco non è più quello di quando è stata chiesta la riscrittura: niente è stato sostituito — la versione del modello è nella cartella delle risposte (ai:)
ai-rewrite-same = il modello ha restituito il blocco com'è: niente da sostituire
ai-answer-kept = la risposta è { $name } nella cartella delle risposte (ai:) — l'editor è rimasto davanti
ai-failure-question = Questo comando è terminato con codice di uscita { $code }: `{ $command }` — perché è fallito, e che cosa lo sistemerebbe? In breve.
ai-send-failure = Il comando fallito e le ultime { $lines } righe che ha stampato vanno a { $host }.

# archives and jobs
arc-test-whole = { $name }: { $files } voci provate, { $bytes } — tutte intere
arc-test-bad-title = { $name }: { $bad } voci su { $files } non sono uscite intere

# extending it
plugin-column-failed = { $column }: { $error } — la colonna resta vuota per i file a cui non ha risposto
plugins-card-columns = Colonne (come le nomina un [[column_set]]):
usermenu-far-row = Cosa è stato letto diversamente da FarMenu.ini ({ $count })
usermenu-far-notes = il menu viene dal FarMenu.ini di FAR: { $count } cose sono state lette diversamente — l'ultima riga le elenca
usermenu-far-not-run = Non è stato eseguito niente.
find-age = Modificato, giorni fa (7, >=30, 7-30)
find-bad-age = `{ $text }` non è un'età in giorni — { $error }
find-label-age = { $days } gg
find-keys-ai = Ctrl+Alt+Q dice la ricerca a parole: un modello linguistico riempie queste righe
ai-find-prompt = Che cosa stai cercando? (a parole)
ai-send-words = Queste parole — e niente dei pannelli: nessun nome, nessun percorso, nessun file — vanno a { $host }.
ai-find-ready = la ricerca proposta dal modello è nel dialogo: leggi le righe, correggi ciò che non va, e solo OK cerca
ai-find-waiting = la ricerca proposta dal modello è pronta: Alt+F7 apre il dialogo con quella
ai-find-unreadable = il modello non ha risposto con una ricerca: la risposta è nella cartella delle risposte (ai:), e niente è stato cercato
ai-find-left-out = { $said } — NON nelle righe, perché non lo sanno dire: { $what }
# treemap and compare
usage-map-title = Occupazione del disco, tutto l'albero: { $path }
usage-map-walking = Misuro… file: { $files }, { $size } finora
usage-map-where = { $path } · { $size } · file: { $files }
usage-map-unreadable = cartelle non lette: { $count }
usage-map-rest = file più piccoli: { $count }
usage-map-others = altri: { $count }
usage-map-empty = Niente in questa cartella occupa spazio
usage-map-chosen = { $name } · { $size } · { $share }%
usage-map-hint = ←↑↓→ · Invio entra · BkSp su · Tab elenco · G pannello lì · Esc
usage-map-hint-list = ↑↓ · Invio entra · BkSp su · Tab mappa · G pannello lì · Esc
usage-map-hint-walking = Esc ferma
usage-map-top = Questa è la cartella misurata: qui sopra non c'è altro
usage-map-no-file = Questa riga sono molti file piccoli, non uno su cui portare il pannello
bin-comparing = Confronto i due file byte per byte… Esc ferma
bin-bytes = { $count } byte
bin-same = I due file sono uguali, byte per byte: { $bytes } byte ciascuno
bin-where = differenza { $at } di { $count } · la prima all'offset { $offset } · byte diversi: { $differing }
bin-hint = Alt+↑↓ differenze · ↑↓ PgUp PgDn Home End righe · Esc chiude
diff-unified-on = Una colonna: ciò che è andato, poi ciò che è arrivato
diff-unified-off = Due colonne, affiancate
diff-patch-title = Salva le differenze come patch (.diff)
diff-patch-saved = { $name } scritto: un diff unificato di { $lines } righe
diff-patch-nothing = I due file sono uguali: non c'è nessuna patch da salvare
# wastebasket and external editor
drive-trash = Cestino
drive-trash-closed = Cestino (questo sistema non lo lascia elencare a un programma)
menu-trash = Cestino
menu-trash-empty = Svuota il cestino
key-trash-restore = Riprist
key-trash-empty = Svuota
btn-empty = Svuota
btn-rename = Rinomina
trash-closed = il cestino di questo sistema si apre solo dal suo file manager
trash-empty = il cestino è vuoto
trash-failed = il cestino: { $why }
trash-restored =
    { $count ->
        [one] un elemento di nuovo dov'era
       *[other] { $count } elementi di nuovo dov'erano
    }
trash-purged =
    { $count ->
        [one] un elemento eliminato per sempre
       *[other] { $count } elementi eliminati per sempre
    }
trash-card-name = Nome
trash-card-from = Era in
trash-card-deleted = Eliminato
trash-card-size = Dimensione
trash-clash-title = Ripristina
trash-clash-body = { $path } esiste già.
trash-clash-note = Sovrascrivi manda nel cestino quello che c'è; Rinomina rimette questo accanto.
trash-clash-more =
    { $count ->
        [one] Un altro elemento è nella stessa situazione.
       *[other] Altri { $count } elementi sono nella stessa situazione.
    }
trash-purge-title = Elimina per sempre
trash-purge-body =
    { $count ->
        [one] Eliminare { $name } dal cestino?
       *[other] Eliminare { $count } elementi dal cestino?
    }
trash-purge-note = L'eliminazione è definitiva: niente potrà rimetterli a posto.
trash-empty-title = Svuota il cestino
trash-empty-body = Eliminare tutto quello che c'è nel cestino?
opt-editor-external = Editor esterno
opt-editor-use-external = Usa l'editor esterno per F4 (Alt+F4 diventa questo)
opt-viewer-external = Visualizzatore esterno
opt-viewer-use-external = Usa il visualizzatore esterno per F3 (Alt+F3 diventa questo)


# editor features
opt-editor-line-numbers = Numera le righe
editor-line-numbers-on = Numeri di riga attivi
editor-line-numbers-off = Numeri di riga spenti
editor-prompt-pipe-block = Passa il blocco attraverso il comando:
editor-prompt-pipe-file = Passa tutto il file attraverso il comando:
editor-prompt-insert-output = Inserisci ciò che stampa questo comando:
editor-prompt-insert-file = Inserisci il file:
editor-prompt-write-block = Scrivi il blocco nel file:
editor-pipe-running = Eseguo { $command } …
editor-pipe-done = { $command }: sostituito con ciò che ha stampato, righe: { $lines } (Ctrl+Z lo annulla)
editor-pipe-inserted = { $command }: righe inserite: { $lines }
editor-pipe-empty = { $command } non ha stampato nulla: niente è stato inserito
editor-pipe-failed = { $command }: { $error } — nulla è stato cambiato
editor-pipe-changed = { $command }: il testo è cambiato mentre il comando girava — nulla è stato sostituito
editor-pipe-gone = { $command }: il file per cui era stato eseguito non è più aperto — nulla è stato cambiato
editor-pipe-column = Un blocco a colonne non si può passare a un comando: marca righe intere, o nulla per tutto il file
editor-file-inserted = { $name } inserito, righe: { $lines }
editor-insert-not-local = Dall'editor si può leggere o scrivere solo un file su questa macchina
editor-insert-too-big = troppo grande per essere letto nell'editor
editor-block-written = Blocco scritto in { $name }: { $size }
editor-block-write-self = { $name } è il file in modifica: il blocco non è stato scritto sopra di esso
editor-choice-hint = Scrivi per restringere · Invio: sceglie · Esc: indietro
editor-syntax-title = Colora il file come
editor-syntax-auto = Ciò che dice il suo nome: { $language }
editor-syntax-auto-none = Ciò che dice il suo nome: nulla di noto
editor-syntax-none = Testo semplice, senza colori
editor-syntax-set = { $name } ora è letto come { $language }
editor-syntax-off = { $name } ora è letto come testo semplice
editor-case-heading = Cambia maiuscole e minuscole
editor-case-upper = TUTTO MAIUSCOLO
editor-case-lower = tutto minuscolo
editor-case-title = Iniziali Maiuscole: una maiuscola all'inizio di ogni parola
editor-case-toggle = iNVERTI: le maiuscole diventano minuscole e viceversa
editor-no-word = Nulla è selezionato e il cursore non è su una parola
editor-prompt-isearch = Cerca mentre scrivi (↓ ↑ successivo e precedente, Esc torna indietro)
editor-word-only = La parola sotto il cursore non è scritta altrove
editor-not-on-word = Il cursore non è su una parola
editor-prompt-reflow = Reimpagina il paragrafo a quante colonne? (solo Invio: { $width })
editor-reflowed = Paragrafo reimpaginato a { $width } colonne (Ctrl+Z lo annulla)
editor-reflow-bad-width = { $width } non è una larghezza: un numero di colonne da 8 a 1000
editor-no-paragraph = Il cursore è su una riga vuota: qui non c'è un paragrafo
editor-no-name-yet = Questo file non ha ancora un nome: salvalo prima
editor-tools-title = Comandi dell'editor
editor-tool-isearch = Cerca mentre scrivi
editor-tool-word-next = Punto successivo della parola sotto il cursore
editor-tool-word-prev = Punto precedente della parola sotto il cursore
editor-tool-pipe = Passa il blocco, o tutto il file, attraverso un comando
editor-tool-write-block = Scrivi il blocco in un file
editor-tool-case = Cambia maiuscole e minuscole del blocco
editor-tool-reflow = Reimpagina il paragrafo a una larghezza
editor-tool-qr = Codice QR del blocco o del testo
editor-tool-insert-file = Inserisci un file al cursore
editor-tool-insert-output = Inserisci ciò che stampa un comando
editor-tool-insert-date = Inserisci data e ora
editor-tool-insert-name = Inserisci il nome di questo file
editor-tool-insert-path = Inserisci il percorso completo di questo file
editor-tool-line-numbers = Numeri di riga attivi o spenti
editor-tool-syntax = Scegli il linguaggio con cui colorare il file

# Writing a dBase table from table mode (SPEC 05 §1.11)
dbf-title = Tabella dBase
dbf-backup-body = { $name } sta per essere modificata. Prima serve una copia di sicurezza: la tabella e il suo file memo vengono copiati accanto come { $backup }, poi si fa la modifica.
btn-dbf-backup = Copia e modifica
dbf-backed-up = copia di sicurezza fatta: { $name }
dbf-backup-failed = la copia di sicurezza non è riuscita, quindi non è stato modificato nulla: { $error }
dbf-indexes = { $name } ha dei file indice accanto: { $files }. Questo programma non li aggiorna: dopo la modifica non sono più allineati e vanno ricostruiti (reindicizzati) dal programma a cui appartengono. Il backup ne contiene una copia com'erano.
dbf-only = si può modificare solo una tabella dBase su un disco locale
dbf-no-record = non c'è nessun record sotto il cursore
dbf-prompt-cell = { $field } ({ $type }), record { $record }
dbf-read-only-type = un campo di tipo { $type } viene mostrato ma non scritto
dbf-too-long = { $bytes } byte non stanno in un campo di { $room }
dbf-no-byte = la code page della tabella non ha «{ $char }»: non scritto
dbf-no-code-page = la tabella non dice in quale code page è, quindi si scrive solo ASCII: «{ $char }» no
dbf-not-number = non è un numero: cifre, un segno meno e un punto decimale
dbf-number-fit = il numero non sta in { $width } caratteri con { $decimals } decimali
dbf-not-date = non è una data: si scrive AAAA-MM-GG
dbf-not-logical = né vero né falso: scrivere true, false, T, F, Y o N
dbf-cannot-open = { $name } non si apre in scrittura — forse un altro programma la sta usando: { $error }
dbf-changed = la tabella su disco non è più quella a video: non è stato scritto nulla, riaprila
dbf-numbered = questa tabella numera un campo da sola: qui non si può aggiungere un record
dbf-leftover = { $name } è di mezzo: l'ha lasciato un Pack che non è finito
dbf-written = record { $record }: { $field } scritto
dbf-appended = record { $record } aggiunto
dbf-deleted = record { $record } cancellato
dbf-recalled = record { $record } richiamato
dbf-pack-body = Pack toglie per sempre da { $name } i record cancellati: { $count }. La tabella viene riscritta accanto a sé stessa e messa al suo posto quando è intera.
btn-dbf-pack = Pack
dbf-pack-nothing = nessun record è cancellato: niente da compattare
dbf-packed = compattata: { $removed } tolti, { $left } rimasti
btn-dbf-go-on = Prosegui
btn-dbf-recall = Richiama
dbf-not-dbase = questa non è una tabella dBase
dbf-not-memo = la cella sotto il cursore non è un campo memo
dbf-memo-none = qui non c'è testo memo: il memo è vuoto, oppure il suo file non è accanto alla tabella
dbf-sums-title = Somme su { $rows } righe
dbf-sums-none = questa tabella non ha campi numerici da sommare
dbf-codepage = la tabella è letta come { $page }, e scritta così
dbf-codepage-header = di nuovo come dice l'intestazione, cioè niente: si scrive solo ASCII
dbf-codepage-named = l'intestazione dice già la code page della tabella: { $page }
dbf-marked-delete-body = Cancellare i record marcati di { $name }: { $count }. Restano nella tabella, segnati come cancellati, finché non viene compattata.
dbf-marked-recall-body = Richiamare i record marcati di { $name }: { $count }. Quelli cancellati smettono di esserlo.
dbf-marked-deleted = record cancellati: { $count }
dbf-marked-recalled = record richiamati: { $count }
dbf-prompt-export = Esporta { $rows } righe in (.csv, oppure .dbf per una tabella)
dbf-exported = { $rows } righe scritte in { $name }
dbf-exported-memo = { $rows } righe scritte in { $name }, e il file memo intero in { $memo }
dbf-export-exists = { $name } esiste già: non si sovrascrive niente
drive-registry = Registro di sistema
key-reg-export = Esport
key-reg-new-key = NuChia
reg-not-here = Su questo sistema non c'è il registro
reg-default = (Predefinito)
reg-denied = Accesso negato: { $key } — questo utente non può leggerla o modificarla; HKEY_LOCAL_MACHINE di solito richiede una sessione elevata
reg-missing = Chiave o valore inesistente: { $key }
reg-failed = Registro: { $key }: { $error }
reg-root = Tra le chiavi radice non si può creare, rinominare o eliminare nulla
reg-card-keys = Chiavi
reg-card-values = Valori
reg-edit-title = Modifica valore
reg-new-value-title = Nuovo valore
reg-new-key-title = Nuova chiave
reg-rename-title = Rinomina
reg-export-title = Esporta in un file .reg
reg-field-data = Dati
reg-field-name = Nome
reg-field-type = Tipo
reg-field-file = File
reg-bad-number = Non è un numero: decimale, oppure esadecimale dopo 0x
reg-too-large = Il numero non sta in un { $type }
reg-bad-hex = Non sono byte: coppie di cifre esadecimali, come 01 0a ff
reg-exists = { $name } esiste già
reg-ask-delete-value = Eliminare il valore { $name } di { $key }?
reg-ask-delete-key = Eliminare la chiave { $key } e tutto ciò che contiene?
reg-holds = Chiavi al suo interno: { $count }
reg-backup-note = Prima viene scritta una copia di sicurezza in { $dir }
reg-done = { $what }: fatto — copia di sicurezza in { $backup }
reg-exported = { $file } scritto, chiavi: { $count }
reg-ask-import = Scrivere { $file } nel registro?
reg-import-what = Chiavi: { $keys } · valori scritti: { $values } · chiavi e valori eliminati: { $deletes }
reg-imported = { $file } scritto nel registro — copia di sicurezza in { $backup }
reg-backup-failed = Impossibile scrivere la copia di sicurezza in { $dir } ({ $error }): non è stato modificato nulla
reg-file-failed = { $file }: { $error }
reg-not-a-reg-file = { $file } non è un file .reg leggibile ({ $error })

sites-import-where = Metti il cursore su un export .reg o un WinSCP.ini in un pannello locale
sites-import-failed = Impossibile importare { $file }: { $why }
sites-imported = { $from }: { $added } aggiunte, { $already } già presenti, { $skipped } escluse; { $kept } password salvate, { $lost } non salvate (il file dei segreti non è aperto)

btn-import = Importa
history-import-title = Importare la cronologia dei comandi di FAR?
history-import-body = { $count } righe di comando da FAR, { $new } non ancora in questa cronologia. Vanno prima di quelle già presenti, con le date di FAR.
history-import-warning = Una riga scritta a un prompt può contenere una password: se è possibile, controlla prima il file.
history-imported = { $count } righe della cronologia dei comandi di FAR importate
sites-import-registry = il registro di sistema
key-video = Video
opt-editor-remember = Salva la posizione nel file

# The search reached the end of the text
btn-continue = Continua
search-wrap-end = Raggiunta la fine del documento
search-wrap-start = Raggiunto l'inizio del documento
search-wrap-from-start = Continuare dall'inizio del documento?
search-wrap-from-end = Continuare dalla fine del documento?

# The Windows event log in a panel.
drive-events = Registro eventi
ev-other-logs = Altri registri
ev-not-here = Su questo sistema non c'è il registro eventi
ev-denied = Accesso negato: { $log } — questo utente non può leggerlo; il registro Security richiede una sessione elevata
ev-missing = Registro inesistente: { $log }
ev-failed = Registro eventi: { $log }: { $error }
ev-reading = Lettura dell'elenco dei registri…
ev-reading-log = { $log }: lettura degli ultimi eventi…
ev-empty = { $log }: nessun evento
ev-saved = Eventi scritti come testo: { $count }
ev-save-failed = L'evento non è stato scritto: { $error }
ev-save-nowhere = L'altro pannello non è una cartella di questa macchina: non c'è dove scrivere l'evento
ev-not-an-event = Questa riga è un registro, non un evento: Invio lo apre
ev-no-message = (il sistema non ha un testo per questo evento)
ev-card = Evento
ev-card-log = Registro
ev-card-source = Origine
ev-card-id = ID evento
ev-card-level = Livello
ev-card-time = Ora
ev-card-record = Record
ev-card-task = Categoria
ev-card-opcode = Opcode
ev-card-keywords = Parole chiave
ev-card-user = Utente
ev-card-computer = Computer
ev-card-process = Processo
ev-card-thread = Thread
ev-card-message = Messaggio
ev-card-data = Dati
ev-level-critical = Critico
ev-level-error = Errore
ev-level-warning = Avviso
ev-level-information = Informazioni
ev-level-verbose = Dettagliato
key-ev-save = Salva
