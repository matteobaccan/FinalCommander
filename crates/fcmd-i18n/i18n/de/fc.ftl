key-help = Hilfe
key-menu = BenuMn
key-view = Ansehen
key-edit = Bearb
key-copy = Kopier
key-print = Druck
key-move = Verschb
key-mkdir = VerzEr
key-delete = Löschen
key-pulldown = KonfMn
key-quit = Ende
# The key bar while a modifier is held: FAR's own words, six columns wide.
key-add = Hinzu
key-extract = Extrah
key-arccmd = ArcBef
key-edit-new = Bearb…
key-rename = Umben
key-group = Gruppe
key-selup = MarkOb
key-left = Links
key-right = Rechts
key-sort-name = Name
key-sort-ext = Erweit
key-sort-write = Schreib
key-sort-size = Größe
key-sort-unsort = Unsort
key-sort-create = Erstel
key-sort-access = Zugrif
key-sort = Sortrn
key-mklink = Verknü
key-find = Suchen
key-history = Verlau
key-folders = OrdnVe
key-plugins = Plugin

list-up = Hoch
list-folder = Ordner
col-name = Name
col-ext = Erw
col-size = Größe
col-allocated = Belegt
col-modified = Geändert
col-created = Erstellt
col-accessed = Zugriff
col-attr = Attr
col-owner = Besitzer
col-group = Gruppe
col-descr = Beschreibung
col-links = Lnk
col-git = Git
descr-title = Beschreibung von { $name }
descr-set = { $name } beschrieben
descr-cleared = Beschreibung von { $name } entfernt
descr-not-here = Beschreibungen liegen neben einem Verzeichnis auf diesem Rechner
col-date-time = Datum      Zeit
panel-list-count = { $count } Einträge in der Liste
panel-empty = (leer)
panel-loading = lese…

prompt-select-mask = Dateien nach Maske auswählen:
prompt-deselect-mask = Auswahl nach Maske aufheben:
prompt-goto = Wechseln zu Verzeichnis:
prompt-filter = Maske oder Teil des Namens:
prompt-search = Schnellsuche:

dialog-error = Fehler
dialog-help-hint = Esc schließt · Rücktaste zurück · Umschalt+F1 Inhalt · Strg+BildAuf/BildAb voriges/nächstes Thema · F7 sucht
dialog-help-index = FinalCommander { $version } — Hilfe
dialog-help-hint-index = Eingabe öffnet ein Thema · F7 durchsucht alle Themen · Esc schließt
help-search-prompt = Hilfe durchsuchen
help-search-none = Keine Zeile der Hilfe enthält „{ $query }“
help-search-title = „{ $query }“ in der Hilfe: { $count } Zeilen
output-search-prompt = In der Ausgabe suchen
output-search-empty = Es wurde noch nichts ausgegeben
output-search-found = Zeile { $line } von { $lines }
output-search-wrapped = Zeile { $line } von { $lines }, wieder ab der neuesten
output-search-none = Keine Zeile der Ausgabe enthält „{ $query }“

msg-not-implemented = { $command } ist in dieser Version noch nicht umgesetzt
msg-selected = { $count } Einträge ausgewählt
msg-deselected = { $count } Einträge abgewählt
msg-mask-invalid = ungültige Maske: { $error }
msg-theme = Thema: { $name }
msg-font-bigger = Schrift: eine größere beim Terminal angefragt
msg-font-smaller = Schrift: eine kleinere beim Terminal angefragt
msg-font-reset = Schrift: die anfängliche beim Terminal angefragt
msg-font-height = Schrift: { $height } Pixel hoch
msg-font-refused = Schrift: die Konsole nimmt diese Größe nicht an
msg-font-terminal = Schrift: dieses Terminal behält seine eigene — sein Zoom ist Ctrl+= und Ctrl+- oder Ctrl mit dem Mausrad
window-maximised = das Fenster ist maximiert — Alt+F9 noch einmal stellt die Größe wieder her
window-restored = das Fenster hat wieder seine Größe
window-asked-maximise = das Terminal wurde gebeten, sein Fenster zu maximieren — nicht jedes Terminal erlaubt das einem Programm
window-asked-restore = das Terminal wurde gebeten, die Fenstergröße wiederherzustellen
msg-sort = Sortierung: { $key }{ $reverse }
msg-sort-groups-on = Sortiergruppen ein ({ $count })
msg-sort-groups-off = Sortiergruppen aus ({ $count })
msg-sort-groups-none = keine Sortiergruppen festgelegt: siehe [[sort_group]] in der Konfiguration
msg-view = Ansicht: { $mode }
msg-hidden-on = versteckte Dateien werden gezeigt
msg-hidden-off = versteckte Dateien sind verborgen
msg-no-history = keine weitere Historie
msg-tab-last = ein Fenster hat immer einen Reiter
msg-tab-end = der Tab ist schon an diesem Ende der Reihe
tabs-title = Tabs
msg-tab-moved = Reiter in das andere Fenster verschoben
msg-tab-locked = dieser Reiter ist auf sein Verzeichnis festgelegt
msg-tab-locked-on = Reiter auf sein Verzeichnis festgelegt
msg-tab-locked-off = Reiter freigegeben
msg-bookmark-set = Verknüpfung { $digit }: { $path }
msg-bookmark-unset = Verknüpfung { $digit } ist nicht gesetzt
msg-bookmark-added = { $path } gemerkt
msg-bookmark-removed = { $path } entfernt
msg-bookmark-known = dieser Ordner ist schon in der Liste
msg-dirsize = { $path }: { $bytes } in { $files } Dateien
msg-dirsize-many = { $count } Ordner werden gemessen …
usage-title = Speicherbelegung: { $path } · { $size } · Tab: der ganze Baum als Karte
usage-not-here = die Belegung eines Ordners wird auf einem Datenträger gemessen, nicht in einem Archiv oder einer Fundliste
msg-dirsize-no-folder = hier gibt es keinen Ordner zu messen

prompt-copy-to = { $what } kopieren nach:
prompt-move-to = { $what } verschieben/umbenennen nach:
mkdir-name = Verzeichnis anlegen
mkdir-enter = Hineinwechseln
prompt-tab-name = Name des Reiters:
prompt-bookmark-name = Name des Ordners:
what-selected = { $count } ausgewählte Einträge
confirm-delete-title = Löschen
confirm-delete-body =
    { $count ->
        [one] { $name } ({ $bytes }) löschen?
       *[other] { $count } Einträge ({ $bytes }) löschen?
    }
prompt-link = Verknüpfung auf { $name } erstellen als:
link-created = { $name } erstellt
confirm-wipe-title = Sicheres Löschen
confirm-wipe-body =
    { $count ->
        [one] { $name } ({ $bytes }) überschreiben und löschen?
       *[other] { $count } Einträge ({ $bytes }) überschreiben und löschen?
    }
confirm-wipe-honest = Die Bytes werden einmal überschrieben, dann wird die Datei entfernt. Auf einer SSD, einem Copy-on-Write-Dateisystem oder mit Snapshots können ältere Kopien überleben — und der Name bleibt im Verzeichnis und im Journal.
job-copy = Kopieren
job-move = Verschieben
job-delete = Löschen
job-wipe = Sicheres Löschen
job-trash = In den Papierkorb
job-replace = Ersetzen
job-pack = Packen
job-rebuild = Archiv wird geschrieben

# ── the attributes dialog (SPEC 10 §3.8) ───────────────────────────────────────────────
attr-title = Dateiattribute
attr-count = { $count } ausgewählte Einträge
attr-now = jetzt { $text } ({ $octal })
attr-owner-read = Eigentümer darf lesen
attr-owner-write = Eigentümer darf schreiben
attr-owner-exec = Eigentümer darf ausführen
attr-group-read = Gruppe darf lesen
attr-group-write = Gruppe darf schreiben
attr-group-exec = Gruppe darf ausführen
attr-other-read = Alle dürfen lesen
attr-other-write = Alle dürfen schreiben
attr-other-exec = Alle dürfen ausführen
attr-setuid = Als Eigentümer ausführen (setuid)
attr-setgid = Als Gruppe ausführen (setgid)
attr-sticky = Nur der Eigentümer darf löschen (sticky)
attr-readonly = Nur lesen
attr-hidden = Versteckt
attr-system = System
attr-archive = Archiv
attr-temporary = Temporär
attr-offline = Offline
attr-indexed = Der Indexdienst darf hineinsehen
attr-compressed = komprimiert
attr-encrypted = verschlüsselt
attr-sparse = dünn besetzt
attr-reparse = ein Reparse-Punkt
attr-also = außerdem { $what }
attr-mtime = Geändert
attr-atime = Zuletzt gelesen
attr-btime = Erstellt
attr-ctime = Eintrag geändert
attr-btime-readonly = (die Erstellzeit lässt sich nur unter Windows setzen)
attr-utc = Zeiten in UTC
attr-owner = Eigentümer (Benutzer:Gruppe)
attr-owner-is = Eigentümer { $who }
btn-attr-original = Original
btn-attr-current = Jetzt
btn-attr-blank = Leer
attr-recursive = Und alles in den Ordnern
attr-bad-time = `{ $text }` ist kein Datum mit Uhrzeit (JJJJ-MM-TT HH:MM:SS)
attr-bad-owner = hier heißt kein Benutzer und keine Gruppe `{ $text }`
attr-in-archive = eine Änderung schreibt das Archiv neu, mit allen anderen Einträgen wie sie sind
job-attrs = Attribute werden gesetzt

# ── the copy dialog (SPEC 03 §4) ───────────────────────────────────────────────────────
copy-title = Kopieren
copy-title-move = Umbenennen oder verschieben
copy-target = Nach
copy-name-several = Mehrere Dateien gewählt: es gibt keinen einzelnen Namen zum Einfügen
copy-conflict = Wenn es schon da ist
copy-conflict-ask = fragen
copy-conflict-overwrite = überschreiben
copy-conflict-newer = überschreiben, wenn die Quelle neuer ist
copy-conflict-skip = überspringen
copy-conflict-rename = der Kopie einen freien Namen geben
copy-conflict-append = hinten anhängen
copy-only-newer = Nur Dateien, die neuer sind als die dort
copy-filter = Nur die passenden Namen
copy-follow-links = Das Ziel des Verweises kopieren, nicht den Verweis
copy-keep-times = Zeiten behalten
copy-keep-mode = Rechte behalten
copy-verify = Jede Datei zurücklesen und vergleichen
copy-several = { $count } Ziele, eines nach dem anderen

# ── the terminal (SPEC 06 §4) ──────────────────────────────────────────────────────────
term-started = ein Terminal mit { $shell }
term-hint = Ctrl+Alt+E: zurück zu den Panels
term-ended = beendet — eine Taste schließt
job-mkdir = Verzeichnis anlegen
job-planning = planen…
job-counters = { $files } / { $filestotal } Dateien · { $bytes } / { $bytestotal }
job-rates = { $speed }/s · { $elapsed } vergangen · { $eta } übrig
job-rates-no-eta = { $speed }/s · { $elapsed } vergangen
job-hint = Esc bricht ab
job-hint-queue = Esc bricht ab · B Hintergrund
job-queued = { $kind } steht in der Warteschlange, mit { $ahead } weiteren unfertigen Jobs · Alt+Shift+F5 listet sie
job-background = { $kind } läuft im Hintergrund weiter · Alt+Shift+F5 listet die Jobs
job-background-alone = { $kind } läuft im Hintergrund weiter · die Statuszeile meldet das Ende
job-asks = { $kind } wartet auf eine Antwort · Alt+Shift+F5
job-paused = { $kind } angehalten
job-resumed = { $kind } läuft weiter
job-retry-nothing = Nichts zu wiederholen
job-still-waiting = Dieser Job wartet, bis er dran ist
jobs-title = Jobs ({ $active } nicht fertig)
jobs-hint = Enter zeigen · Leertaste Pause · Entf stoppen · F5 wiederholen · Ctrl+↑↓ Reihenfolge · Esc zu
jobs-quit-title = Es laufen noch Jobs
jobs-quit-body = Diese Jobs werden gestoppt, wenn das Programm jetzt endet:
job-state-running = läuft
job-state-paused = angehalten
job-state-asking = fragt
job-state-queued = wartet
job-state-held = zurückgehalten
job-state-done = fertig
job-state-failed = Fehler
job-state-cancelled = abgebrochen
job-done = { $kind }: { $files } Dateien, { $bytes }
job-done-renamed = { $kind }: { $files } Dateien ohne Kopieren verschoben
job-done-skipped = , { $skipped } übersprungen
job-done-verified = , { $verified } geprüft
job-done-unverified = , { $unverified } hier nicht zurücklesbar
job-done-errors = , { $errors } Fehler
job-cancelled = { $kind } abgebrochen
job-errors-title = Fehler
conflict-title = Das Ziel existiert
conflict-dst = Ziel     { $path }   { $bytes }
conflict-src = Quelle   { $path }   { $bytes }
conflict-newer = die Quelle ist neuer
conflict-older = das Ziel ist neuer
btn-overwrite = Überschreiben
btn-overwrite-all = Alle
btn-skip = Überspringen
btn-skip-all = Alle überspringen
btn-retry = Wiederholen
btn-move = Verschieben
btn-delete = Löschen
btn-wipe = Überschreiben
btn-copy = Kopieren
btn-discard = Verwerfen
btn-kill = Beenden
btn-print = Drucken
btn-quit = Beenden
btn-play = Abspielen
btn-run = Ausführen
btn-accept = Annehmen
btn-cancel = Abbrechen
msg-nothing-to-do = nichts ausgewählt
cmd-complete-nothing = nichts, womit sich das ergänzen ließe
complete-several = { $count } Namen beginnen so
form-moving = die Pfeile verschieben den Dialog · Enter oder Esc lässt ihn dort
form-moved = der Dialog bleibt, wo Sie ihn hingestellt haben
msg-trash-refused = Der Papierkorb nimmt es nicht — Shift+Entf löscht endgültig.

# Checksums (SPEC 03 §9)
sum-title = Prüfsummen
sum-algorithm = Hash
sum-one-file = Eine Liste für alle
sum-name = Name
sum-working = { $name }: { $done } von { $total }
sum-verifying = Prüfung gegen { $name }
sum-stopped = abgebrochen
sum-written = { $name } geschrieben
sum-no-name = die Liste braucht einen Namen
sum-local-only = eine Prüfsumme kann nur eine Datei auf diesem Rechner lesen
print-title = Drucken
print-body = {$what} drucken?
print-sending = wird an den Drucker gesendet…
print-sent = an den Drucker gesendet
print-failed = Drucken fehlgeschlagen ({$line}): {$error}
print-local-only = nur eine Datei auf diesem Rechner kann gedruckt werden
print-no-command = kein Druckbefehl: [print] command setzen oder lp bzw. lpr installieren
sum-all-match = alle { $count } stimmen
sum-verify-title = Prüfsummen
sum-verify-summary = { $ok } stimmen, { $bad } nicht
sum-differs = stimmt nicht
sum-missing = nicht vorhanden
sum-unreadable = nicht lesbar

# Synchronising two directories (SPEC 03 §10)
sync-title = Abgleichen
sync-between = { $left }  ↔  { $right }
sync-recursive = Auch alles in den Unterverzeichnissen
sync-both-ways = In beide Richtungen, das Neuere gewinnt
sync-delete-extra = Anbieten zu entfernen, was die andere Seite nicht hat
sync-by-content = Die Bytes vergleichen, nicht Größe und Zeit
sync-filter = Nur die passenden Namen
sync-walking = prüft { $at } — bisher { $pairs }
sync-planned = { $copies } zu kopieren ({ $bytes }), { $deletes } zu entfernen
sync-hint = Leer nächste Antwort · ← → Richtung · = lassen · F2 ausführen · Esc abbrechen
sync-hint-walking = Esc bricht die Suche ab
sync-nothing-to-do = jede Zeile sagt, alles so zu lassen
sync-local-only = ein Abgleich kann nur auf diesem Rechner lesen und schreiben
sync-same-directory = beide Fenster sind im gleichen Verzeichnis

# What to run for a kind of file (SPEC 06 §5)
assoc-none = nichts sagt, wie { $name } zu öffnen ist
usermenu-empty = Noch kein Benutzermenü: schreibe es in { $path }
usermenu-last-gone = der zuletzt gewählte Eintrag ist nicht mehr in diesem Menü
usermenu-bad-condition = Bedingung nicht verstanden — { $problem }
assoc-desktop = An den Desktop übergeben
assoc-open-with = { $name } öffnen mit
assoc-no-pager = keine Zuordnung und kein $PAGER sagen, womit das zu lesen ist
assoc-no-editor = keine Zuordnung und kein $VISUAL sagen, womit das zu schreiben ist

key-wrap = Umbruch
key-hex = Hex
key-text = Text
key-dump = Dump
key-doc = Doku
key-search = Suchen
key-code = Kodier
key-follow = Folgen
viewer-prompt-search = Suchen ({ $mode }):
viewer-prompt-goto = Zu Offset springen, oder NN% :
viewer-not-found = `{ $query }` nicht gefunden
viewer-follow-on = folgt dem Dateiende
viewer-follow-off = Folgen aus
viewer-codepage = Kodierung: { $name }
viewer-wrap-mode = { $mode }
viewer-no-undo = keine frühere Position
viewer-empty = (leere Datei)
viewer-not-markdown = keine Markdown-Datei, oder zu groß zum Setzen
viewer-document-too-large = das Dokument ist zu groß, um als Text gesetzt zu werden
viewer-document-unreadable = der Text dieses Dokuments lässt sich nicht lesen
viewer-sheet-too-large = der gemeinsame Text der Arbeitsmappe ist zu groß für die Tabellenansicht
viewer-sheet-unreadable = diese Arbeitsmappe lässt sich nicht als Tabelle lesen
viewer-playlist = Wiedergabeliste: { $count } Einträge
viewer-playlist-missing = Wiedergabeliste: { $count } Einträge, { $missing } nicht gefunden (mit ✗ markiert)
qr-shown = QR-Code mit { $bytes } Bytes — eine beliebige Taste schließt ihn
qr-too-long = zu lang für einen QR-Code: { $bytes } Bytes, höchstens { $max } — weniger markieren
qr-empty = nichts für einen QR-Code vorhanden
qr-no-room = der QR-Code braucht { $cols }×{ $rows } Zellen: Fenster vergrößern oder weniger markieren
viewer-not-table = keine Tabellendatei, oder zu groß, um sie ganz zu lesen
viewer-status = { $mode } { $codepage }  { $offset } / { $len }  { $percent }%

key-disasm = Disass
viewer-disasm-failed = { $name } kann nicht disassembliert werden: { $error }
viewer-decompile-running = { $tool } läuft auf { $name }…
viewer-decompile-none = hier kann nichts { $format } dekompilieren; Werkzeug installieren und eine [[decompile]]-Regel in fcmd.toml ergänzen
arc-needs-program = dieses Archiv liest `{ $program }`, das auf diesem Rechner fehlt
arc-one-frame = { $name }: ein Standbild — ein einziges Einzelbild, und nichts zum Hineingehen
viewer-decompile-failed = { $tool }: { $error }
viewer-blame-derived = git blame gilt der Datei selbst: zuerst zu ihr zurückkehren
viewer-derived = { $producer } von { $name }

key-save = Speich
key-replace = Ersetz
editor-prompt-goto = Zu Zeile, oder Zeile:Spalte :
editor-prompt-save-as = Speichern unter:
editor-saved = { $name }: gespeichert, { $bytes } Bytes
editor-nothing-to-save = { $name } hat keine Änderungen
editor-not-found = `{ $query }` nicht gefunden
editor-replaced = { $count } Ersetzungen
editor-read-only = { $name } ist schreibgeschützt
editor-readonly-on = schreibgeschützt: Änderungen werden abgelehnt
editor-readonly-off = Schreibschutz aus
editor-no-undo = nichts mehr zurückzunehmen
editor-no-redo = nichts wiederherzustellen
editor-discard-title = Ungespeicherte Änderungen
editor-discard-body = { $name } hat ungespeicherte Änderungen. Verlassen und verwerfen?
editor-changed-title = Auf der Platte geändert
editor-changed-body = { $name } wurde seit dem Öffnen geändert. Überschreiben?
editor-reloaded = { $name } neu geladen
editor-failed = { $name }: { $error }

# netbox (SPEC 04 §6)
net-sites-title = Verbindungen
net-sites-hint = Eingabe verbinden · n URL · Einfg neu · F4 ändern · d trennen · Esc schließen
net-no-sites = Noch keine Sites. `n` für eine URL, oder [[site]]-Blöcke in die Konfiguration.
net-attempt-title = Verbindung
net-attempt-body = Verbinde mit { $host }…
net-attempt-hint = Esc: nicht mehr warten
net-attempt-failed = Verbindung zu { $host } fehlgeschlagen
net-attempt-back = beliebige Taste: zurück zur Liste
net-sessions-empty = keine Sitzungen — Enter oder Umschalt+F4 legt eine an
net-not-a-stored-session = diese Zeile ist eine offene Verbindung, keine gespeicherte Sitzung
net-site-forgotten = { $name } ist nicht mehr gespeichert
net-prompt-url = Verbinden mit:
net-prompt-password = Passwort für { $user }@{ $host }:
net-prompt-passphrase = Passphrase für den Schlüssel von { $user }@{ $host }:
net-connecting = verbinde mit { $host }…
net-connected = mit { $host } verbunden
net-disconnected = { $host } getrennt
net-not-connected = { $host } ist nicht verbunden
net-local-panel = dieses Panel liegt auf einem lokalen Dateisystem
net-nothing-pending = keine Verbindung wartet darauf
net-hostkey-title = Unbekannter Hostschlüssel
net-hostkey-body = { $host } steht nicht in known_hosts. Fingerabdruck:
net-hostkey-question = Eintragen und verbinden?
net-hostkey-changed-title = Der Hostschlüssel hat sich GEÄNDERT
net-hostkey-changed-body = { $host } antwortete mit einem anderen als dem gespeicherten Schlüssel.
net-hostkey-changed-where = Der gespeicherte steht in { $path }, Zeile { $line }.
net-hostkey-changed-what = Ein neu aufgesetzter Server sieht genauso aus wie ein Angreifer dazwischen. Hier wird nichts akzeptiert: Datei öffnen, Zeile lesen und selbst entfernen, wenn der Grund bekannt ist.
btn-open-file = Datei öffnen
net-fetching = hole { $name }…
net-fetch-title = Lesen
net-fetch-hint = Esc bricht ab
net-fetch-stopped = { $name }: abgebrochen
net-viewing-copy = { $name }: lokale Kopie, für den Betrachter geholt
net-too-big = { $name } ist größer als { $limit }: net.fetch_limit_mb erhöhen
net-editing = { $name }: eine lokale Kopie wird bearbeitet; Speichern schreibt sie zurück
net-writing-back = { $name } wird zurückgeschrieben…
net-written-back = { $name }: zurückgeschrieben, { $bytes } Bytes
net-write-back-failed = Zurückschreiben fehlgeschlagen: { $error } — Ihre Änderungen liegen in { $local }
net-changed-title = Auf dem Server geändert
net-changed-body = { $name } wurde auf dem Server geändert, seit es geholt wurde. Überschreiben?
confirm-delete-permanent = Das löscht endgültig: für diese gibt es keinen Papierkorb.
confirm-trash-title = In den Papierkorb
confirm-trash-body =
    { $count ->
        [one] { $name } ({ $bytes }) in den Papierkorb verschieben?
       *[other] { $count } Objekte ({ $bytes }) in den Papierkorb verschieben?
    }
confirm-trash-where = Sie landen dort, wo der Desktop gelöschte Dateien aufbewahrt, und lassen sich von dort zurückholen.

# ---------------------------------------------------------------- Menüleiste (SPEC 10)
menu-left = &Links
menu-right = &Rechts
menu-files = &Dateien
menu-commands = &Befehle
menu-options = &Optionen
menu-brief = &Kurz
menu-medium = &Mittel
menu-full = &Voll
menu-detailed = Ausführ&lich
menu-owners = B&esitzer
menu-links = &Dateiverknüpfungen
menu-alt-full = Voll, Größen &ausgeschrieben
menu-descriptions = &Beschreibungen
menu-long-descriptions = Lan&ge Beschreibungen
menu-wide = B&reit
menu-info-panel = &Infofenster
menu-quick-view = Sc&hnellansicht
menu-tree-panel = Baumfens&ter
menu-tab-new = Neuer Reiter
menu-tab-close = Reiter schlie&ßen
menu-tab-next = N&ächster Reiter
menu-tab-prev = V&origer Reiter
menu-tab-move = Reiter in das andere Fenster
menu-tab-lock = Reiter auf sein Ver&zeichnis festlegen
menu-tab-name = Reiter benennen
menu-tab-list = Alle Reiter
menu-sort-modes = &Sortierung
menu-hidden = Versteckte und S&ystemdateien
menu-filter = Datei&filter
menu-filter-sets = Benannte Filter
menu-panel-onoff = Fe&nster ein/aus
menu-reread = Ne&u lesen
menu-change-drive = Laufwerk we&chseln
menu-view = &Ansehen
menu-edit = B&earbeiten
menu-edit-new = &Neue Datei bearbeiten
menu-copy = &Kopieren
menu-rename = Umbenennen ode&r verschieben
menu-link = &Verknüpfung erstellen
menu-multirename = Mehrere um&benennen…
menu-multirename-undo = Letzte Mehrfach-Umbenennung rückgängig
menu-mkdir = &Ordner erstellen
menu-delete = &Löschen
menu-wipe = &Sicher löschen
menu-checksum = &Prüfsummen…
menu-checksum-verify = Gegen eine Liste prü&fen
menu-split = Datei teilen…
menu-combine = Dateien zusammenfügen
codec-local-only = Kodieren und Dekodieren arbeiten mit Dateien auf diesem Datenträger
codec-stopped = Abgebrochen: { $written } Dateien geschrieben
codec-working = Kodieren und Dekodieren: { $done } von { $total }
decode-done = Dekodiert: { $written } geschrieben, { $joined } aus Teilen zusammengefügt, { $checked } Prüfsummen geprüft, { $failed } fehlgeschlagen
editor-codec-decode = Aus { $format } dekodieren
editor-codec-encode = Als { $format } kodieren
editor-codec-heading = Kodieren oder dekodieren
editor-codec-not-text = Was { $format } ergibt, ist kein Text: nichts eingefügt
editor-codec-refused = Nicht dekodiert: { $why }
editor-tool-codec = Den Block kodieren oder dekodieren
encode-bad-line = `{ $line }` ist keine Zeilenlänge
encode-bad-part = `{ $size }` ist keine Größe
encode-done = { $files } Dateien als { $format } kodiert: { $written } geschrieben, { $failed } fehlgeschlagen
encode-format = Format
encode-line = Zeilenlänge
encode-line-hint = Zeichen pro Zeile; 0 hält alles in einer Zeile, wo das Format es erlaubt
encode-part = In Teile aufteilen von
encode-part-hint = Eine Größe wie 10M, oder leer für eine Datei
encode-title = Kodieren
menu-decode = Dekodieren…
menu-encode = Kodieren…
viewer-decoded = { $format } dekodiert: { $name }, { $bytes } — Shift+F2 speichert es
viewer-decoded-more = { $format } dekodiert: { $name }, { $bytes }, das erste von { $count } — Shift+F2 speichert es
viewer-decoded-none = Hier wurde nichts dekodiert
viewer-decoded-save = Dekodierte Datei speichern als
viewer-decoded-exists = { $name } gibt es schon: bitte einen anderen Namen
viewer-decoded-saved = { $name } gespeichert: { $bytes }
viewer-not-encoded = Diese Datei ist nicht kodiert: { $why }
menu-delete-permanent = Endg&ültig löschen
menu-archive-add = Zum Archiv &hinzufügen
menu-archive-extract = &Dateien entpacken
menu-archive-commands = Ar&chivbefehle
menu-archive-test = Archiv testen
menu-attributes = Da&teiattribute
menu-apply-command = Befehl an&wenden
menu-replace-in-files = In Dateien erset&zen…
menu-select-group = &Gruppe auswählen
menu-select-ext = Nach dieser Endung ausw&ählen
menu-unselect-ext = Nach dieser Endung abwählen
menu-unselect-group = Gr&uppe abwählen
menu-invert-selection = Auswahl u&mkehren
menu-select-all = Alles auswählen
menu-restore-selection = Auswahl w&iederherstellen
menu-dirsize = Ordnergr&öße
menu-find-file = &Datei suchen
menu-history = Befe&hlsverlauf
menu-view-history = Verlauf von Ansich&t und Bearbeitung
menu-folders-history = &Ordnerverlauf
menu-usage = S&peicherbelegung
menu-jobs = &Jobs
menu-branch = Zweigansicht
menu-bookmarks = Ordner-Verknüpfungen
menu-swap-panels = Fenster tau&schen
menu-sync-panel = Anderes &Fenster abgleichen
menu-panels-onoff = Fenster &ein/aus
menu-compare-folders = Ordner verglei&chen
menu-sync-folders = Ordner ab&gleichen
menu-compare-contents = Nach &Inhalt vergleichen
menu-panelize = Ausgabe eines Befehls als Panel
menu-view-filtered = Durch einen Befehl ansehen
menu-learn-keys = Tasten lernen
menu-tunnel = Tunnel &öffnen…
menu-tunnels = Tunnel…
menu-link-accept = Link: Anrufe annehmen ein/aus
menu-link-hangup = Link: auflegen
menu-link-peers = Link: Verbindungen
link-window-title = Link
link-window-here = Dieser Rechner: { $address }
link-window-share = Geteilt: { $share }, nur lesbar
link-window-off = Link ist aus — Befehle → Link: Anrufe annehmen
link-window-nobody = Niemand ist verbunden
link-window-peer = { $name } · ID { $id } · { $addr } · seit { $since }
link-window-hint = F8 trennt die markierte · Strg+Alt+L alle · Esc schließt
link-hung-up-one = Link: Verbindung von { $name } getrennt
link-calling = Anruf bei { $host }: der Code auf seinem Bildschirm muss { $code } sein
link-on = Link an — dieser Rechner ist ID { $id } und teilt { $share } nur lesbar
link-off = Link aus: Anrufe werden nicht mehr angenommen
link-failed = Link konnte nicht starten: { $error }
link-opened = Link: { $name } liest { $share } — Strg+Alt+L legt auf
link-closed = Link: { $name } hat aufgelegt
link-hung-up = Link: alle Anrufer getrennt
link-no-share = Link teilt einen Ordner dieses Rechners: zuerst das Panel auf einen Ordner stellen
link-call-title = Link-Anruf
link-call-from = { $name } (ID { $id }, { $addr }) ruft an
link-call-share = und möchte { $share } lesen, nur lesbar.
link-call-code = Nur annehmen, wenn der Anrufer den Code { $code } sieht
link-call-gone = der Link-Anruf blieb unbeantwortet
tunnel-title = Tunnel: [lokal:]Host:Port
tunnel-list-title = Tunnel
tunnel-none = kein Tunnel offen
tunnel-open = Tunnel offen: { $what }
tunnel-closed = Tunnel geschlossen
tunnel-failed = { $what }: { $why }
tunnel-needs-connection = ein Tunnel läuft über eine Verbindung: mit Alt+N eine öffnen
s3-profile-title = AWS-Profil für { $service }
s3-profile-env = Umgebung — die AWS_*-Variablen, sonst das Profil default
s3-profile-anonymous = Anonym — keine Schlüssel, für einen Bucket, den jeder lesen darf
s3-profile-no-keys = keine Schlüssel
s3-profile-hint = Enter: Anfragen dieses Dienstes mit dem Profil signieren; Einstellungen speichern behält es · Esc
s3-profile-none = kein Objektspeicher eingerichtet: zuerst einen [[s3]]-Block in fcmd.toml anlegen
s3-profile-no-service = welcher Dienst? in einen seiner Buckets gehen oder den Cursor auf seine s3://-Zeile in den Sitzungen setzen
s3-profile-keyless = Profil { $profile } enthält keinen Zugriffsschlüssel: es meldet sich anders an (SSO, eine Rolle), was nur die AWS-Werkzeuge beherrschen
s3-profile-set = { $service } signiert jetzt als { $profile }, Region { $region }
s3-profile-set-anonymous = { $service } verwendet jetzt keine Schlüssel: liest Öffentliches und schreibt nichts
s3-profile-missing = { $service }: für { $profile } wurden keine Schlüssel gefunden, also kann nur Öffentliches gelesen werden
s3-link-title = Link zu { $name }, gültig für
s3-link-hour = 1 Stunde
s3-link-day = 24 Stunden
s3-link-week = 7 Tage
s3-link-hint = Enter: Link hier signieren und kopieren; wer ihn hat, kann das Objekt bis dahin lesen · Esc
s3-link-not-here = ein Link führt zu einem Objekt: den Cursor auf eine Datei in einem Bucket setzen
s3-link-copied = Link zu { $name } in die Zwischenablage kopiert, gültig für { $time }
s3-link-failed = kein Link zu { $name }: { $why }
menu-connections = Verbindungen
menu-sites-import = Sitzungen importieren…
menu-disconnect = Verbindung trennen
menu-s3-profile = AWS-Profil eines Objektspeichers…
menu-s3-link = Freigabelink zu einem Objekt…
menu-user-menu = Benutzer&menü
menu-associations = D&ateizuordnungen
menu-folder-shortcuts = Ordner-&Kurzwahlen
menu-plugin-commands = Pl&ugin-Befehle
menu-screens-list = Fe&nsterliste
menu-macro-record = Makro auf&zeichnen
menu-macro-list = Makros
menu-task-list = Aufgaben&liste
menu-system-settings = Systemeinstellun&gen
menu-panel-settings = &Fenstereinstellungen
menu-interface-settings = Oberflächene&instellungen
menu-languages = Sprac&hen
menu-themes = Fa&rbschemata
menu-confirmations = Bestätigu&ngen
menu-viewer-settings = Eins&tellungen der Ansicht
menu-editor-settings = &Einstellungen des Editors
menu-codepages = &Zeichensätze
menu-sort-groups = S&ortiergruppen
menu-mask-groups = Datei&masken
menu-settings-all = Er&weiterte Einstellungen
menu-highlighting = &Dateihervorhebung
menu-plugins-config = Plugin-Konfig&uration
menu-help = Hi&lfe
menu-save-setup = Einstellungen &speichern
menu-quit = Beenden
opt-natural-sort = Natürliche Zahlenfolge
opt-allow-reverse = Umgekehrte Sortierung erlauben
opt-select-folders = Masken wählen auch Ordner aus
opt-size-one-filesystem = Ordnergrößen bleiben auf einem Dateisystem
cmd-no-network-name = Ein Pfad auf dieser Platte hat keinen Netzwerknamen
opt-trash = Systempapierkorb verwenden
opt-system-copy = Kopierfunktion des Systems verwenden
opt-save-history = Verlauf zwischen Sitzungen behalten
opt-history-lifetime = Lebensdauer des Verlaufs, in Tagen
opt-forever = für immer
opt-fetch-limit = Größenbegrenzung für entfernte Dateien
opt-keepalive = SSH-Keep-alive
opt-off = aus
opt-show-hidden = Versteckte und Systemdateien anzeigen
opt-column-titles = Spaltentitel anzeigen
opt-status-line = Statuszeile anzeigen
opt-scrollbar = Scrollbalken anzeigen
opt-free-space = Freien Speicher anzeigen
opt-auto-refresh = Panel automatisch aktualisieren
opt-mark-openable = Dateien markieren, die Enter öffnet (»)
enter-opens-archive = Enter: als Archiv öffnen ({ $format })
enter-opens-message = Enter: Nachricht öffnen
enter-opens-mailbox = Enter: als Postfach öffnen
enter-opens-database = Enter: als Datenbank öffnen
enter-opens-json = Enter: als Baum öffnen
enter-opens-disc = Enter: als Disc-Abbild öffnen
opt-dirs-first = Ordner zuerst
opt-selected-first = Ausgewählte Dateien zuerst
opt-reverse = Umgekehrte Reihenfolge
opt-view = Fensteransicht
opt-sort = Sortieren nach
opt-quick-search = Schnellsuche
opt-quick-alt = mit Alt
opt-quick-plain = mit Buchstaben
opt-key-bar = Tastenleiste anzeigen
opt-status-bar = Statusleiste anzeigen
opt-syntax = Erkannte Sprachen einfärben
opt-markdown = Markdown lesefertig gesetzt
opt-table = Eine .csv oder .jsonl als Tabelle öffnen
opt-keymap = Tastenbelegung
opt-clock = Uhr in der Ecke
opt-window-title = Den aktuellen Ort im Fenstertitel des Terminals anzeigen
opt-mouse = Mausunterstützung
opt-clipboard = Ablage über das Terminal (OSC 52)
opt-command-screen = Die Ausgabe eines Befehls zeigen, während er läuft
opt-menu-always = Menüleiste immer anzeigen
opt-save-exit = Einstellungen beim Beenden speichern
opt-confirm-delete = Löschen
opt-confirm-overwrite = Überschreiben
opt-confirm-exit = Beenden
opt-confirm-editor = Editor mit ungespeicherten Änderungen verlassen
opt-applied = Einstellungen übernommen
opt-saved = gespeichert in { $path }
opt-set-title = { $key }
opt-set = { $key } = { $value }
opt-not-a-toggle = Keine Ja-Nein-Einstellung: Enter gibt einen Wert ein
opt-settings-hint = ↑↓ wählen · tippen filtert · Enter oder F4 Wert · Leer umschalten · Entf Standard · Esc schließen
opt-language-set = Sprache: { $name }
sort-name = Name
sort-ext = Erweiterung
sort-size = Größe
sort-mtime = Datum
sort-btime = Erstellt
sort-atime = Zugriff
sort-descr = Beschreibung
sort-owner = Besitzer
sort-git = Git-Status
key-sort-descr = Beschr
key-sort-owner = Besitz
sort-none = Unsortiert
sort-set = Sortierung: { $name }
btn-ok = OK
pick-hint = ↑↓ wählen · tippen filtert · Enter übernehmen · Esc schließen
pick-empty = (nichts zur Auswahl)
# ------------------------------------------------- die drei Verläufe (SPEC 06 §6)
hist-pinned = { $line } ist angeheftet · nichts verdrängt sie mehr
hist-unpinned = { $line } ist nicht mehr angeheftet
hist-is-pinned = { $line } ist angeheftet · erst Einfg löst sie
hist-clear-body = Diesen Verlauf von allem leeren, was nicht angeheftet ist?
hist-cleared = der Verlauf ist leer bis auf das Angeheftete
history-hint = ↑↓ wählen · Enter übernehmen · Einfg anheften · Umschalt+Entf eine · Entf alle · Esc schließen


# ------------------------------------------------- session editor (SPEC 10 §3.5)
site-new = Neue Verbindung
site-edit = Verbindung ändern
site-name = Name
site-host = Host
site-port = Port
site-user = Benutzer
link-title = Verknüpfung erstellen
link-name = Die Verknüpfung
link-kind = Art
link-kind-relative = symbolisch, relativ — übersteht das Verschieben des Baums
link-kind-absolute = symbolisch, absolut — übersteht das Verschieben der Verknüpfung
link-kind-hard = hart — ein zweiter Name für dieselbe Datei
menu-colors = F&arben…
palette-title = Farben von { $theme }
palette-hint = Eingabe Farbe · F2 speichern · Esc schließen
palette-ask = Eine Farbe für { $key }
palette-bad-color = { $value } ist keine Farbe (ein Name, 0–255 oder #rrggbb)
palette-saved = die Farben wurden in das Thema { $theme } geschrieben
palette-unsaved = die Farben sind nur auf dem Bildschirm geändert — F2 schreibt sie
opt-viewer-status-line = Oberste Zeile anzeigen (Name und Position)
opt-viewer-scrollbar = Scrollbalken anzeigen
opt-viewer-key-bar = Tastenleiste anzeigen
opt-viewer-wrap = Lange Zeilen
opt-viewer-wrap-off = nicht umbrechen
opt-viewer-wrap-char = am Rand umbrechen
opt-viewer-wrap-word = am Wort umbrechen
opt-viewer-tab-width = Tabulatorbreite
opt-viewer-remember = Position und Codepage jeder Datei merken
opt-editor-tabs = Tabulatoren
opt-editor-tabs-keep = unverändert lassen
opt-editor-tabs-typed = neu getippte umwandeln
opt-editor-tabs-all = beim Öffnen alle umwandeln
opt-editor-tab-width = Tabulatorbreite
opt-editor-auto-indent = Einzug der Zeile darüber übernehmen
opt-editor-whitespace = Leerzeichen und Tabulatoren zeigen
opt-editor-cursor-after = Der Cursor landet hinter dem Gefundenen
opt-editor-beyond-eol = Der Cursor darf über das Zeilenende hinaus
opt-editor-trim-trailing = Leerzeichen am Zeilenende beim Speichern entfernen
editor-not-a-character = diese Taste hat kein Zeichen zum Einfügen
paste-one-line =
    { $count ->
        [one] nur die erste Zeile eingefügt · eine weitere Zeile weggelassen
       *[other] nur die erste Zeile eingefügt · { $count } weitere Zeilen weggelassen
    }
clip-names =
    { $count ->
        [one] ein Name in der Ablage
       *[other] { $count } Namen in der Ablage
    }
clip-paths =
    { $count ->
        [one] ein Pfad in der Ablage
       *[other] { $count } Pfade in der Ablage
    }
clip-line = die Befehlszeile liegt in der Ablage
clip-selection = das Markierte liegt in der Ablage
clip-off = die Ablage ist abgeschaltet — `ui.clipboard` in den Einstellungen
history-gone = { $name } ist nicht mehr da
hl-new = Neue Farbgruppe
hl-edit = Farbgruppe
# ------------------------------------------------- die Unterschiede (SPEC 05 §3)
diff-title = Unterschiede
menu-diff = Z&wei Dateien vergleichen
diff-needs-two = Den Cursor in jedem Panel auf eine Datei setzen
diff-not-here = { $name } ist keine Datei auf dieser Platte
diff-too-big = { $name } ist größer als { $most }
diff-same = Die beiden Dateien sind gleich
diff-where = Block { $at } von { $count } · -{ $removed } +{ $added } Zeilen
diff-no-next = Der letzte Unterschied
diff-no-previous = Der erste Unterschied
diff-hint = Alt+↑↓ Blöcke · Tab Seite · F5 übernehmen · F2 schreiben · U vereint · Shift+F2 Patch · W C E ignorieren · Esc
diff-hint-git = Alt+↑↓ Blöcke · S Block vormerken · Tab Seite · F5 übernehmen · F2 schreiben · Esc schließen
diff-hint-git-staged = Alt+↑↓ Blöcke · S Block aus dem Index · Tab Seite · F5 übernehmen · F2 schreiben · Esc schließen
diff-stage-edited = der Diff hat ungeschriebene Übernahmen: zuerst F2, dann S
diff-merged-left = Die linke Datei hat diesen Unterschied übernommen
diff-merged-right = Die rechte Datei hat diesen Unterschied übernommen
diff-no-hunk-here = Kein Unterschied oben am Bildschirm — Alt+↓ bringt einen hierher
diff-nothing-to-write = Es wurde nichts übernommen
diff-written = { $count } geschrieben
diff-unwritten = Eine Übernahme ist nicht geschrieben — F2 schreibt sie, noch einmal Esc verwirft sie
diff-ignore-space-on = Leerzeichen ignoriert
diff-ignore-space-off = Leerzeichen zählen wieder
diff-ignore-case-on = Groß- und Kleinschreibung ignoriert
diff-ignore-case-off = Groß- und Kleinschreibung zählt wieder
diff-ignore-eol-on = Zeilenenden ignoriert
diff-ignore-eol-off = Zeilenenden zählen wieder

grab-hint = ↑↓←→ bewegen · Umschalt+↑↓←→ markieren · Ctrl+A alles · Enter kopieren · Esc schließen
grab-copied = { $rows } Bildschirmzeilen kopiert

# ------------------------------------------------- die Codepages (SPEC 05 §1.12)
cp-title = Codepages
cp-name-title = Wie diese Codepage heißen soll
cp-set = Gelesen als { $name }
menu-panel-names = Codepage der Namen…
names-title = Namen lesen als
names-system = Wie das System sie angibt
names-set = Namen gelesen als { $name }
names-system-set = Namen wie das System sie angibt
names-not-here = Ein Name auf diesem System sind keine Bytes, es gibt also keine zweite Lesart
cp-marked = { $name } gehört zu denen, die F8 durchgeht
cp-unmarked = { $name } gehört nicht mehr zu denen, die F8 durchgeht
cp-hint = ↑↓ wählen · Enter so lesen · Einfg für F8 markieren · F4 umbenennen · Esc schließen

# ------------------------------------------------- die benannten Maskengruppen (SPEC 02 §5b)
mg-title = Maskengruppe
mg-name = Name
mg-mask = Masken
mg-hint = Einfg fügt eine Gruppe hinzu, Entf entfernt sie, F4 bearbeitet · ein `·` markiert die drei eingebauten
mg-saved = <{ $name }> gilt; Einstellungen speichern schreibt es in die Datei
mg-removed = <{ $name }> ist weg
mg-bad = <{ $name }>: { $problem }
mg-needs-name = ein Name ohne Leerzeichen, Kommas und spitze Klammern
mg-needs-mask = eine Gruppe, die für nichts steht, trifft nichts
mg-built-in = <{ $name }> ist eine der drei eingebauten · F4 gibt ihr andere Masken

sg-title = Sortiergruppe
sg-name = Name
sg-mask = Masken
sg-place = Wohin
sg-place-front = vor den übrigen
sg-place-back = hinter den übrigen
sg-hint = Einfg fügt ein Band hinzu, Entf entfernt eines, F4 bearbeitet, Strg+↑↓ verschiebt
sg-saved = Das Band gilt; Einstellungen speichern schreibt es
sg-removed = { $name } ist weg
sg-bad = { $name }: { $problem }
sg-needs-mask = ein Band ohne Maske würde nichts enthalten
hl-name = Name
hl-mask = Maske oder Masken
hl-kind = Gilt für
hl-kind-both = Dateien und Ordner
hl-kind-file = nur Dateien
hl-kind-dir = nur Ordner
hl-size = Größe (1M-10M, -4K, 1G-)
hl-age = Alter in Tagen (<=1, >=30, 7-30)
hl-date-field = Das Alter betrifft
hl-attrs = Attribute (h r x s b, - für "darf nicht")
hl-fg = Farbe (#d7875f, red, file.archive)
hl-bg = Hintergrund, genauso geschrieben
hl-hint = ↑↓ wählen · Enter/F4 ändern · Ins neu · Del löschen · Ctrl+↑↓ verschieben · Esc zu
hl-saved = Gruppe gilt · Optionen → Einstellungen speichern schreibt sie in die Datei
hl-removed = { $name } entfernt · Optionen → Einstellungen speichern schreibt es in die Datei
hl-bad = { $name }: { $problem }
filter-off = Kein Filter: alle Namen
filter-hint = ↑↓ wählen · Enter verwenden · F4 bearbeiten · Einfg neu · Entf entfernen · Esc schließen
filter-new = Neuer Filter
filter-edit = Filter
filter-name-hint = mit Namen bleibt er im Filtermenü; ohne wird er einmal verwendet
filter-applied = Filter aktiv: { $name }
filter-cleared = Filter aus
filter-saved = { $name } ist im Panel und im Filtermenü · Optionen → Einstellungen speichern schreibt ihn in die Datei
filter-removed = { $name } ist weg · Optionen → Einstellungen speichern schreibt es in die Datei
editor-no-block = es ist nichts ausgewählt
editor-unique = { $count } wiederholte Zeilen entfernt
editor-no-bracket = hier ist keine Klammer, oder keine passt zu ihr
editor-tabs-expanded = Tabulatoren in { $lines } Zeilen umgewandelt — das Speichern schreibt es
site-protocol = Protokoll
site-protocol-sftp = SFTP (über SSH)
site-protocol-ftp = FTP
site-protocol-ftps = FTP mit TLS
site-protocol-dav = WebDAV
site-protocol-davs = WebDAV über HTTPS
site-auth = Anmeldung
site-auth-agent = SSH-Agent
site-auth-key = Schlüsseldatei
site-auth-ask = nach Kennwort fragen
site-key-file = Schlüsseldatei
site-start-dir = Entfernter Ordner
site-group = Gruppe
site-keepalive = Keep-alive (s)
site-compress = Komprimierung
site-page-session = Sitzung
site-page-environment = Umgebung
site-page-directories = Verzeichnisse
site-page-sftp = SFTP
site-password-note = Es wird kein Passwort gespeichert: es wird beim Verbinden erfragt.
site-env-eol = Zeilenenden umwandeln (noch nicht)
site-env-utf8 = Namen als UTF-8 erzwingen (noch nicht)
site-jump = Sprung-Host
site-jump-note = Erreicht über diesen Host: host, benutzer@host oder benutzer@host:port. Leer heißt direkt zum Server.
site-sftp-ciphers = Verschlüsselungsverfahren wählen (noch nicht)
btn-connect = Verbinden
site-needs-host = eine Verbindung braucht einen Host
site-needs-key = Schlüsseldatei wählen oder eine andere Anmeldung
site-bad-port = `{ $port }` ist keine Zahl
site-stored = Verbindung gespeichert: { $name } (Shift+F9 behält sie)
# ------------------------------------------------- Strukturfenster (SPEC 05 §1.8)
key-struct = Strukt
key-markdown = MD
key-table = Tabelle
key-filter = Filter
key-decompile = Dekomp
key-next = Weiter
key-prev = Zurück
key-codepages = CodeSt
key-goto = GeheZu
key-to-panel = Panel
key-blame = Blame
viewer-structure = Struktur
viewer-structure-hint = ↑↓ Zeile · Eingabe springen · Tab Inhalt · Shift+F11 schließen
viewer-structure-hint-tab = Tab bringt die Tasten hierher
viewer-no-structure = nichts zu entschlüsseln: dieses Format kennt das Fenster nicht
viewer-no-target = diese Zeile zeigt auf keine Stelle der Datei
viewer-form-opened = Das Formular, als der Text, den Delphi dafür zeigt. F4 führt zu den Bytes zurück.
viewer-metadata-opened = Der ganze Text, zum Lesen gesetzt. F4 führt zu den Bytes zurück.
viewer-went-to = gesprungen zu { $offset }
viewer-in-panel = das Panel steht auf { $name }
viewer-not-in-panel = { $name } ist nicht in diesem Panel
viewer-no-more-files = keine weiteren Dateien im Panel
editor-unsaved-for-viewer = zuerst speichern: der Betrachter liest die Datei von der Platte
# ------------------------------------------------- Befehlszeile (SPEC 06 §7)
cmd-running = läuft: { $command }
prompt-panelize = Befehl, dessen Ausgabe die Dateien nennt
prompt-viewer-filter = Befehl, dessen Ausgabe statt der Datei gelesen wird
learn-title = Welche Tasten dieses Terminal sendet
learn-hint = Tasten drücken. Eine helle Zelle ist angekommen; zweimal Esc beendet.
learn-last = zuletzt: { $key } — { $command }
learn-unbound = an nichts gebunden
recode-title = Neu schreiben als
recode-what = { $count } Dateien
recode-from = Was sie jetzt sind
recode-to = Schreiben als
recode-auto = pro Datei erkennen
recode-eol = Zeilenenden
recode-eol-keep = unverändert lassen
recode-working = { $count } Dateien werden neu geschrieben
recode-done = { $changed } geschrieben, { $same } schon so, { $failed } abgelehnt
menu-recode = Neu schreiben als…
panelize-title = { $command }
panelize-done = { $count } Dateien, { $dropped } Zeilen übersprungen
panelize-nothing = { $command }: keine Zeile nennt eine vorhandene Datei
cmd-interrupted = Unterbrechung an den Befehl gesendet
cmd-done = { $command } beendet
cmd-failed = { $command } endete mit { $code }
cmd-busy = es läuft schon ein Befehl
shell-not-kept = { $shell } hat seine Eingabeaufforderung nicht rechtzeitig markiert: jeder Befehl läuft jetzt für sich, wie zuvor
prompt-apply = Befehl für jede der { $count } Dateien:
cmd-apply-no-ask = ein Befehl, der nach einem Wert fragt, lässt sich nicht Datei für Datei anwenden
cmd-apply-progress = { $command }  ({ $done } von { $total })
cmd-apply-stopped = nach { $done } von { $total } abgebrochen: { $command } ist fehlgeschlagen
cmd-not-remote = ein Befehl braucht ein lokales Verzeichnis; dieses Fenster ist auf einem Server
cmd-no-history = der Befehlsverlauf ist leer
cmd-no-previous = es gibt kein Zurück
cmd-no-such-dir = { $path }: kein solches Verzeichnis
cmd-no-such-path = { $path }: keine solche Datei oder Verzeichnis
cmd-no-selection = nichts ausgewählt
cmd-condition-false = nicht ausgeführt: { $command }
cmd-screen-cleared = Bildschirm geleert
cmd-stack-empty = der Verzeichnisstapel ist leer
cmd-stack-cleared = Verzeichnisstapel geleert
cmd-pushed = { $count } Verzeichnisse auf dem Stapel
cmd-environment = Umgebung
cmd-set = { $name } = { $value }
cmd-not-set = { $name } ist nicht gesetzt
user-screen-title = Ausgabe — { $lines } Zeilen, ab Zeile { $at }
user-screen-empty = (noch nichts ausgeführt)
viewer-no-branch = diese Zeile hat keine Adresse zum Folgen
viewer-no-back = es gibt kein Zurück

# ------------------------------------------------- Dateisuche (SPEC 06 §1)
folders-title = Ordner finden
folders-reading = Die Ordner werden gelesen…
folders-read = { $count } Ordner
folders-capped = { $count } Ordner, so weit das Limit reicht
folders-local-only = die Ordnerliste ist die dieses Rechners; ein Server hat seinen Verlauf und die Favoriten
find-title = Datei suchen
find-mask = Dateimaske oder Masken
find-size = Größe (100M, 1M-1G, -4K)
find-text = Enthält den Text
find-case = Groß-/Kleinschreibung
find-words = Nur ganze Wörter
find-hex = Der Text oben ist ein Hex-Muster
find-not = Dateien, die ihn NICHT enthalten
find-scope = Suchen in
find-scope-panel = diesem Ordner
find-scope-tree = diesem Ordner und darunter
find-scope-selection = den markierten Ordnern
find-scope-root = ab der Wurzel dieses Laufwerks
find-scope-other = dem anderen Panel und darunter
find-links = Symbolischen Verknüpfungen folgen
find-dirs = Ordner auch in den Ergebnissen
find-archives = In Archiven
find-results = { $count } gefunden · { $files } Dateien und { $dirs } Ordner geprüft
find-done = { $count } in { $files } Dateien gefunden · { $elapsed }
find-none = nichts gefunden
find-stopped = nach { $files } Dateien abgebrochen
find-hint = ↑↓ wählen · Enter hingehen · F3 ansehen · F4 bearbeiten · F5 ins Panel · Esc stoppen
find-hint-done = ↑↓ wählen · Enter hingehen · F3 ansehen · F4 bearbeiten · F5 ins Panel · Esc schließen
find-panelised = { $count } Ergebnisse im Panel
find-needs-mask = eine Maske wird gebraucht: `*` heißt jede Datei
find-bad-size = `{ $text }` ist keine Größe — { $error }

# ------------------------------------------------- replace across files
replace-title = In Dateien ersetzen
replace-needle = Suchen nach
replace-with = Ersetzen durch
replace-case = Groß-/Kleinschreibung
replace-words = Nur ganze Wörter
replace-pattern = Der Text oben ist ein regulärer Ausdruck
replace-hex = Beide sind Hex-Bytes
replace-scope = { $count } Dateien markiert
replace-needs-needle = es gibt nichts zu suchen
replace-confirm-title = Ersetzen
replace-confirm-body = { $count } Vorkommen in { $files } Dateien würden sich ändern.
replace-nothing = nichts zu ersetzen: keine Datei würde sich ändern
replace-done = { $count } Vorkommen in { $files } Dateien ersetzt

# ── Archive (SPEC 04 §4) ────────────────────────────────────────────────────────────────
arc-writing-back = { $name } geht zurück in das Archiv
arc-move-out = um etwas aus einem Archiv zu holen, kopiere es mit F5
arc-add-files-only = einzeln kommen nur Dateien hinein; Shift+F1 legt ein ganzes Verzeichnis hinein

rename-title = Mehrere umbenennen
rename-name = Name
rename-ext = Erweiterung
rename-search = Suchen nach
rename-replace = Ersetzen durch
rename-regex = Regulärer Ausdruck ($1 im Ersatz)
rename-case = Buchstaben
rename-case-same = wie sie sind
rename-case-lower = klein
rename-case-upper = GROSS
rename-case-title = Jedes Wort Groß
rename-case-sentence = Nur der erste Buchstabe
rename-counter = Zähler: Start, Schritt, Stellen
rename-fields = [N] Name  [E] Erweiterung  [N1-3] Teil  [C] Zähler  [d] [t] Datum, Zeit  [P] Ordner
rename-not-in-archive = mehrere Dateien werden in einem Ordner umbenannt, nicht in einem Archiv: dort benennt F6 einen Eintrag um
rename-bad-counter = der Zähler sind drei ganze Zahlen, Start, Schritt, Stellen: { $counter } ist es nicht
rename-cannot = kann nicht umbenennen: { $why }
rename-problem-empty = kein Name übrig
rename-problem-invalid = kein Name, den eine Datei haben kann
rename-problem-twice = eine andere Datei bekommt diesen Namen auch
rename-problem-exists = eine Datei dieses Namens ist schon da
rename-more = … und { $count } weitere
rename-blocked =
    { $count ->
        [one] eine Datei kann ihren neuen Namen nicht bekommen: nichts wird umbenannt, bis sie es kann
       *[other] { $count } Dateien können ihre neuen Namen nicht bekommen: nichts wird umbenannt, bis sie es können
    }
rename-summary = { $count } von { $total } ändern sich
rename-nothing = kein Name ändert sich
rename-nothing-to-undo = es gibt keine Mehrfach-Umbenennung zum Rückgängigmachen
rename-done =
    { $count ->
        [one] eine Datei umbenannt · rückgängig im Menü Dateien
       *[other] { $count } Dateien umbenannt · rückgängig im Menü Dateien
    }
rename-undone =
    { $count ->
        [one] ein Name zurückgesetzt
       *[other] { $count } Namen zurückgesetzt
    }
pack-title = Zum Archiv hinzufügen
pack-name = Archiv
pack-format = Format
pack-level = Kompression
pack-solid = Solide Blöcke (7z: kleiner, langsamer für eine Datei)
pack-delete-after = Dateien nach dem Archivieren löschen
pack-level-normal = normal
pack-level-fast = schnell
pack-level-best = maximal
pack-scope = { $count } Dateien ausgewählt
pack-needs-name = das Archiv braucht einen Namen
pack-format-read-only = { $format } wird hier gelesen, nicht geschrieben: wähle ein anderes Format oder einen anderen Namen
pack-single-one-file = ein { $format } enthält genau eine Datei: wähle eine aus, oder nimm { $tar } für einen Ordner oder mehrere Dateien
unpack-title = Aus Archiv entpacken
unpack-to = Entpacken nach
unpack-scope = aus { $name }
unpack-not-an-archive = kein Archiv, das wir lesen können

# ── die besonderen Panel-Arten (SPEC 02 §7) ─────────────────────────────────────────────
panel-quick-view = Schnellansicht
panel-info = Informationen
panel-tree = Baum
compare-done = { $left } links, { $right } rechts unterscheiden sich
cmp-subdirs = In die Unterverzeichnisse gehen
cmp-depth = Wie tief (0 = bis ganz unten)
cmp-trees-title = Was sich unterscheidet
cmp-trees-working = vergleiche die Bäume: { $seen } Dateien, { $read } gelesen
cmp-trees-done = { $differ } unterschiedlich, { $left } nur links, { $right } nur rechts, von { $pairs } Paaren
cmp-trees-same = die beiden Bäume sind gleich ({ $pairs } Paare, { $same } geprüft)
menu-duplicates = Duplikate finden
dup-title = Doppelte Dateien
dup-working = suche Duplikate: { $seen } Dateien, { $hashed } gelesen
dup-done = { $groups } Gruppen von Kopien, { $files } Dateien, { $wasted } verschwendet
dup-none = hier ist nichts eine Kopie von etwas anderem ({ $seen } Dateien)
dup-stopped = nach { $seen } Dateien angehalten
dup-partial = vorzeitig angehalten
cmp-title = Vergleich
cmp-case = Namen mit Groß- und Kleinschreibung vergleichen
cmp-size = Eine andere Größe ist ein Unterschied
cmp-time = Eine andere Zeit ist ein Unterschied
cmp-seconds = Zeiten mit so vielen Sekunden Abstand sind derselbe Moment
cmp-contents = Die Bytes lesen
cmp-when-time = Nur lesen, wenn die Zeiten abweichen
cmp-fragment = Nur die ersten so viele KiB lesen (0 = alles)
cmp-ignore-eol = Zeilenenden allein sind kein Unterschied
cmp-selected = Nur das Ausgewählte
cmp-stop = Beim ersten Unterschied anhalten
cmp-newer = Nur die neuere Kopie auswählen
menu-compare-setup = Vergleich mit Optionen
compare-contents-eol-ignored = { $count } unterscheiden sich nur in den Zeilenenden, ignoriert
compare-contents-trusted = { $count } ohne Lesen als gleich angenommen
compare-contents-working = Inhalte werden verglichen: { $done } von { $total }
compare-contents-done = { $differ } von { $pairs } Paaren unterscheiden sich
compare-contents-same = alle { $pairs } Paare sind identisch
compare-contents-none = keine Datei hat auf beiden Seiten denselben Namen
compare-contents-local = der Inhaltsvergleich braucht beide Fenster auf einem lokalen Dateisystem
compare-contents-eol = { $count } nur in den Zeilenenden
compare-contents-only = { $count } nur auf einer Seite
compare-contents-unread = { $count } nicht lesbar
compare-contents-stopped = Vergleich abgebrochen
quick-view-directory = { $name } ist ein Verzeichnis — F3 misst es
quick-view-not-here = die Bytes sind nicht hier: F3 holt sie zuerst
quick-view-reading = wird aus dem Container gelesen…
info-path = Pfad
info-kind = Art
info-kind-local = ein Verzeichnis auf diesem Rechner
info-kind-remote = auf { $host }
info-kind-archive = in { $name }
info-kind-list = eine Dateiliste
info-device = Laufwerk
info-folder = Ordner
info-device-value = { $total }, { $free } frei, Cluster { $cluster }
info-slack = Verschnitt
info-filesystem = Dateisystem
info-mount = Eingehängt
info-git = Repository
info-git-clean = wie im Index
info-git-differing = { $count } von { $tracked } weichen vom Index ab
info-git-uncounted = nicht gezählt
info-git-merge = Merge läuft
info-git-rebase = Rebase läuft
info-git-cherry-pick = Cherry-Pick läuft
info-git-revert = Revert läuft
info-git-bisect = Bisect läuft
info-memory = Speicher
info-memory-value = { $free } frei von { $total }
info-memory-total = { $total }
info-contents = Enthält
info-contents-value = { $files } Dateien, { $dirs } Verzeichnisse, { $bytes }
info-selected = Ausgewählt
info-selected-value = { $count } Dateien, { $bytes }
info-cursor = Cursor
info-size = Größe
info-modified = Geändert
info-description = Beschreibung
key-mark = Marke
key-asm = Asm
key-block = Block
key-screens = Schirme
key-site-edit = SitzBrb
key-site-new = SitzNeu
key-site-forget = SitzLös
key-ai-edit = Ändern
key-ai-new = Neu
key-ai-remove = Entf
key-ai-forget = Entf
key-ai-threads = Verlauf
hex-needs-a-file = dieser Puffer hat keine Datei, aus der Bytes kämen
hex-save-first = zuerst speichern: die beiden Editoren können einander keine ungespeicherten Änderungen übergeben

hex-block-title = Block
hex-op-write = { $size } in eine Datei schreiben
hex-op-read = Eine Datei bei { $at } einlesen
hex-op-insert = Nullbytes bei { $at } einfügen
hex-op-copy = Bytes von anderswo nach { $at } kopieren
hex-op-move = Bytes von anderswo nach { $at } verschieben
hex-op-fill = { $size } mit einem Byte füllen
hex-op-xor = { $size } mit einem Schlüssel exklusiv-odern
hex-op-delete = { $size } löschen — aus { $was } wird { $becomes }
hex-write-title = Block schreiben nach
hex-read-title = Welche Datei einlesen
hex-fill-title = Mit welchem Byte füllen (hex)
hex-xor-title = Mit welchem Schlüssel (hex)
hex-insert-title = Wie viele Nullbytes
hex-copy-title = Woher kopieren — Position und Länge (hex)
hex-move-title = Woher verschieben — Position und Länge (hex)
hex-not-hex = das sind keine Hexziffern
hex-not-a-count = das ist keine Byteanzahl
hex-not-a-range = das ist keine Position mit einer Länge in Hexadezimal
hex-range-outside = dieser Bereich liegt außerhalb der Datei ({ $size })
hex-move-into-itself = ein Block kann nicht in sich selbst verschoben werden
hex-filled = { $size } gefüllt
hex-xored = { $size } exklusiv-odert — das ist keine Verschlüsselung
hex-written = { $size } nach { $name } geschrieben
hex-read-done = { $size } aus { $name } gelesen
hex-inserted = { $size } Nullen eingefügt
hex-deleted = { $size } gelöscht
hex-device = { $name }: ein Gerät mit { $size }, nur lesend geöffnet
asm-title = Bei { $at } assemblieren ({ $arch })
asm-no-arch = { $arch } ist keine Architektur, die wir assemblieren können
asm-written = { $text } — { $bytes }
asm-written-longer = { $text } — { $bytes } ({ $grew } Bytes länger)
screens-title = Bildschirme
screens-panels = Fenster
quit-title = FinalCommander verlassen
quit-body = Beenden?
screens-quit-title = Ungespeicherte Änderungen
screens-quit-body = Diese Bildschirme enthalten ungeschriebene Änderungen:
macro-recording = Makro wird aufgezeichnet · Ctrl+. beendet
macro-empty = es wurde nichts aufgezeichnet
macro-dropped = Aufzeichnung verworfen
macro-key-title = Welche Taste
macro-key-body = { $steps } Schritte aufgezeichnet. Drücken Sie die Taste für dieses Makro, oder Esc zum Verwerfen.
macro-describe = Wofür ist das Makro auf { $key }
macro-saved = Makro auf { $key } gespeichert, { $steps } Schritte
macro-none = noch keine Makros · Ctrl+. zeichnet eins auf
macro-list-title = Makros
macro-play-title = Wie soll es ablaufen
macro-play-once = Einmal, ab der Cursorzeile
macro-play-each = Einmal für jede ausgewählte Datei
macro-sure-title = Dieses Makro ausführen
macro-sure-body = Das Makro auf { $key } kopiert, verschiebt, löscht oder überschreibt. Ausführen?
macro-too-deep = ein Makro kann sich nicht endlos selbst aufrufen
plugin-list-title = Plugin-Befehle
plugin-none-title = Keine Plugins installiert
plugin-none-open = Plugin-Ordner öffnen ({ $dir })
plugin-none-help = Wie Plugins funktionieren und wo es welche gibt
plugin-help-heading = Plugins
plugin-why-off = ausgeschaltet unter Optionen → Plugin-Konfiguration
plugin-why-panel = nur in den Panels
plugin-why-viewer = nur im Betrachter
plugin-why-editor = nur im Editor
plugin-why-local = braucht einen Ordner auf den Laufwerken dieses Rechners
plugin-why-files = braucht eine Datei unter dem Cursor oder markiert
plugin-why-masks = nur für { $masks }
plugin-why-bad-mask = seine Maske ist falsch: { $error }
plugin-why-here = braucht { $names } in diesem Ordner
plugin-why-inside = braucht { $names } hier oder in einem Ordner darüber
plugin-cannot = { $label }: { $why }
plugin-running = { $label }…
plugin-on-selected = für { $count } ausgewählte Datei(en)
plugin-failed = { $id }: { $why }
plugin-unknown-command = ein Plugin verlangte `{ $id }`, das ist kein Befehl
hex-copied = { $size } von { $from } kopiert
hex-moved = { $size } von { $from } verschoben
menu-calculator = Taschen&rechner
menu-terminal = Terminal
calc-title = Rechner
calc-decimal = dezimal
calc-hex = hex
calc-octal = oktal
calc-binary = binär
calc-characters = Zeichen

# The archive commands (Shift+F3) and the two parts of the order that are not the key.
arc-commands-title = Archivbefehle
arc-password = Passwort für { $name }
arc-op-test = { $name } testen
arc-op-extract-here = { $name } hierher entpacken
arc-op-extract-to = { $name } entpacken nach…
arc-op-delete = { $name } löschen
arc-op-add = Dateien zu einem Archiv hinzufügen…
job-test = Archiv wird getestet
msg-dirs-first-on = Ordner zuerst
msg-dirs-first-off = Ordner zwischen den Dateien
msg-selected-first-on = markierte Dateien zuerst
msg-selected-first-off = markierte Dateien in der Reihenfolge

# The change-drive dialog (Alt+F1, Alt+F2): the type column, and its footer.
drive-fixed = Platte
drive-removable = Wechsel
drive-optical = Optisch
drive-network = Netzwerk
drive-memory = Speicher
drive-home = Persönlich
drive-connection = Verbindung
drive-objects = Objektspeicher
drive-netbox = NetBox: gespeicherte Sitzungen
drive-processes = Prozessliste
drive-temp = Temporäres Panel
temp-added = { $count } ins temporäre Panel gelegt
proc-none = die Prozessliste ist hier nicht lesbar
drive-programs = Installierte Programme
drive-services = Dienste
svc-none = dieser Rechner hat keine Dienstverwaltung, die wir fragen können
temp-not-a-file = die Zeilen hier sind keine Dateien: es gibt nichts zu löschen
svc-card = Dienst
svc-card-id = Name
svc-card-name = Angezeigt als
svc-card-state = Zustand
svc-card-description = Beschreibung
svc-card-pid = Prozess
svc-state-running = läuft
svc-state-stopped = gestoppt
svc-state-failed = fehlgeschlagen
svc-state-other = sonstiges
svc-start-automatic = automatisch
svc-start-manual = manuell
svc-start-disabled = deaktiviert
svc-start-unknown = —
svc-card-start = Starttyp
key-service-start-type = StrtTyp
svc-start-title = Wann { $name } startet
svc-start-hint = Enter: festlegen; nichts wird gestartet oder beendet · Esc
svc-start-set = { $name }: Starttyp ab jetzt { $start }
key-service-start = Start
key-service-restart = Neustart
key-service-stop = Stopp
svc-ask-stop = { $name } stoppen?
svc-ask-restart = { $name } neu starten?
btn-service-stop = Stoppen
btn-service-restart = Neu starten
svc-working = { $name }: frage das System…
svc-started = { $name } gestartet
svc-stopped = { $name } gestoppt
svc-restarted = { $name } neu gestartet
svc-needs-root = { $name }: dafür braucht es root — das Programm fragt nicht an deiner Stelle danach
svc-failed = { $name }: { $error }
drive-startup = Autostart
startup-none = beim Anmelden startet nichts, das dieses Programm sieht
startup-on = an
startup-off = aus
startup-card = Startet beim Anmelden
startup-card-name = Name
startup-card-state = Zustand
startup-card-command = Befehl
startup-card-source = Stammt aus
startup-card-file = Datei
startup-card-publisher = Herausgeber
startup-card-owner = Gehört
startup-card-machine = dem Rechner — Ändern kann Administrator- oder Root-Rechte brauchen
key-startup-toggle = An/Aus
startup-enabled = { $name } startet beim Anmelden
startup-disabled = { $name } startet nicht beim Anmelden
startup-removed = { $name } entfernt
startup-needs-root = { $name }: gehört dem Rechner — Ändern braucht Administrator- oder Root-Rechte, um die dieses Programm nicht bittet
startup-cannot = { $name }: das System kann das hier nicht
startup-failed = { $name }: { $error }
startup-ask-remove = { $name } aus dem Autostart entfernen?
startup-remove-note = Mit F8 ausschalten behält den Eintrag, um ihn später zurückzuholen; dies entfernt ihn.
startup-no-file = { $where } liegt in der Registry und hat keine Datei zum Bearbeiten
prog-none = hier sagt nichts, was installiert ist
prog-card = Installiertes Programm
prog-no-uninstall = nichts sagt, wie { $name } entfernt wird
prog-uninstall-ready = der Befehl, der { $name } entfernt, steht in der Befehlszeile, nicht ausgeführt
prog-card-name = Name
prog-card-version = Version
prog-card-publisher = Hersteller
prog-card-size = Belegt
prog-card-installed = Installiert
prog-card-location = Ordner
prog-card-uninstall = Entfernt mit
drive-sockets = Socket-Liste
sock-none = hier lauscht nichts, oder die Tabelle ist nicht lesbar
sock-no-process = niemand sagt, welcher Prozess diesen Socket hält
proc-card = Prozess
proc-gone = { $name } läuft nicht mehr
proc-card-name = Name
proc-card-pid = PID
proc-card-parent = Elternprozess
proc-card-user = Benutzer
proc-card-state = Zustand
proc-card-threads = Threads
proc-card-memory = Speicher
proc-card-mapped = Zugeordnet
proc-card-bits = Bit
proc-card-started = Gestartet
proc-card-exe = Programm
proc-card-cwd = Verzeichnis
proc-card-command = Befehlszeile
proc-card-group = Gruppe
proc-card-sid = SID
proc-card-priority = Priorität
proc-card-session = Sitzung
proc-card-uptime = Läuft seit
proc-card-cpu-user = Prozessorzeit, eigene
proc-card-cpu-kernel = Prozessorzeit, im Kernel
proc-card-handles = Offene Handles
proc-card-faults = Seitenfehler
proc-card-private = Privater Speicher
proc-card-swap = Ausgelagert
proc-card-io-read = Gelesen
proc-card-io-write = Geschrieben
proc-card-memory-peak = Arbeitssatz-Spitze
proc-card-private-resident = Arbeitssatz, privat
proc-card-swap-peak = Auslagerungsdatei-Spitze
proc-card-virtual = Virtueller Speicher
proc-card-virtual-peak = Virtueller Speicher, Spitze
proc-card-paged-pool = Ausgelagerter Pool
proc-card-nonpaged-pool = Nicht ausgelagerter Pool
proc-card-io-other = Andere E/A
proc-card-io-read-ops = Leseoperationen
proc-card-io-write-ops = Schreiboperationen
proc-card-io-other-ops = Andere Operationen
proc-kill-title = Prozess beenden
proc-kill-ask = { $name } [{ $pid }] beenden? Was nicht gespeichert ist, geht verloren.
proc-killing = Beende { $name }…
proc-killed = { $name } beendet
proc-kill-failed = { $name } lässt sich nicht beenden: { $why }
proc-card-env = Umgebung
proc-card-modules = Geladene Module
proc-card-version = Version
proc-card-description = Beschreibung
drives-hint = ↑↓ wählen · 0-9 Panels · Ctrl+1..9 Spalten · F9 alle · Ctrl+R neu lesen
drives-title = Laufwerkwahl: was gezeigt wird
drives-col-type = den Typ
drives-col-device = das Gerät
drives-col-label = die Bezeichnung
drives-col-fs = das Dateisystem
drives-col-size = die Größen
drives-col-removable = die Wechseldatenträger
drives-col-panels = die Panels, die keine Laufwerke sind
drives-col-optical = die optischen Laufwerke
drives-col-network = die Netzlaufwerke
drives-shown = { $what } wird gezeigt
drives-hidden = { $what } wird ausgeblendet
drives-reread = Laufwerke neu gelesen
bookmarks-hint = Eingabe gehe · Einfg merken · Entf entfernen · F4 benennen · Esc schließen

# The search dialog (F7), which asks the whole question in one place.
search-title = Suchen
search-for = Suchen nach
search-mode = Als
search-mode-text = Text
search-mode-hex = Hex
search-mode-regex = regulärer Ausdruck
search-case = Groß-/Kleinschreibung
search-words = Nur ganze Wörter
btn-find-next = Weitersuchen
btn-find-prev = Rückwärts suchen
help-chapter-about = Was das ist
help-chapter-panels = Die Panels
help-chapter-files = Dateien: kopieren, verschieben, suchen, Archive
help-chapter-viewer = Der Betrachter
help-chapter-editor = Der Editor, die Hex-Ansicht und der Assembler
help-chapter-network = Server
help-chapter-config = Konfiguration, Tasten und Farben
help-chapter-keys = Die Tasten, wie sie jetzt belegt sind
help-chapter-commands = Alle Befehle und ihre Tasten
help-chapter-options = Alle Einstellungen und ihre Werte
help-here-panels = Die Panels
help-here-viewer = Der Betrachter
help-here-editor = Der Editor
help-here-hex = Der Hex-Editor
help-here-dialog = Dieser Dialog
help-in-english = Dieses Kapitel ist noch nicht in Ihre Sprache übersetzt und folgt daher auf Englisch. Die Tasten und Einstellungen, die es nennt, sind in jeder Sprache dieselben.
help-here-topics = Mehr zu diesem Bildschirm — Eingabe zeigt diese Themen im Inhalt
help-about-byline = FinalCommander { $version } — von Matteo Baccan
key-ok = OK
key-cancel = Abbruch
key-dialog-move = Verschb
key-tree = Baum
key-config = Konfig
browse-local-only = eine Datei wird auf diesem Rechner ausgewählt; ein Pfad auf einem Server wird eingegeben, und Tab vervollständigt ihn
key-browse = Durchs
table-prompt-filter = Zeilen mit
table-sorted = nach { $column } sortiert
table-sorted-back = nach { $column } sortiert, umgekehrt
table-unsorted = wieder in der Reihenfolge der Datei
table-filtered = { $rows } Zeilen übrig
table-unfiltered = wieder alle Zeilen
table-marked-only = nur die markierten Zeilen: { $rows }
table-none-marked = keine Zeile ist markiert
table-cut-sorted = von den ersten { $rows } Zeilen, mehr wurde nicht gelesen
table-too-many = zu viele Datensätze, um sie hier zu sortieren oder zu filtern
table-copied =
    { $rows ->
        [one] eine Zeile in der Zwischenablage
       *[other] { $rows } Zeilen in der Zwischenablage
    }
table-headed = die erste Zeile ist die Überschrift
table-not-headed = die erste Zeile sind Daten: die Spalten heißen nach ihrer Nummer
table-named-fields = dieses Format benennt seine Felder selbst: es gibt keine Überschrift zu raten
table-sheet = Blatt { $at } von { $count }: { $name }
table-one-sheet = dies ist keine Arbeitsmappe mit mehr als einem Blatt

# Splitting and combining (SPEC 03 §9)
split-title = Datei teilen
split-target = Nach
split-size = Jedes Stück
split-size-hint = 1440K, 700M, 4G — das letzte Stück ist der Rest
split-count = Oder in
split-count-hint = Teile — eine Zahl hier geht vor der Größe
split-bad-count = { $count } ist keine Anzahl von Teilen: zwei oder mehr
split-local-file = Teilen und Zusammenfügen gehen mit einer Datei auf diesem Rechner
split-bad-size = „{ $size }“ ist keine Größe: schreiben Sie 700M oder 4G
combine-not-a-piece = Das ist kein Stück: die Stücke einer geteilten Datei enden auf .001, .002, … oder haben eine .crc
pieces-working = Teilen oder Zusammenfügen: { $done } von { $total }
pieces-cancelled = Angehalten, und das Geschriebene ist wieder entfernt
split-done = { $parts } Stücke geschrieben, daneben { $list }
combine-done-checked = { $name } aus { $parts } Stücken zusammengefügt, { $bytes }, passt zu seiner .crc
combine-done-unchecked = { $name } aus { $parts } Stücken zusammengefügt, { $bytes } — keine .crc zum Prüfen
pieces-failed = Nicht erledigt: { $error }

# The branch view (SPEC 02 §3d)
branch-reading = Alle Dateien unter { $path } werden gelesen…
branch-title = Zweig: { $path }
branch-done = { $count } Dateien aus allen Ordnern darunter · Strg+Alt+B geht zurück
branch-truncated = { $count } Dateien, und dort hat das Lesen aufgehört: der Zweig ist größer, als eine Liste sinnvoll sein kann
branch-not-here = Die Zweigansicht ist die eines Ordners, und dieses Feld ist eine Liste

## The release check (SPEC 11 §5).
menu-check-update = Nach Updates su&chen
opt-update-check = Einmal am Tag nach einer neuen Version suchen
btn-open-page = Seite öffnen
update-checking = Frage GitHub nach der neuesten Version…
update-title = Updates
update-available = FinalCommander { $version } ist erschienen (dies ist { $current }).
update-available-status = FinalCommander { $version } ist erschienen: Optionen → Nach Updates suchen
update-current = Dies ist die neueste Version, { $version }.
update-failed = Die neueste Version konnte nicht abgefragt werden: { $why }

## Duplicate files (SPEC 06 §13).
menu-dupes = Doppelte Dateien suchen
dupes-title = Doppelte Dateien
dupes-recursive = In Unterordnern suchen
dupes-min-size = Kleinste Datei
dupes-min-size-hint = Eine Größe wie in den Filtern: 1, 100K, 5M. Leere Dateien werden nie verglichen.
dupes-select = Alle Kopien außer der ältesten markieren
btn-search = Suchen
dupes-not-here = Die Suche nach Duplikaten beginnt in einem Ordner oder bei der Auswahl.
dupes-bad-size = Keine Größe: { $size }
dupes-looking = Suche doppelte Dateien…
dupes-progress = Duplikate: Durchgang { $pass } von 3, { $done }/{ $total }
dupes-none = Keine Duplikate unter { $count } Dateien.
dupes-panel = Duplikate: { $groups } Gruppen
dupes-done = { $groups } Gruppen von Duplikaten, { $size } in den Kopien.
dupes-truncated = Vorzeitig beendet: bisher { $groups } Gruppen, { $size } in den Kopien.

## SQLite queries (SPEC 04 §4b).
sql-empty = Eine Abfrage nach sql: schreiben, etwa sql: SELECT * FROM t
sql-no-database = sql: braucht eine SQLite-Datenbank: hineingehen oder den Cursor auf eine setzen.
sql-running = Abfrage läuft…
sql-failed = Die Abfrage ist fehlgeschlagen: { $why }

## Asking a language model (SPEC 06 §14).
ai-none = Kein KI-Dienst eingerichtet: einen [[ai]]-Block in fcmd.toml anlegen (name, url, model, api, token_env).
ai-title = Eine KI fragen
ai-no-thread = keine Antwort zum Fortsetzen: zuerst mit `ai:` fragen oder den Cursor im Antwortordner auf eine setzen
ai-nothing-to-explain = hier gibt es nichts zu erklären: eine Datei im Betrachter oder Editor öffnen, oder gleich nach einem gescheiterten Befehl fragen
ai-explain-question = Was ist das, aus { $name }? Kurz erklären.
ai-tokens = { $in } Tokens hinein, { $out } heraus
ai-none-panel = Noch kein KI-Dienst — F7 fügt einen hinzu
ai-service-removed = { $name } entfernt
ai-probing = Anmeldung bei { $name } auf { $host }…
ai-probe-ok = { $host } antwortete HTTP { $status } in { $ms } ms, { $models } Modelle — Frage eingeben und Enter drücken
ai-probe-no-model = (das Modell { $model } ist nicht dabei)
ai-row-context = Kontext
ai-row-conversation = Gespräch
ai-session-title = KI: { $name } · { $model } — { $files } Dateien im Kontext
ai-context-added = { $count ->
        [one] Eine Datei
       *[other] { $count } Dateien
    } im Kontext
ai-context-nothing = Nichts hinzuzufügen: nur Dateien auf dieser Platte kommen in den Kontext
ai-command-ready = der Befehl steht in der Zeile — vor Enter lesen
ai-commit-question = Schreibe eine Commit-Nachricht für die vorgemerkten Änderungen.
ai-staged-diff = der vorgemerkte Diff
ai-send-diff = Der vorgemerkte Diff geht an { $host }
ai-send-files = { $count } Dateien, { $size }, werden mit der Frage an { $host } gesendet.
ai-asking = Frage { $name }…
ai-busy = { $name } denkt nach… { $secs } s · Esc bricht ab
ai-conversation-new = Ein neues Gespräch: die nächste Frage beginnt es.
ai-live-empty = Eine Frage in die Befehlszeile schreiben: sie geht an { $name }, und das Gespräch erscheint hier.
ai-failed = Die KI hat nicht geantwortet: { $why }
ai-stopped = abgebrochen: die Frage an { $name } wurde verworfen, nichts wurde geschrieben
ai-context-title = Dateien im Kontext
ai-context-all = Alle
ai-context-dropped = { $count ->
        [one] eine Datei aus dem Kontext genommen
       *[other] { $count } Dateien aus dem Kontext genommen
    }
ai-context-hint = Enter oder Entf: aus dem Kontext nehmen — die Datei bleibt auf der Platte · F3: was gesendet wird · Esc
ai-threads-title = Gespräche
ai-threads-hint = Enter: dieses Gespräch fortsetzen · Esc
ai-thread-resumed = { $name } wird fortgesetzt
ai-next-estimate = nächste ≈ { $tokens }
ai-next-over = nächste ≈ { $tokens }, mehr als das Modell fasst
ai-send-estimate = Etwa { $tokens } Token insgesamt, mit dem bisherigen Gespräch.
ai-send-estimate-of = Etwa { $tokens } Token insgesamt, mit dem bisherigen Gespräch, von { $max }, die das Modell fasst.
ai-send-over = Etwa { $tokens } Token insgesamt: mehr als die { $max }, die das Modell fasst, der Anfang kann abgeschnitten werden. F8 nimmt eine Datei heraus.
ai-send-question = Die Frage geht an { $host }.
btn-send = Senden

## Git (SPEC 06 §15).
menu-git = Git
git-title = Git
git-status = Was geändert ist
git-log = Das Log
git-blame = Blame von { $name }
git-branches = Branches
git-local-only = git arbeitet mit einem Ordner auf dieser Platte.
git-running = Frage git…
git-failed = git: { $why }
git-clean = Nichts geändert.
git-status-title = Geändert: { $staged } bereitgestellt, { $unstaged } nicht
git-side-conflict = Konflikt
git-side-staged = vorgemerkt
git-side-changed = nicht vorgemerkt
git-side-untracked = unversioniert
git-kind-modified = geändert
git-kind-added = neu
git-kind-deleted = gelöscht
git-kind-renamed = umbenannt
git-kind-copied = kopiert
git-kind-type = Typ geändert
git-kind-conflict = zu lösen
git-as-tree = Änderungen als Baum zeigen
git-as-list = Änderungen als Liste zeigen
git-version-head = letzter Commit
git-version-index = vorgemerkt
git-version-disk = auf der Platte
git-discard-title = Änderungen verwerfen
git-discard-body = Die Änderungen { $count ->
        [one] einer Datei
       *[other] von { $count } Dateien
    } verwerfen?
git-discard-worktree = zurück auf den Index:
git-discard-both = zurück auf den letzten Commit:
git-discard-added = aus dem Index, bleibt auf der Platte:
git-discard-trash = in den Papierkorb:
git-discard-warning = Was auf den Index oder den letzten Commit zurückgeht, lässt sich nicht rückgängig machen.
git-hint = Enter: wählen · Esc: schließen

## The editor's character list and word completion.
charmap-title = Zeichen
charmap-hint = Tippen zum Eingrenzen (Zeichen oder Code, U+00E9) · Enter: einfügen · Esc: zurück
editor-no-completion = Kein anderes Wort der Datei beginnt so.

## A stored session's address, copied (NetBox's Generate URL).
net-url-copied = Kopiert: { $url }

## The system log (SPEC 06 §16).
menu-syslog = Systemprotokoll
syslog-reading = Lese das Systemprotokoll…

## Deleting lines by pattern (FAR #10).
editor-prompt-delete-matching = Zeilen entfernen, die passen (! davor: nur diese behalten)
editor-lines-deleted = Entfernte Zeilen: { $count }

## The copy dialog's size policy (FAR #493).
copy-conflict-size = überschreiben, wenn die Größe abweicht

# Copy dialog: what an error does (FAR's issue #597)
copy-on-error = Wenn eine nicht kopiert werden kann
copy-error-ask = Fragen
copy-error-skip = Überspringen und weiter
copy-error-stop = Kopieren anhalten

# Attributes dialog: the times copied from one file to another (FAR's issue #241)
attr-times-copied = Zeiten kopiert: Strg+Umschalt+V fügt sie im Dialog einer anderen Datei ein
attr-times-none = Noch nichts kopiert: zuerst Strg+Umschalt+C im Dialog einer Datei
attr-times-pasted = Zeiten eingefügt: OK setzt sie

# Editor: replacements kept by name and recent ones (FAR's issue #282)
replace-tpl-title = Ersetzungen
replace-tpl-hint = Enter führt aus · Einfg behält eine letzte unter einem Namen · Entf vergisst eine behaltene · Esc
replace-tpl-name = Diese Ersetzung behalten als
replace-tpl-kept = Behalten als {$name}
replace-tpl-empty = Noch keine Ersetzung: zuerst Strg+F7

# Panel settings: a view and a sort per folder (FAR's issue #389)
opt-remember-view = Jeder Ordner behält seine Ansicht und Sortierung

# Session editor: a cap on a copy's speed to or from the site
site-max-kbps = Geschwindigkeitsgrenze, KB/s (leer: keine)

# Session editor: IMAP, read only
site-protocol-imap = IMAP (Mail, nur lesen)
site-protocol-imaps = IMAPS (Mail über TLS, nur lesen)
site-protocol-link = Link (ein anderer FinalCommander, lokales Netz)
site-link-note = Link: Host ist die ID des anderen Rechners, Benutzer der geteilte Ordner (leer: der erste); mit „ask“ ist das Passwort seine PIN; in einem anderen Netz seine IP-Adresse als Host

# The AI services as a list, like the sessions
ai-services-title = KI-Dienste
ai-services-hint = Enter: der, den ai: fragt · Einfg neu · F4 ändern · Entf löschen · Esc
ai-service-title = KI-Dienst
ai-field-name = Name
ai-field-api = Protokoll
ai-field-url = Adresse
ai-field-model = Modell
ai-field-token-env = Schlüssel in Variable
ai-field-token-note = Leer: der Schlüssel wird einmal pro Sitzung erfragt und nie gespeichert.
ai-field-system = Was ihm zuerst gesagt wird
ai-service-incomplete = Ein Dienst braucht Name und Adresse
ai-service-default = ai: fragt jetzt {$name}
ai-key-prompt = Der Schlüssel für {$name} (bis zum Beenden behalten)
ai-api-openai = OpenAI und kompatible
ai-api-anthropic = Anthropic
ai-api-ollama = Ollama (auf diesem Rechner)
menu-ai = KI-Dienste

# The secrets file
vault-password = Das Passwort der Geheimnisdatei von fcmd
vault-new = Diesen Schlüssel in fcmds verschlüsselter Geheimnisdatei behalten: Passwort wählen (leer: nur diese Sitzung)
vault-refused = Die Geheimnisdatei ließ sich nicht öffnen: {$why}

# Externe Programme
drive-tools = Externe Programme
drive-ai = KI
drive-git = Git
tools-found = gefunden
tools-missing = nicht installiert
tools-summary = { $found } von { $total } externen Programmen gefunden; F3 sagt, wofür jedes dient, F4 installiert ein fehlendes
tools-card = Externes Programm
tools-card-program = Programm
tools-card-where = Ort
tools-card-version = Version
tools-card-for = Verwendet für
tools-card-install = Installieren
tools-card-why = Warum fcmd es aufruft, statt es selbst zu tun: F1, „Programs from elsewhere“.
tools-install-any = das Paket installieren, das { $name } enthält, und prüfen, dass es im PATH liegt
tools-already = { $name } ist schon da
tools-for-archives = Archive: { $what }
tools-for-decompile = Shift+F6 im Betrachter auf { $what }
tools-for-git = das Git-Panel (Ctrl+Alt+G) und der Zweig in der Eingabeaufforderung
tools-for-video = die Bilder eines Videos im Betrachter und in der Schnellansicht (F3, Strg+Q)
tools-for-sound = einen Ton im Betrachter abspielen (p)
tools-for-open = einen Link im Browser öffnen
tools-for-syslog = Befehle → Systemprotokoll
tools-for-services = das Dienste-Panel
tools-card-site = Website
tools-no-package = Kein Paketmanager dieses Rechners hat bekanntermaßen { $name }. Die Download-Seite öffnen?
tools-install-ask = { $name } installieren, indem in einem Terminal ausgeführt wird:
tools-install-how = Im Terminal kann sudo nach Ihrem Passwort fragen. Ctrl+Alt+E führt zu den Panels zurück, Ctrl+R in diesem Panel sucht erneut.
tools-install-else = Falls es scheitert: { $url }
tools-install-failed = fcmd: { $name } wurde nicht installiert. Herunterladen von { $url }
tools-installing = { $name } wird in einem Terminal installiert: Ctrl+Alt+E führt zu den Panels zurück, Ctrl+R dort sucht erneut
btn-install = Installieren

# Plugin-Konfiguration
plugins-config-title = Plugins
plugins-config-hint = Enter: ein- oder ausschalten · F3 was es ist und mitbringt · Esc
plugins-broken = nicht geladen — F3 sagt warum
plugins-cannot-toggle = ein Plugin, das nicht geladen wurde, lässt sich nicht einschalten: F3 sagt, was fehlt
plugins-on = { $id } ist an: seine Befehle sind jetzt in Ctrl+Shift+F11
plugins-on-restart = { $id } ist an: seine Befehle sind jetzt in Ctrl+Shift+F11, der Rest ab dem nächsten Start
plugins-off = { $id } ist aus: seine Befehle sind aus Ctrl+Shift+F11 verschwunden
plugins-off-restart = { $id } ist aus: seine Befehle sind aus Ctrl+Shift+F11 verschwunden, der Rest beim nächsten Start
plugins-state-on = an
plugins-state-off = aus
plugins-card-id = Id
plugins-card-name = Name
plugins-card-version = Version
plugins-card-author = Autor
plugins-card-about = Beschreibung
plugins-card-dir = Ordner
plugins-card-state = Zustand
plugins-card-brings = Bringt
plugins-card-commands = Befehle (Ctrl+Shift+F11):
plugins-card-notes = Beim Laden gemeldet:
plugins-none = keine Plugins gefunden · sie liegen in { $dir }, je ein Ordner mit plugin.toml

# The git panel
git-file-log = Das Log von { $name }
git-commit = Bereitgestelltes committen…
git-pull = Pull
git-push = Push
git-pushing = Push läuft…
git-pulling = Pull läuft…
git-commit-prompt = Die Commit-Nachricht
git-commit-empty = Ein Commit braucht eine Nachricht.
git-already-on = { $branch } ist der aktuelle Branch.
git-switch-ask = Zu { $branch } wechseln? Die Dateien, in denen sich die Branches unterscheiden, ändern sich auf der Platte.
git-done = git: { $said }
git-branches-title = Branches: { $count }
git-log-title = Log: { $count }
git-log-of-title = Log von { $of }: { $count }
git-browse = Einen Branch, ein Tag oder einen Commit durchsehen…
git-browse-prompt = Der Branch, das Tag oder der Commit zum Durchsehen
git-tree-place = { $repo }@{ $ref } [{ $commit }, nur lesen] { $path }
git-tree-opened = { $ref } ist Commit { $commit }: nur lesen, und es bleibt dieser Commit, auch wenn der Branch weiterwandert.
git-tree-read-only = Dies ist ein Commit, als Dateien gezeigt: Er lässt sich lesen und herauskopieren, nicht ändern.
git-no-git = git ist nicht installiert oder nicht im PATH.
git-no-repo = { $path } liegt in keinem Git-Repository.
git-no-ref = { $ref }: kein Branch, Tag oder Commit mit diesem Namen.
git-bad-ref = „{ $ref }“ ist kein Name, den ein Branch, ein Tag oder ein Commit haben kann.
btn-switch = Wechseln
key-git = Git
key-git-diff = Diff
key-git-stage = Stage
key-git-unstage = Unstage
key-git-discard = Verwerfen
key-git-commit = Commit
key-git-show = Zeigen
key-git-log = Log
key-git-changes = Änder.
key-git-pull = Pull
key-git-push = Push
key-git-branches = Zweige

undo-title = Rückgängig
btn-undo = Rückgängig
menu-undo = Letzten Vorgang rückgängig
menu-strip-meta = Bild-Metadaten entfernen…
undo-nothing = nichts rückgängig zu machen: kein Kopieren, Verschieben, Löschen in den Papierkorb oder neuer Ordner seit dem Start
undo-copy =
    { $count ->
        [one] Die kopierte Datei in den Papierkorb legen:
       *[other] Die { $count } kopierten Dateien in den Papierkorb legen:
    }
undo-move =
    { $count ->
        [one] Die Datei zurückverschieben:
       *[other] Die { $count } Dateien zurückverschieben:
    }
undo-trash =
    { $count ->
        [one] Die Datei aus dem Papierkorb zurückholen:
       *[other] Die { $count } Dateien aus dem Papierkorb zurückholen:
    }
undo-mkdir = Den neuen Ordner entfernen, wenn er noch leer ist:
strip-title = { $count ->
        [one] Metadaten eines Bildes
       *[other] Metadaten von { $count } Bildern
    }
strip-all = Alles — Text, EXIF, XMP, IPTC, Kommentare, C2PA
strip-ai = Nur was ein Bildmodell geschrieben hat — Prompt, Workflow, Einstellungen
strip-camera = Alles außer dem EXIF der Kamera und dem Copyright — kein GPS
strip-hint = Enter: entfernen; das Bild wird nicht neu kodiert, Strg+Alt+Z stellt es wieder her · Esc
strip-nothing = kein PNG, WebP oder JPEG auf diesem Datenträger ausgewählt oder unter dem Cursor
strip-done = { $count ->
        [one] ein Bild
       *[other] { $count } Bilder
    } ohne Metadaten ({ $blocks } Blöcke entfernt), { $clean } hatten keine · Strg+Alt+Z stellt sie wieder her
undo-restore = { $count ->
        [one] Das Bild mit seinen Metadaten zurückholen:
       *[other] Die { $count } Bilder mit ihren Metadaten zurückholen:
    }
undo-done =
    { $count ->
        [one] ein Name wieder an seinem Platz
       *[other] { $count } Namen wieder an ihrem Platz
    }
slow-drives = die Laufwerksliste brauchte { $secs } s
slow-drives-late = die Laufwerksliste wartete { $secs } s: { $drives } antworteten nicht rechtzeitig und stehen ohne Angaben da — ein Netzlaufwerk ohne Server?
slow-listing = { $what } zu lesen brauchte { $secs } s
# editor search and undo (0.41)
btn-find-all = Alle Treffer
btn-replace-all = Alle ersetzen
btn-replace-one = Nächsten ersetzen
editor-replace-title = Ersetzen
editor-replace-style = Schreibweise beibehalten (foo → bar, Foo → Bar, FOO → BAR)
editor-replace-groups = In einem regulären Ausdruck stehen $1 und { "${name}" } für das, was eine Gruppe gefunden hat, $$ für ein Dollarzeichen
editor-matches-title = Zeilen mit `{ $query }`: { $count }
editor-matches-hint = Tippen zum Eingrenzen · Enter: zur Zeile · Esc: zurück


# sorting and extended attributes (0.41)
opt-sort-case = Groß- und Kleinschreibung beim Sortieren
opt-sort-case-auto = wie dieses System
opt-sort-case-yes = unterscheiden
opt-sort-case-no = ein Alphabet
copy-keep-xattrs = Erweiterte Attribute behalten

# editor conversions, disk diff and guides (0.41)
editor-convert-title = Datei schreiben als
editor-convert-hint = Tippen zum Eingrenzen · Enter: umwandeln (F2 schreibt, Ctrl+Z nimmt es zurück) · Esc: zurück
editor-convert-eol = Zeilenende: { $eol }
editor-convert-bom-on = Byte Order Mark (BOM): wird geschrieben
editor-convert-bom-off = Byte Order Mark (BOM): wird nicht geschrieben
editor-convert-page = Codepage: { $page }
editor-converted-eol = { $name }: die Zeilen enden beim nächsten Speichern mit { $what }
editor-converted-bom-on = { $name }: das nächste Speichern schreibt ein Byte Order Mark
editor-converted-bom-off = { $name }: das nächste Speichern schreibt kein Byte Order Mark
editor-converted-page = { $name }: das nächste Speichern schreibt { $what }
editor-convert-same = Die Datei wird bereits so geschrieben
editor-convert-no-bom = { $page } hat kein Byte Order Mark: nur UTF-8 und UTF-16 haben eines
editor-convert-lossy = { $page } kann nicht jedes Zeichen von { $name } aufnehmen: nichts wurde geändert
editor-convert-reread = Datei in einer anderen Codepage neu lesen…
editor-reread-title = Datei neu lesen als
editor-reread-hint = Tippen zum Eingrenzen · Enter: Datei in dieser Codepage neu lesen · Esc: zurück
editor-reread-done = { $name }: neu gelesen als { $page }
editor-reread-modified = { $name } hat ungespeicherte Änderungen: speichern (F2) oder zurücknehmen (Ctrl+Z), bevor die Datei neu gelesen wird
btn-reload = Neu laden
btn-what-changed = Änderungen
editor-diff-buffer = im Editor
editor-diff-hint = Dieser Vergleich zeigt nur, was sich geändert hat — Esc führt zur Frage zurück


# job journal and saved syncs (0.41)
journal-left = Von der letzten Sitzung unfertig gelassene Kopien: { $count } · Alt+Shift+F6 listet sie auf
journal-title = Unfertige Jobs
journal-hint = Enter fortsetzen · Entf verwerfen · Esc zu
journal-none = Kein Job ist unfertig geblieben
journal-row = { $kind }: { $what } → { $target } · fertige Dateien: { $done }
journal-row-unreadable = nicht lesbar: { $file } ({ $error })
journal-unreadable = { $file }: kein Job-Journal, das diese Version lesen kann ({ $error }). Alt+Shift+F6 listet es auf, Entf entfernt es dort
journal-resumed = { $kind } wird fortgesetzt: { $done } Dateien waren schon fertig
journal-discarded = Der unfertige Job wurde verworfen, samt dem halb Geschriebenen
journal-cannot-resume = Dieses Journal ist nicht lesbar; Entf entfernt es
menu-jobs-left = Unfertige Jobs
sync-report = Bericht über den Lauf schreiben nach (eine Datei)
sync-name = Dieses Paar speichern als (ein Name)
sync-saved-button = Gespeicherte…
sync-saved-title = Gespeicherte Abgleiche
sync-saved-hint = Enter ausführen · F4 ändern · Entf vergessen · Esc zu
sync-saved-none = Noch kein Abgleich gespeichert: im Dialog einen Namen vergeben (Ctrl+Shift+Y)
sync-saved-removed = { $name } ist nicht mehr gespeichert
sync-report-local = Der Bericht muss eine Datei auf diesem Rechner sein
sync-report-written = Der Bericht des Abgleichs steht in { $path }
sync-report-not-written = Der Bericht konnte nicht nach { $path } geschrieben werden: { $error }
sync-report-title = Abgleichsbericht
sync-report-name = Name: { $name }
sync-report-left = Links: { $path }
sync-report-right = Rechts: { $path }
sync-report-to-right = Kopiert links → rechts: { $count }
sync-report-to-left = Kopiert rechts → links: { $count }
sync-report-cut-right = Rechts entfernt: { $count }
sync-report-cut-left = Links entfernt: { $count }
sync-report-skipped = Trotz Unterschied belassen: { $count }
sync-report-failed = Fehlgeschlagen: { $count }
sync-report-stopped = Unterwegs gestoppt, diese sind also vielleicht erledigt, vielleicht nicht: { $count }
sync-report-not-done = Nicht ausgeführt, weil ein früherer Schritt fehlschlug oder gestoppt wurde: { $count }
menu-sync-saved = Gespeicherte Abgleiche

# hex editor search
hex-replace-title = Ersetzen
hex-replace-with = Ersetzen durch
btn-replace = Ersetzen
hex-replace-ask = { $was } bei { $at } durch { $with } ersetzen?
hex-replace-length = der Ersatz ist { $with } Bytes lang und der Treffer { $was }: das würde alles dahinter verschieben — zuerst mit Einfg in den Einfügemodus wechseln

# pixels and video (0.41)
opt-viewer-pixels = Bilder
opt-viewer-pixels-auto = echte Pixel, wo das Terminal sie zeichnet
opt-viewer-pixels-kitty = kitty-Grafikprotokoll
opt-viewer-pixels-iterm = iTerm2-Inline-Bilder
opt-viewer-pixels-sixel = Sixel
opt-viewer-pixels-off = immer Halbblöcke
video-needs-program = dies ist ein Video ({ $what }): seine Bilder zeichnet `{ $program }`, das auf diesem Rechner fehlt — Shift+F11 liest den Container weiterhin
video-no-frame = kein Bild aus diesem Video: { $why }
video-playing = Wiedergabe mit { $fps } Bildern pro Sekunde, ohne Ton — Leertaste hält an
video-paused = angehalten bei { $at } — Leertaste spielt weiter, Bild↑ und Bild↓ springen um ein Zehntel
video-ended = das Video ist zu Ende — Leertaste spielt es erneut
sound-playing = wird mit `{ $player }` abgespielt — p pausiert, Shift+P stoppt
sound-paused = pausiert bei { $at } — p spielt weiter
sound-stopped = die Wiedergabe wurde gestoppt
sound-ended = die Wiedergabe ist zu Ende — p spielt erneut
sound-needs-program = Töne werden mit `ffplay` (Teil von ffmpeg) oder `mpv` abgespielt, und keines davon ist auf diesem Rechner installiert — Alt+F1, Externe Programme, zeigt, wie man sie installiert
sound-not-sound = diese Datei ist kein Ton, den ein Player abspielen kann
sound-not-local = nur eine Datei auf diesem Datenträger kann abgespielt werden: zuerst hierher kopieren
sound-failed = der Ton konnte nicht abgespielt werden: { $why }
sound-player-failed = `{ $player }` konnte diese Datei nicht abspielen


# finding things
menu-saved-searches = Gespeicherte Suchen
drive-searches = Gespeicherte Suchen
find-keys = F2 speichert diese Suche unter einem Namen · F9 die gespeicherten
find-save-name = Diese Suche speichern als
find-saved = Suche als { $name } gespeichert
find-saved-none = noch keine Suche gespeichert: F2 im Suchdialog speichert eine
find-saved-title = Gespeicherte Suchen — Enter öffnet, F4 bearbeitet, Entf vergisst
find-saved-running = suche nach { $name }…
find-saved-gone = Suche { $name } vergessen
find-loaded = Suche { $name } geladen
find-fuzzy = Ungefährer Name: die Buchstaben oben, in dieser Reihenfolge, bester Treffer zuerst
find-meta = Metadaten (artist=bowie; camera=)
find-index = Den Index des Systems fragen statt zu durchsuchen (neue Dateien können fehlen)
tools-for-index = der Index, den Alt+F7 statt einer Durchsuchung fragen kann
menu-frecent = Häufige Ordner
frecent-none = noch kein Ordner besucht
frecent-gone = { $path } aus den häufigen Ordnern genommen
frecent-hint = Buchstaben des Pfads tippen · Enter hin · Entf vergessen · Esc schließen

# ai third round
ai-redact-off = Die Schwärzung ist aus: alles geht, wie es ist
ai-redact-none = Kein Geheimnis zum Schwärzen gefunden
ai-redact-count = Vor dem Senden geschwärzte Geheimnisse: { $count } ({ $kinds })
ai-redacted = geschwärzte Geheimnisse: { $count }
ai-preview-title = Was an { $name } geht ({ $host })
ai-preview-instruction = Anweisung
ai-preview-earlier = Das Gespräch bisher
ai-preview-question = Die Frage und ihre Dateien
ai-preview-key = F3 zeigt, was gesendet wird
ai-preview-reading = Lese, was gesendet würde…
key-ai-redact = Schwärz
ai-redact-now-on = Schwärzung an: Schlüssel, Tokens, private Schlüssel und Passwörter werden vor dem Senden geschwärzt
ai-redact-now-off = Schwärzung aus: was gesendet wird, geht, wie es ist
ai-panel-redact-on = Geheimnisse geschwärzt
ai-panel-redact-off = Geheimnisse nicht geschwärzt
key-ai-local = Lokal
ai-row-refused = nicht dieser Rechner: abgelehnt
ai-panel-local-only = nur lokal
ai-local-now-on = Nur lokal ist an: ein Dienst, der nicht auf diesem Rechner läuft, wird abgelehnt, und nichts wird gesendet
ai-local-now-off = Nur lokal ist aus: jeder Dienst der Liste darf gefragt werden
ai-local-refused = Nur lokal ist an: { $name } antwortet auf { $host }, das ist nicht dieser Rechner — nichts wurde gesendet (F6 im AI-Panel schaltet es aus)
ai-rename-prompt = Was soll aus den { $count } Namen werden? (in Worten)
ai-send-names = Die Anweisung und { $count } der { $total } Namen — nur Namen, nichts aus den Dateien — gehen an { $host }.
ai-rename-ready = das Muster des Modells steht im Dialog: Vorschau lesen, Falsches ändern, erst OK benennt um
ai-rename-waiting = das Umbenennungsmuster des Modells ist fertig: Ctrl+Shift+F6 öffnet den Dialog damit
ai-rename-unreadable = das Modell hat nicht mit einem Umbenennungsmuster geantwortet: die Antwort liegt im Antwortordner (ai:), nichts wurde umbenannt
ai-rewrite-prompt = Was soll aus dem markierten Block werden? (in Worten)
ai-rewrite-no-block = zuerst einen Block markieren (Shift+Pfeile): ersetzt wird genau das Markierte, und ein Spaltenblock hat keine Form, in die es zurückpasst
ai-rewrite-read-only = diese Datei ist hier schreibgeschützt: eine Umschreibung könnte nirgends hin
ai-rewrite-before = der Block
ai-rewrite-after = wie das Modell ihn umschrieb
ai-rewrite-hint = Die Umschreibung des Modells gegen den Block — Enter setzt sie an die Stelle des Blocks, Esc lässt den Block, wie er ist
diff-hint-rewrite = Enter Block ersetzen · Esc lassen
ai-rewrite-applied = der Block wurde durch die Umschreibung des Modells ersetzt — ein Ctrl+Z stellt ihn wieder her
ai-rewrite-left = der Block blieb, wie er ist
ai-rewrite-stale = der Block ist nicht mehr, was er bei der Anfrage war: nichts wurde ersetzt — die Fassung des Modells liegt im Antwortordner (ai:)
ai-rewrite-same = das Modell gab den Block unverändert zurück: nichts zu ersetzen
ai-answer-kept = die Antwort ist { $name } im Antwortordner (ai:) — der Editor blieb vorn
ai-failure-question = Dieser Befehl endete mit Exit-Code { $code }: `{ $command }` — warum ist er gescheitert, und was würde ihn beheben? Kurz.
ai-send-failure = Der gescheiterte Befehl und die letzten { $lines } Zeilen seiner Ausgabe gehen an { $host }.

# archives and jobs
arc-test-whole = { $name }: { $files } Einträge geprüft, { $bytes } — alle unversehrt
arc-test-bad-title = { $name }: { $bad } von { $files } Einträgen sind beschädigt

# extending it
plugin-column-failed = { $column }: { $error } — die Spalte bleibt leer für die Dateien, zu denen keine Antwort kam
plugins-card-columns = Spalten (wie ein [[column_set]] sie nennt):
usermenu-far-row = Was anders als in FarMenu.ini gelesen wurde ({ $count })
usermenu-far-notes = das Menü stammt aus FARs FarMenu.ini: { $count } Dinge wurden anders gelesen — die letzte Zeile nennt sie
usermenu-far-not-run = Es wurde nichts ausgeführt.
find-age = Geändert, vor Tagen (7, >=30, 7-30)
find-bad-age = `{ $text }` ist kein Alter in Tagen — { $error }
find-label-age = { $days } T
find-keys-ai = Ctrl+Alt+Q sagt die Suche in Worten: ein Sprachmodell füllt diese Zeilen
ai-find-prompt = Was suchst du? (in Worten)
ai-send-words = Diese Worte — und nichts aus den Fenstern: kein Name, kein Pfad, keine Datei — gehen an { $host }.
ai-find-ready = die Suche des Modells steht im Dialog: Zeilen lesen, Falsches ändern, und erst OK sucht
ai-find-waiting = die Suche des Modells ist bereit: Alt+F7 öffnet den Dialog damit
ai-find-unreadable = das Modell hat nicht mit einer Suche geantwortet: die Antwort liegt im Antwortordner (ai:), und es wurde nichts gesucht
ai-find-left-out = { $said } — NICHT in den Zeilen, weil sie es nicht ausdrücken können: { $what }
# treemap and compare
usage-map-title = Speicherbelegung, der ganze Baum: { $path }
usage-map-walking = Messe… Dateien: { $files }, bisher { $size }
usage-map-where = { $path } · { $size } · Dateien: { $files }
usage-map-unreadable = nicht gelesene Ordner: { $count }
usage-map-rest = kleinere Dateien: { $count }
usage-map-others = weitere: { $count }
usage-map-empty = Nichts in diesem Ordner belegt Platz
usage-map-chosen = { $name } · { $size } · { $share }%
usage-map-hint = ←↑↓→ · Enter hinein · BkSp hinauf · Tab Liste · G Panel dorthin · Esc
usage-map-hint-list = ↑↓ · Enter hinein · BkSp hinauf · Tab Karte · G Panel dorthin · Esc
usage-map-hint-walking = Esc bricht ab
usage-map-top = Das ist der gemessene Ordner: darüber gibt es hier nichts
usage-map-no-file = Diese Zeile steht für viele kleine Dateien, nicht für eine, zu der das Panel gehen kann
bin-comparing = Vergleiche die beiden Dateien Byte für Byte… Esc bricht ab
bin-bytes = { $count } Bytes
bin-same = Die beiden Dateien sind Byte für Byte gleich: je { $bytes } Bytes
bin-where = Unterschied { $at } von { $count } · der erste bei Offset { $offset } · abweichende Bytes: { $differing }
bin-hint = Alt+↑↓ Unterschiede · ↑↓ PgUp PgDn Home End Zeilen · Esc schließen
diff-unified-on = Eine Spalte: was ging, dann was kam
diff-unified-off = Zwei Spalten, nebeneinander
diff-patch-title = Unterschiede als Patch speichern (.diff)
diff-patch-saved = { $name } geschrieben: ein Unified-Diff mit { $lines } Zeilen
diff-patch-nothing = Die beiden Dateien sind gleich: es gibt keinen Patch zu speichern
# wastebasket and external editor
drive-trash = Papierkorb
drive-trash-closed = Papierkorb (dieses System lässt ihn kein Programm auflisten)
menu-trash = Papierkorb
menu-trash-empty = Papierkorb leeren
key-trash-restore = Zurück
key-trash-empty = Leeren
btn-empty = Leeren
btn-rename = Umbenennen
trash-closed = der Papierkorb dieses Systems lässt sich nur aus dessen eigenem Dateimanager öffnen
trash-empty = der Papierkorb ist leer
trash-failed = der Papierkorb: { $why }
trash-restored =
    { $count ->
        [one] ein Element wieder an seinem Platz
       *[other] { $count } Elemente wieder an ihrem Platz
    }
trash-purged =
    { $count ->
        [one] ein Element endgültig gelöscht
       *[other] { $count } Elemente endgültig gelöscht
    }
trash-card-name = Name
trash-card-from = War in
trash-card-deleted = Gelöscht
trash-card-size = Größe
trash-clash-title = Wiederherstellen
trash-clash-body = { $path } existiert bereits.
trash-clash-note = Überschreiben schickt das Vorhandene in den Papierkorb; Umbenennen legt dieses daneben.
trash-clash-more =
    { $count ->
        [one] Ein weiteres Element ist in derselben Lage.
       *[other] { $count } weitere Elemente sind in derselben Lage.
    }
trash-purge-title = Endgültig löschen
trash-purge-body =
    { $count ->
        [one] { $name } aus dem Papierkorb löschen?
       *[other] { $count } Elemente aus dem Papierkorb löschen?
    }
trash-purge-note = Das löscht endgültig: nichts kann sie zurückholen.
trash-empty-title = Papierkorb leeren
trash-empty-body = Alles im Papierkorb löschen?
opt-editor-external = Externer Editor
opt-editor-use-external = Den externen Editor für F4 verwenden (Alt+F4 ist dann dieser)
opt-viewer-external = Externer Betrachter
opt-viewer-use-external = Den externen Betrachter für F3 verwenden (Alt+F3 ist dann dieser)


# editor features
opt-editor-line-numbers = Zeilen nummerieren
editor-line-numbers-on = Zeilennummern ein
editor-line-numbers-off = Zeilennummern aus
editor-prompt-pipe-block = Block durch diesen Befehl schicken:
editor-prompt-pipe-file = Die ganze Datei durch diesen Befehl schicken:
editor-prompt-insert-output = Ausgabe dieses Befehls einfügen:
editor-prompt-insert-file = Datei einfügen:
editor-prompt-write-block = Block in die Datei schreiben:
editor-pipe-running = { $command } läuft …
editor-pipe-done = { $command }: durch die Ausgabe ersetzt, Zeilen: { $lines } (Ctrl+Z nimmt es zurück)
editor-pipe-inserted = { $command }: eingefügte Zeilen: { $lines }
editor-pipe-empty = { $command } hat nichts ausgegeben: nichts wurde eingefügt
editor-pipe-failed = { $command }: { $error } — nichts wurde geändert
editor-pipe-changed = { $command }: der Text hat sich geändert, während der Befehl lief — nichts wurde ersetzt
editor-pipe-gone = { $command }: die Datei, für die er lief, ist nicht mehr offen — nichts wurde geändert
editor-pipe-column = Ein Spaltenblock kann nicht durch einen Befehl geschickt werden: ganze Zeilen markieren, oder nichts für die ganze Datei
editor-file-inserted = { $name } eingefügt, Zeilen: { $lines }
editor-insert-not-local = Aus dem Editor lässt sich nur eine Datei auf diesem Rechner lesen oder schreiben
editor-insert-too-big = zu groß, um in den Editor gelesen zu werden
editor-block-written = Block nach { $name } geschrieben: { $size }
editor-block-write-self = { $name } ist die Datei, die gerade bearbeitet wird: der Block wurde nicht darüber geschrieben
editor-choice-hint = Tippen zum Eingrenzen · Enter: wählen · Esc: zurück
editor-syntax-title = Datei einfärben als
editor-syntax-auto = Was der Name sagt: { $language }
editor-syntax-auto-none = Was der Name sagt: nichts Bekanntes
editor-syntax-none = Reiner Text, ohne Farben
editor-syntax-set = { $name } wird jetzt als { $language } gelesen
editor-syntax-off = { $name } wird jetzt als reiner Text gelesen
editor-case-heading = Groß- und Kleinschreibung ändern
editor-case-upper = GROSSBUCHSTABEN
editor-case-lower = kleinbuchstaben
editor-case-title = Wortanfänge Groß: jedes Wort beginnt mit einem Großbuchstaben
editor-case-toggle = uMKEHREN: groß wird klein und klein wird groß
editor-no-word = Nichts ist markiert, und der Cursor steht auf keinem Wort
editor-prompt-isearch = Suchen beim Tippen (↓ ↑ nächster und voriger, Esc geht zurück)
editor-word-only = Das Wort unter dem Cursor steht nirgends sonst
editor-not-on-word = Der Cursor steht auf keinem Wort
editor-prompt-reflow = Absatz auf wie viele Spalten umbrechen? (nur Enter: { $width })
editor-reflowed = Absatz auf { $width } Spalten umbrochen (Ctrl+Z nimmt es zurück)
editor-reflow-bad-width = { $width } ist keine Breite: eine Spaltenzahl von 8 bis 1000
editor-no-paragraph = Der Cursor steht auf einer leeren Zeile: hier ist kein Absatz
editor-no-name-yet = Diese Datei hat noch keinen Namen: erst speichern
editor-tools-title = Editor-Befehle
editor-tool-isearch = Suchen beim Tippen
editor-tool-word-next = Nächste Stelle des Wortes unter dem Cursor
editor-tool-word-prev = Vorige Stelle des Wortes unter dem Cursor
editor-tool-pipe = Block oder ganze Datei durch einen Befehl schicken
editor-tool-write-block = Block in eine Datei schreiben
editor-tool-case = Groß- und Kleinschreibung des Blocks ändern
editor-tool-reflow = Absatz auf eine Breite umbrechen
editor-tool-qr = QR-Code des Blocks oder des Textes
editor-tool-insert-file = Datei am Cursor einfügen
editor-tool-insert-output = Ausgabe eines Befehls einfügen
editor-tool-insert-date = Datum und Uhrzeit einfügen
editor-tool-insert-name = Namen dieser Datei einfügen
editor-tool-insert-path = Ganzen Pfad dieser Datei einfügen
editor-tool-line-numbers = Zeilennummern ein oder aus
editor-tool-syntax = Sprache wählen, als die die Datei eingefärbt wird

# Writing a dBase table from table mode (SPEC 05 §1.11)
dbf-title = dBase-Tabelle
dbf-backup-body = { $name } wird gleich verändert. Vorher gehört eine Sicherung gemacht: Die Tabelle und ihre Memodatei werden daneben als { $backup } kopiert, dann wird geändert.
btn-dbf-backup = Sichern und bearbeiten
dbf-backed-up = Sicherung angelegt: { $name }
dbf-backup-failed = die Sicherung ist nicht gelungen, also wurde nichts geändert: { $error }
dbf-indexes = Neben { $name } liegen Indexdateien: { $files }. Dieses Programm aktualisiert sie nicht: Nach der Änderung sind sie veraltet und müssen von dem Programm, dem sie gehören, neu aufgebaut (reindiziert) werden. Die Sicherung enthält eine Kopie von ihnen, wie sie waren.
dbf-only = nur eine dBase-Tabelle auf einem lokalen Laufwerk lässt sich ändern
dbf-no-record = unter dem Cursor ist kein Datensatz
dbf-prompt-cell = { $field } ({ $type }), Datensatz { $record }
dbf-read-only-type = ein Feld vom Typ { $type } wird angezeigt, aber nicht geschrieben
dbf-too-long = { $bytes } Bytes passen nicht in ein Feld von { $room }
dbf-no-byte = die Codepage der Tabelle hat kein „{ $char }“: nicht geschrieben
dbf-no-code-page = die Tabelle sagt nicht, in welcher Codepage sie ist, also wird nur ASCII geschrieben: „{ $char }“ nicht
dbf-not-number = keine Zahl: Ziffern, ein Minuszeichen und ein Dezimalpunkt
dbf-number-fit = die Zahl passt nicht in { $width } Zeichen mit { $decimals } Dezimalstellen
dbf-not-date = kein Datum: als JJJJ-MM-TT schreiben
dbf-not-logical = weder wahr noch falsch: true, false, T, F, Y oder N schreiben
dbf-cannot-open = { $name } lässt sich nicht zum Schreiben öffnen — vielleicht benutzt sie ein anderes Programm: { $error }
dbf-changed = die Tabelle auf der Platte ist nicht mehr die auf dem Bildschirm: nichts geschrieben, bitte neu öffnen
dbf-numbered = diese Tabelle nummeriert ein Feld selbst: hier kann kein Datensatz angehängt werden
dbf-leftover = { $name } ist im Weg: ein nicht beendetes Pack hat es hinterlassen
dbf-written = Datensatz { $record }: { $field } geschrieben
dbf-appended = Datensatz { $record } angehängt
dbf-deleted = Datensatz { $record } gelöscht
dbf-recalled = Datensatz { $record } zurückgeholt
dbf-pack-body = Pack entfernt die gelöschten Datensätze endgültig aus { $name }: { $count }. Die Tabelle wird daneben neu geschrieben und an ihren Platz gesetzt, wenn sie vollständig ist.
btn-dbf-pack = Pack
dbf-pack-nothing = kein Datensatz ist gelöscht: nichts zu packen
dbf-packed = gepackt: { $removed } entfernt, { $left } geblieben
btn-dbf-go-on = Fortfahren
btn-dbf-recall = Zurückholen
dbf-not-dbase = das ist keine dBase-Tabelle
dbf-not-memo = die Zelle unter dem Cursor ist kein Memofeld
dbf-memo-none = hier gibt es keinen Memotext: Das Memo ist leer, oder seine Datei liegt nicht neben der Tabelle
dbf-sums-title = Summen über { $rows } Zeilen
dbf-sums-none = diese Tabelle hat keine numerischen Felder zum Summieren
dbf-codepage = die Tabelle wird als { $page } gelesen und so geschrieben
dbf-codepage-header = wieder wie der Header sagt, also nichts: Es wird nur ASCII geschrieben
dbf-codepage-named = der Header nennt die Codepage der Tabelle selbst: { $page }
dbf-marked-delete-body = Die markierten Datensätze von { $name } löschen: { $count }. Sie bleiben als gelöscht markiert in der Tabelle, bis sie gepackt wird.
dbf-marked-recall-body = Die markierten Datensätze von { $name } zurückholen: { $count }. Die gelöschten sind es dann nicht mehr.
dbf-marked-deleted = Datensätze gelöscht: { $count }
dbf-marked-recalled = Datensätze zurückgeholt: { $count }
dbf-prompt-export = { $rows } Zeilen exportieren nach (.csv, oder .dbf für eine Tabelle)
dbf-exported = { $rows } Zeilen nach { $name } geschrieben
dbf-exported-memo = { $rows } Zeilen nach { $name } geschrieben, und die Memodatei ganz nach { $memo }
dbf-export-exists = { $name } ist schon da: Es wird nichts überschrieben
drive-registry = Registrierung
key-reg-export = Export
key-reg-new-key = NeuSch
reg-not-here = Auf diesem System gibt es keine Registrierung
reg-default = (Standard)
reg-denied = Zugriff verweigert: { $key } — dieser Benutzer darf ihn nicht lesen oder ändern; HKEY_LOCAL_MACHINE verlangt meist erhöhte Rechte
reg-missing = Kein solcher Schlüssel oder Wert: { $key }
reg-failed = Registrierung: { $key }: { $error }
reg-root = Unter den Stammschlüsseln lässt sich nichts anlegen, umbenennen oder löschen
reg-card-keys = Schlüssel
reg-card-values = Werte
reg-edit-title = Wert bearbeiten
reg-new-value-title = Neuer Wert
reg-new-key-title = Neuer Schlüssel
reg-rename-title = Umbenennen
reg-export-title = In eine .reg-Datei exportieren
reg-field-data = Daten
reg-field-name = Name
reg-field-type = Typ
reg-field-file = Datei
reg-bad-number = Keine Zahl: dezimal oder hexadezimal nach 0x
reg-too-large = Die Zahl passt nicht in einen { $type }
reg-bad-hex = Keine Bytes: Paare von Hexziffern, etwa 01 0a ff
reg-exists = { $name } ist schon vorhanden
reg-ask-delete-value = Den Wert { $name } von { $key } löschen?
reg-ask-delete-key = Den Schlüssel { $key } mit allem darin löschen?
reg-holds = Schlüssel darunter: { $count }
reg-backup-note = Zuerst wird eine Sicherung nach { $dir } geschrieben
reg-done = { $what }: erledigt — Sicherung in { $backup }
reg-exported = { $file } geschrieben, Schlüssel: { $count }
reg-ask-import = { $file } in die Registrierung schreiben?
reg-import-what = Schlüssel: { $keys } · geschriebene Werte: { $values } · gelöschte Schlüssel und Werte: { $deletes }
reg-imported = { $file } in die Registrierung geschrieben — Sicherung in { $backup }
reg-backup-failed = Nach { $dir } ließ sich keine Sicherung schreiben ({ $error }): nichts wurde geändert
reg-file-failed = { $file }: { $error }
reg-not-a-reg-file = { $file } ist keine lesbare .reg-Datei ({ $error })

sites-import-where = Cursor auf einen .reg-Export oder eine WinSCP.ini in einem lokalen Feld setzen
sites-import-failed = { $file } kann nicht importiert werden: { $why }
sites-imported = { $from }: { $added } hinzugefügt, { $already } schon vorhanden, { $skipped } ausgelassen; { $kept } Passwörter gespeichert, { $lost } nicht (die Geheimnisdatei ist nicht offen)

btn-import = Importieren
history-import-title = FARs Befehlsverlauf importieren?
history-import-body = { $count } Befehlszeilen aus FAR, davon { $new } noch nicht in diesem Verlauf. Sie kommen vor die vorhandenen, mit FARs Datum.
history-import-warning = Eine an der Eingabeaufforderung getippte Zeile kann ein Passwort enthalten: prüfen Sie die Datei vorher, falls das sein kann.
history-imported = { $count } Zeilen aus FARs Befehlsverlauf importiert
sites-import-registry = die Registrierung
key-video = Video
opt-editor-remember = Dateiposition speichern

# The search reached the end of the text
btn-continue = Fortsetzen
search-wrap-end = Ende des Dokuments erreicht
search-wrap-start = Anfang des Dokuments erreicht
search-wrap-from-start = Vom Anfang des Dokuments fortsetzen?
search-wrap-from-end = Vom Ende des Dokuments fortsetzen?

# The Windows event log in a panel.
drive-events = Ereignisprotokoll
ev-other-logs = Weitere Protokolle
ev-not-here = Auf diesem System gibt es kein Ereignisprotokoll
ev-denied = Zugriff verweigert: { $log } — dieser Benutzer darf es nicht lesen; das Protokoll Security verlangt erhöhte Rechte
ev-missing = Kein solches Protokoll: { $log }
ev-failed = Ereignisprotokoll: { $log }: { $error }
ev-reading = Die Liste der Protokolle wird gelesen…
ev-reading-log = { $log }: die neuesten Ereignisse werden gelesen…
ev-empty = { $log }: keine Ereignisse
ev-saved = Als Text geschriebene Ereignisse: { $count }
ev-save-failed = Das Ereignis wurde nicht geschrieben: { $error }
ev-save-nowhere = Das andere Fenster ist kein Ordner auf diesem Rechner: das Ereignis kann nirgends geschrieben werden
ev-not-an-event = Diese Zeile ist ein Protokoll, kein Ereignis: Enter öffnet es
ev-no-message = (das System hat keinen Text für dieses Ereignis)
ev-card = Ereignis
ev-card-log = Protokoll
ev-card-source = Quelle
ev-card-id = Ereignis-ID
ev-card-level = Ebene
ev-card-time = Zeit
ev-card-record = Datensatz
ev-card-task = Aufgabe
ev-card-opcode = Opcode
ev-card-keywords = Schlüsselwörter
ev-card-user = Benutzer
ev-card-computer = Computer
ev-card-process = Prozess
ev-card-thread = Thread
ev-card-message = Meldung
ev-card-data = Daten
ev-level-critical = Kritisch
ev-level-error = Fehler
ev-level-warning = Warnung
ev-level-information = Information
ev-level-verbose = Ausführlich
key-ev-save = Sichern
