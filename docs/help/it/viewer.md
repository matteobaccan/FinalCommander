# Il visualizzatore (F3)

Il visualizzatore non carica mai un file. Legge la finestra che sta mostrando, così un log da
quaranta gigabyte si apre subito e `End` è un solo posizionamento invece di un conteggio di
righe.

`F2` cambia l'andata a capo, `F4` gira la ruota dei modi di leggere il file — testo, dump dei
byte, esadecimale, documento impaginato, tabella — fermandosi solo su quelli che per questo
file hanno senso, con la barra dei tasti che dice dove cade il giro successivo; `Shift+F4` è
l'esadecimale e subito indietro.

`Maiusc+F8` è l'elenco di tutte le code page che il programma offre, un elenco in cui si
scrive: `Invio` legge il file con quella, `Ins` segna una pagina come una di quelle che usi —
prende un `*` e sale in cima — e `F4` le dà un nome tuo. `F8` poi percorre le pagine che hai
segnato, e le cinque che il programma gestisce da sé fin quando non ne segni nessuna.

L'elenco finisce con tre pagine **EBCDIC**, per un file arrivato da un mainframe IBM o da un
AS/400: CP037 (Stati Uniti e Canada), CP500 (internazionale) e CP1047 (Latin-1 per i sistemi
aperti, quella di z/OS UNIX). Differiscono in pochi segni — le parentesi quadre, `^`, `¬`,
`|` e `!` — quindi se le quadre di un listato escono come `Ý` e `¨`, prova la successiva. La
ricerca cerca i byte della pagina stessa, con o senza distinzione fra maiuscole e minuscole.
Un file così di rado contiene il byte a cui il visualizzatore va a capo: `F2` lo manda a capo.

`F7` apre il dialogo di ricerca:
cosa cercare, se è testo semplice, una sequenza di byte esadecimali o un'espressione regolare,
se contano le maiuscole, se contano solo le parole intere — e poi *Trova successivo* o *Trova
precedente*, perché sono la stessa domanda fatta due volte. `Shift+F7` e `Alt+F7` la ripetono
avanti e indietro senza richiedere niente. Alla fine del file (all'inizio, andando indietro) la
ricerca chiede, come FAR, se continuare dall'inizio; `Esc` resta dove si è. La finestra si apre sull'ultima ricerca fatta, ovunque
sia stata fatta — nel visualizzatore, nell'editor o in una sessione precedente — e `Ctrl+Giù`
sulla prima riga elenca le ricerche fatte prima, dalla più recente, per sceglierne una di nuovo. La corrispondenza appena trovata ha un colore suo
(nero su giallo), le altre sullo schermo quello solito, così si vede che la ricerca si è
spostata — in ogni modalità, compresi il dump e i byte esadecimali (chiavi del tema
`viewer.found.fg` e `viewer.found.bg`). `F6` passa il file all'editor nello stesso punto. `Alt+F5` lo stampa (vedi *Stampare* nel capitolo sui file).

`Shift+F` segue il file mentre cresce, come `tail -f`: una volta al secondo il visualizzatore
guarda, e quando è stato scritto qualcosa mostra la nuova fine. Se torni indietro a leggere ti
lascia lì finché non arriva altro; `Shift+F` di nuovo lo ferma.

Nel dump esadecimale le frecce decidono quanti byte tiene una riga, perché di lato in un dump
non significa nient'altro: `→` la allarga e `←` la restringe, **otto byte per volta** — 8, 16,
24, 32 e così via fino a 64 — perché otto è il gruppo fra cui il dump disegna già uno spazio,
quindi ogni pressione aggiunge un gruppo intero e le colonne restano dove l'occhio se le
aspetta. Una pressione che richiederebbe una finestra più larga di quella che hai lascia la
larghezza com'è. `Ctrl+→` e `Ctrl+←` sono un'altra cosa: spostano tutto il dump di un solo
byte, così una struttura che non comincia su un multiplo della larghezza di riga si legge in
riga invece che in diagonale.

`Grigio +` e `Grigio -` passano al file successivo e precedente del pannello senza uscire dal
visualizzatore, e `Ctrl+F10` torna ai pannelli col cursore sul file che stai leggendo — nella
cartella che il pannello mostra se il file è lì, altrimenti nella cartella del file, che è dove
porta un file aperto da una ricerca o da `fcmd --view`.

Tre tasti danno la finestra al file. `Ctrl+B` toglie la barra dei tasti, `Ctrl+Shift+B` la riga
in alto con il nome e la posizione, e `Ctrl+S` mette una barra di scorrimento sul bordo destro
— ogni riga che togli è una riga di testo che guadagni, che è quello che serve a una riga lunga
o a un dump esadecimale largo. Valgono per il file che stai leggendo e niente viene scritto:
`F9 → Opzioni → Impostazioni del visualizzatore` è dove dici con cosa deve aprirsi ogni file,
insieme all'andata a capo e all'ampiezza della tabulazione.

# Markdown

Un file `.md` si apre impaginato invece che come sorgente: i segni vengono via e lo spazio che
occupavano viene usato. Un titolo è in grassetto con una riga sotto, una lista ha i punti e
l'indentazione sospesa e una lista di cose da fare ha le caselle, una citazione ha una barra
lungo il fianco sinistro, un collegamento mostra il testo e l'indirizzo, un blocco recintato è
indentato e — dove il recinto nominava un linguaggio — colorato come quel linguaggio, e una
tabella è disegnata con le colonne allineate come ha chiesto la sua riga di separazione.

`Shift+F2` passa fra il documento impaginato e il suo sorgente, e `Shift+F4` lo tiene nel giro
insieme al testo, al dump e all'esadecimale. Cercare in un documento impaginato cerca quello
che è sullo schermo, non i segni che ci stanno dietro, quindi cercare una parola in una tabella
la trova nella cella.

Questo è l'unico posto in cui il visualizzatore legge più di quello che mostra: le colonne di
una tabella non si possono ricavare dal pezzo che capita di avere sullo schermo, quindi il
documento viene impaginato tutto. Oltre i quattro megabyte resta il sorgente, e lo dice.
*Interfaccia → Markdown impaginato per essere letto* riporta la prima schermata al sorgente per
sempre.

# Playlist

`F3` su una playlist — `.m3u`, `.m3u8` o `.pls` — la mostra come elenco invece che come il
testo che è: ogni voce ha il suo numero, il titolo e la durata (`3:07`, `1:02:05`) dove la
playlist li dà (`#EXTINF` in un M3U, `TitleN` e `LengthN` in un PLS), e sotto il percorso o
l'indirizzo esattamente com'è scritto.

```
1. First Band - Opening (3:07)
   music/opening.mp3
2. Second Band - Lost
   ✗ music/lost.mp3
3. Radio One
   http://radio.example/stream
```

Una **`✗`** davanti a un percorso dice che quel file non c'è. I percorsi relativi si cercano
a partire dalla cartella in cui sta la playlist, e all'apertura la riga di stato dice quante
voci ci sono e quante mancano. Gli indirizzi non vengono mai provati, e una playlist letta da
un archivio o da un server non ha nulla di segnato: non c'è una cartella in cui guardare.

I tasti sono quelli di un documento d'ufficio: `F2` e `Shift+F2` tornano al testo, `Shift+F4`
all'esadecimale, `F4` ha l'elenco nel suo giro e `F7` vi cerca com'è sullo schermo. L'elenco
si legge soltanto: da lì non si riproduce nulla e non si scrive nulla. Una playlist oltre un
megabyte, o senza nemmeno una voce, resta testo.

# Collegamenti di Windows

`F3` su un collegamento — un `.lnk` — mostra quello che dice invece dei suoi byte: dove porta e
se è un file o una cartella, gli argomenti, la cartella in cui parte, il commento, l'icona, se
si apre ingrandito o ridotto a icona, il tasto di scelta rapida, il volume e la condivisione su
cui era la destinazione, e la dimensione e la data della destinazione com'erano quando il
collegamento è stato creato. Una destinazione scritta con `%variabili%` è mostrata anche così.
`F2` e `Shift+F2` tornano ai byte, come per una playlist.

`Invio` su un collegamento a una cartella che c'è entra nella cartella, come in Total
Commander; su un collegamento a qualcos'altro lo apre come prima, che su Windows vuol dire
eseguirlo. La build compatta per le macchine piccole lascia fuori i collegamenti.

# Documenti d'ufficio

`F3` su un documento di un programma di scrittura ne mostra il testo, impaginato allo stesso
modo: `.docx` e `.odt` (e i `.docm`, `.dotx`, `.dotm` di Word, gli `.ott` di OpenDocument). I
titoli sono titoli, secondo lo stile che il documento ha dato loro; i paragrafi vanno a capo
sulla finestra; le liste puntate e numerate sono liste; una tabella è disegnata con le
colonne allineate e la prima riga come intestazione; grassetto, corsivo e barrato restano
tali; un'interruzione di riga e una tabulazione restano dov'erano; un'immagine è
`[image: nome]`; una nota a piè di pagina è `[1]` nel testo e `[1]` con le sue parole in
fondo. Una presentazione — `.pptx`, `.ppsx`, `.odp` — mostra il testo di ogni diapositiva
sotto `Slide 1`, `Slide 2`…, nell'ordine in cui vengono proiettate: il titolo, i punti come
elenco, le tabelle.

È il testo e non la pagina: niente caratteri, dimensioni, colori, colonne o interruzioni di
pagina, niente intestazioni e piè di pagina, niente commenti, e niente di ciò che è stato
cancellato con le revisioni attive.

Un e-book si apre allo stesso modo. Un `.epub` mostra titolo e autori, poi *Contents* — l'indice
del libro stesso, profondo quanto lo è — e poi i capitoli nell'ordine di lettura, con titoli,
liste, tabelle e immagini nominate. Un FictionBook (`.fb2`, e `.fb2.zip` o `.fbz` per uno chiuso
in uno zip) mostra titolo, autori e presentazione, poi parti e capitoli come titoli annidati
quanto lo sono, versi, epigrafi e, sotto una riga in fondo, le note. Un FictionBook scritto in
una vecchia code page (di solito `windows-1251`) viene letto in quella. La build compatta per
le macchine piccole lascia fuori gli e-book.

I tasti sono quelli del Markdown. `Shift+F2` passa fra il testo e il sorgente — che per un
documento è il file stesso, uno zip, mostrato come byte — anche `F2` porta al sorgente, e
`F4` ha il testo nel suo giro dopo l'esadecimale. `F7` cerca nel testo com'è sullo schermo.
`Shift+F11` continua a mostrare quello che il documento dice di sé: titolo, autore, date,
pagine. *Interfaccia → Markdown impaginato per essere letto* vale anche per questi: spento,
un documento si apre come byte e `Shift+F2` lo impagina.

Un documento dentro un archivio o su un server viene impaginato come ogni altro. Uno il cui
testo supera i quattro megabyte, o il cui XML ne supera sedici, non viene impaginato e la
riga di stato lo dice — le dimensioni che un file dichiara non vengono credute, quindi un
documento costruito per gonfiarsi all'apertura viene rifiutato invece che letto. I fogli di
calcolo (`.xlsx`, `.ods`) si aprono come tabelle (vedi *Tabelle*); i vecchi `.doc` non vengono
impaginati, e le loro proprietà sono in `Shift+F11`.

# Le immagini

Un `.png`, un `.jpg`, un `.gif` o un `.bmp` si apre come immagine. Da lì `F4` prosegue verso il
dump e l'esadecimale per le volte in cui sei venuto per i byte — il file resta un file.

È disegnata a **pixel veri** dove il terminale ha un modo di riceverli, e a **mezzi blocchi**
dappertutto altrove.

I pixel veri arrivano con uno di tre protocolli: quello di **kitty** (kitty, Ghostty), le
**immagini in linea di iTerm2** (iTerm2, WezTerm) e **sixel** (foot, mlterm, contour). fcmd
riconosce quei terminali da quello che esportano nell'ambiente e non chiede mai a un terminale
che cosa sa fare: una domanda a cui il terminale non risponde lascia il programma ad aspettare,
e una a cui risponde tardi finisce battuta dentro quello che stai facendo in quel momento. Un
terminale di cui non può garantire riceve i mezzi blocchi, e puoi dire tu diversamente —
*Opzioni → Impostazioni del visualizzatore → Immagini*, oppure `viewer.pixels` in `fcmd.toml`:
`sixel` per Windows Terminal dalla 1.22 e per `xterm -ti 340`, `iterm` per il terminale di VS
Code con la sua impostazione delle immagini accesa, `kitty` per Konsole, `off` per i mezzi
blocchi sempre. Dentro
tmux, screen o zellij `auto` vuol dire mezzi blocchi. *Dove sta ogni cosa → Immagini a pixel
veri* dice tutto.

I mezzi blocchi sono quello che resta quando un modo così non c'è: una cella è alta circa il
doppio di quanto è larga, quindi una cella con dentro `▀`, la metà di sopra di un colore e
quella di sotto di un altro, sono due pixel quasi quadrati, e la finestra è una tela alta in
pixel il doppio delle righe. È grossolana, e funziona in *qualunque* terminale. Un'immagine
viene disegnata così per prima cosa, per l'attimo che serve a preparare i suoi pixel, e di
nuovo ogni volta che un dialogo o un menu le passa sopra: un'immagine sta sopra il testo, e li
coprirebbe.

Decide quello che il file *è*, non come si chiama: un `.txt` che in realtà è un PNG si apre
come immagine. Una fotografia viene rimpicciolita mantenendo la forma, e un'icona piccola resta
della sua dimensione invece di essere gonfiata in quadratoni. Quello che è trasparente lascia
vedere lo sfondo del visualizzatore.

Non si scorre — l'immagine è già grande quanto la finestra — e un file rovinato, troppo grande
o che non è un'immagine lo dice, invece di lasciarti davanti a uno schermo vuoto.

# I video

`F3` su un video — MP4, MOV, MKV, WebM, AVI — ne mostra un fotogramma, disegnato come
un'immagine: pixel veri dove il terminale li ha, mezzi blocchi altrove. Si apre a un decimo
della durata, oltre il fotogramma nero con cui comincia quasi ogni film, e la riga in alto dice
dov'è il fotogramma, quanto dura il film e che cos'è: `00:12 / 02:00  H.264/AVC 1920×1080`.

| Tasto | Cosa fa |
| --- | --- |
| `PgDn`, `→` | un decimo del film in avanti |
| `PgUp`, `←` | un decimo indietro |
| `Home`, `End` | il primo fotogramma, l'ultimo |
| `Spazio` | riproduce da questo fotogramma, e mette in pausa |
| `F4` | prosegue verso il dump e l'esadecimale, dove i tasti tornano a girare pagina |
| `Shift+F11` | il contenitore: tracce, codec, tag |

La vista rapida (`Ctrl+Q`) mostra lo stesso fotogramma, a un decimo della durata, mentre il
cursore passa.

La riproduzione è un'anteprima e non un lettore: otto fotogrammi al secondo e niente audio,
perché ogni fotogramma è un'immagine intera spedita al terminale. Si ferma alla fine, quando
salti, e quando esci. Su una connessione lenta i mezzi blocchi tengono il passo dove i pixel
non ce la fanno (`viewer.pixels = "off"`).

fcmd non decodifica nessun video. I fotogrammi vengono da **`ffmpeg`**, eseguito come
programma quando è nel `PATH` e mai parte di fcmd. Senza, il visualizzatore dice che manca e
che cos'è il file, apre il file come i suoi byte come ha sempre fatto, e `Shift+F11` legge comunque
il contenitore; `Alt+F1` → *Programmi esterni* elenca `ffmpeg`, e lì `F4` lo installa. Un file
che contiene solo suono — un `.m4a`, un `.mka` — non è un film e non gli viene passato.

# Il suono

`p` su un file audio — MP3, FLAC, Ogg, WAVE, AIFF, `.m4a` — lo fa ascoltare, `p` di nuovo lo
mette in pausa e poi riprende da lì, e `Shift+P` lo ferma. La riga di stato comincia con
`▶ tempo / durata` (`⏸` in pausa); la durata è quella che `Shift+F11` legge dal file. Uscire
dal visualizzatore, o passare a un altro file, lo ferma.

Il suono viene da un lettore sulla macchina, eseguito come programma senza finestra:
**`ffplay`**, che arriva con `ffmpeg`, oppure **`mpv`**. Se non c'è nessuno dei due la riga di
stato lo dice, e `Alt+F1` → *Programmi esterni* li elenca entrambi. Un file su un server si
ascolta dalla copia che `F3` ha scaricato.

# Decodifica

`Alt+B` decodifica un file che è byte di qualcuno scritti come testo — base64, base32, UUencode,
XXencode, yEnc, quoted-printable, esadecimale, percent-encoding, capito dal file — e mostra
quello che ne esce, tenendo nel titolo il nome del file. Un file che ne contiene più d'uno
mostra il primo e dice quanti sono. `Shift+F2` salva quello che è uscito, con il nome che il
file porta, chiedendolo prima; un file che c'è già non viene sovrascritto.

Per il base64: Un certificato, una chiave, un allegato tirato fuori da una mail, un `data:` URI
incollato in un file: sono tutti byte scritti con sessantaquattro caratteri stampabili, e sono
tutti illeggibili finché qualcosa non lo disfa.

Quello che ne esce decide come viene disegnato: testo quando è testo, il pannello esadecimale
quando non lo è, che è il caso normale. La riga di stato dice quanti byte sono usciti, ed è da
lì che si capisce se la decodifica era quella giusta.

Si leggono tre forme: il contenuto nudo, a capo o no, con o senza riempimento; l'**armatura
PEM**, dove le righe `-----BEGIN …-----` vengono saltate e si decodifica quello che sta in
mezzo; e un **`data:` URI**, dove tutto fino a `;base64,` è un'etichetta. Vanno bene entrambi
gli alfabeti — quello standard e quello per URL che usano i token.

Un file che è solo *quasi* base64 viene rifiutato, e il messaggio dice quale byte l'ha fermato
e dove: decodificare fino al primo carattere sbagliato restituirebbe byte che non ha scritto
nessuno. Il tasto non torna indietro, perché questa è l'unica vista che *sostituisce* il file
invece di disegnarlo in un altro modo — `Esc` e riaprirlo sono la strada per tornare.

# Un codice QR del testo

`Ctrl+Alt+Q` disegna sopra il file un suo codice QR, da leggere con un telefono dallo
schermo: un indirizzo, una chiave, un comando — tutto ciò che è più facile inquadrare che
riscrivere. In una tabella con righe marcate il codice è di quelle righe, come le copierebbe
`Ctrl+C`. Un tasto qualsiasi lo chiude e il visualizzatore è dov'era.

Il codice è nero su bianco qualunque sia il tema, con il bordo chiaro che serve a chi lo
legge, in mezzo allo schermo; una riga di testo sono due righe dei suoi quadretti. Un codice
QR contiene al massimo 2 953 byte, e uno lungo è grande — cento byte vogliono già 45 colonne
per 23 righe — quindi un testo troppo lungo, o un codice che non sta nella finestra, non
viene disegnato: la riga di stato dice quanti byte sono, o di quante celle ha bisogno il
codice. L'a capo in fondo al file non viene incluso. L'editor ha lo stesso tasto, per un
blocco marcato.

# Le tabelle

Un `.csv`, un `.tsv`, un `.jsonl` o un `.dbf` si apre come tabella invece che come le virgole,
le graffe o l'esadecimale: una testata che resta dov'è mentre le righe le scorrono sotto,
colonne allineate, un record per riga. `Shift+F3` passa fra la tabella e il sorgente — il
sorgente a volte è proprio la cosa che si era venuti a guardare — e `Shift+F4` tiene la tabella
nel giro insieme al testo, al dump e all'esadecimale. `F7` cerca quello che è sullo schermo,
quindi cercare un valore lo trova nella sua cella.

Un **foglio di calcolo** — `.xlsx` (e `.xlsm`, `.xltx`) o `.ods` — si apre allo stesso modo, un
foglio alla volta: `Ctrl+PgGiù` va al foglio dopo e `Ctrl+PgSu` a quello prima, girando agli
estremi, e la riga di stato dice il nome del foglio e quanti sono. Una cella mostra quello che
mostrava il programma: il testo, una data come `2026-12-15` (con l'ora quando il formato ce
l'ha), una percentuale col suo segno, ogni altro numero come lo scrive *Generale*, e per una
formula il valore salvato con essa — qui non si calcola niente. Se la prima riga sia
l'intestazione si indovina come per un `.csv`, e `Ctrl+H` rovescia l'ipotesi; una colonna
senza intestazione si chiama con la sua lettera. Un foglio lungo si mostra 100 000 righe
alla volta: andando oltre l'ultima riga si leggono le 100 000 successive, `End` porta
all'ultima pagina e `Home` alla prima, e la riga di stato dice quali righe sono e su
quante. Si leggono fino a 1 024 colonne. Una cartella di lavoro che non si riesce a leggere
lo dice sulla riga di stato. La build compatta lascia fuori i fogli di calcolo.

`Shift+F3` non è legato a quei nomi: fa una tabella di **qualunque** file che si legga come
tale, quindi un `.txt` di colonne separate da tabulazione o un log incolonnato si aprono come
tabella. Rifiuta solo un file che non ha nessuna tabella dentro — uno che non è testo, o uno
che non si divide in due colonne o più — e poiché lo stesso tasto torna indietro, un
tentativo sbagliato costa una pressione. Quello che si apre *da sé* è l'elenco più corto,
perché come si apre un file deve essere prevedibile.

`←` e `→` spostano la finestra di lato su una tabella più larga dello schermo, e si fermano
dove finisce l'ultima colonna invece di continuare nel vuoto. `Ctrl+←` e `Ctrl+→` saltano una
colonna intera per volta — una tabella ha un'unità per andare di lato che un muro di testo non
ha. `↑` e `↓` spostano un cursore da una riga all'altra, e le righe scorrono sotto di lui
quando arriva al bordo della finestra; `Home` e `End` vanno alla prima e all'ultima riga.

Le righe si marcano come i file in un pannello: `Ins` o `Shift+↓` marca la riga sotto il
cursore e scende, `Shift+↑` sale, e lo stesso tasto su una riga marcata toglie il segno.
`Ctrl+C` (o `Ctrl+Ins`) mette negli appunti le righe marcate — quella sotto il cursore quando
non ce n'è nessuna — con l'intestazione in testa e le celle separate da tabulazioni, che è quello
che un foglio di calcolo incolla nelle sue celle; una cella che contiene una tabulazione, un a
capo o una virgoletta viene messa tra virgolette, così l'incolla si divide negli stessi punti.
Le righe tengono il segno attraverso un ordinamento o un filtro, e si copiano nell'ordine in cui
le vedi.

`Ctrl+F3` ordina le righe per la colonna dove ti trovi: una volta in salita, un'altra in
discesa, la terza torna all'ordine che hanno nel file. `Ctrl+F7` chiede che cosa deve contenere
una riga e tiene solo quelle; una risposta vuota le ridà tutte. Una colonna di numeri si ordina
come numeri, quindi 1000 viene dopo 9 e non prima, e la riga di stato dice che cosa sta facendo
la vista — `↑name`, `/tor` — così lo vedi sempre. Nessuno dei due scrive niente: cambia
l'ordine in cui le righe si leggono, il file resta com'è, e una ricerca o un segnalibro
continuano a voler dire il record. Una tabella di più di duecentomila record li rifiuta
entrambi e lo dice, perché leggere un milione di record per un tasto non è a cosa serve questa
modalità. Una tabella di testo da qui non si scrive mai: un visualizzatore che scrive è un
editor, e quello sta in `F4`. L'unica tabella che si scrive è una tabella dBase, un record alla
volta — vedi *Modificare una tabella dBase* più sotto.

La riga di stato dice come è stato letto il file, quale separatore è stato *indovinato* — una
virgola, un punto e virgola, una tabulazione, una barra o un accento circonflesso (`^`), quello
che ha dato una tabella — e quante righe e colonne ci sono: è così che capisci a prima vista che
l'ipotesi era giusta. Un `.tsv` non viene indovinato.

Anche se la prima riga è un'**intestazione** viene indovinato, da quello che c'è sotto: una
parola sopra una colonna di numeri, o sopra una colonna di codici tutti della stessa lunghezza, è
un'intestazione; un numero sopra numeri, o un valore che ricompare più in basso, è un dato. Un
file senza intestazione mostra le colonne come `#1`, `#2`… e la riga di stato dice `no heading`.
Quando l'ipotesi è sbagliata `Ctrl+H` la rovescia — l'intestazione diventa la prima riga, o la
prima riga l'intestazione. JSON Lines e dBase danno un nome ai loro campi, quindi lì non c'è
niente da rovesciare. Per JSON Lines le colonne sono le chiavi dei primi duecento
record, nell'ordine in cui stanno nel file; un record con una chiave comparsa più tardi la
mostra in un'ultima colonna chiamata `…` invece di perderla, e una riga che non è un oggetto
viene contata in fondo alla riga di stato invece di essere mostrata come una riga di cose senza
senso.

Un `.dbf` è diverso e migliore: una tabella dBase dice nella propria testata quanti record ha,
quanto è lungo uno e come si chiamano le colonne, quindi non si legge niente a parte la
finestra che stai guardando — una tabella da due gigabyte si apre veloce come un log, e il
limite di dimensione qui sotto non la riguarda. Le date vengono fuori come `AAAA-MM-GG`, il
vero e il falso come parole, un campo memo come quello che tiene il `.dbt` o il `.fpt` accanto
alla tabella, su una riga, e i campi numerici stanno a destra della loro colonna, perché una
colonna di numeri si legge sull'ultima cifra. Un record **cancellato** viene mostrato invece di
essere lasciato fuori — una tabella le cui righe cancellate svaniscono è una tabella il cui
conto non torna — e l'asterisco che lo dice ha una colonna stretta tutta sua davanti ai campi,
dove non si può confondere con parte di un numero.

Il testo viene fuori nella code page che la testata nomina, comprese quelle DOS: una tabella
scritta sotto DOS in Germania è in code page 437, e `temporäre` si legge `temporäre` e non
`tempor„re`. Le code page 437, 850, 852, 865 e 866 e quelle di Windows sono lette esattamente.

Una **tabella che non nomina la sua code page** — una tabella Clipper non lo fa — viene letta
come Windows-1252 finché non dici tu qual è: `Ctrl+T`, oppure `F8` o `Shift+F8`, che in una
tabella dBase riguardano la pagina della tabella, passa alla successiva fra CP437, CP850,
CP852, CP865, CP866, CP1250, CP1251 e CP1252, e dopo l'ultima torna a non dire niente.
Fermati su quella in cui i nomi accentati si leggono giusti. La riga di stato la mostra, la
scelta vale per quella tabella finché il programma resta aperto, e da lì in poi quello che
scrivi nella tabella viene scritto in quella pagina.

Si leggono anche le cose proprie di Visual FoxPro: un campo senza valore mostra `NULL`, un
campo di lunghezza variabile (`V`, `Q`) mostra quanto contiene, e i file in cui Visual FoxPro
tiene database, form, report, classi, menu, progetti ed etichette — `.dbc`, `.scx`, `.frx`,
`.vcx`, `.mnx`, `.pjx`, `.lbx` — si aprono come le tabelle che sono, con i loro file memo.

Di una tabella dBase si può vedere più di una riga di celle:

| Tasto | Che cosa fa |
| --- | --- |
| `Invio` su una cella memo, oppure `m` | il testo intero del memo, al posto della tabella; `Esc` o `Backspace` riporta alla tabella |
| `Shift+F11` | la struttura: ogni campo con tipo, larghezza, decimali, posizione e flag |
| `Ctrl+F5` | mostra solo le righe marcate, e di nuovo tutte (qualsiasi tabella, non solo dBase) |
| `Ctrl+F6` | la somma di ogni colonna numerica, sulle righe marcate o su tutte quelle mostrate, con il numero di righe che avevano un valore |
| `Ctrl+F9` | esporta le righe marcate, o tutte quelle mostrate, in un file nuovo |
| `Ctrl+T`, `F8`, `Shift+F8` | la code page di una tabella che non la nomina |

`Ctrl+F9` chiede un nome e scrive le righe nell'ordine in cui le vedi, accanto alla tabella se
il nome non dice dove. Un nome che finisce in `.dbf` produce una tabella con la stessa
struttura, i record esattamente come sono, e il file memo copiato per intero accanto con il
nuovo nome, così ogni memo si ritrova; qualsiasi altro nome produce un file CSV in UTF-8 con
i nomi dei campi sulla prima riga. Un file che esiste già non viene mai sovrascritto: scegli
un altro nome.

I tasti sono quelli del plugin LookDBF di FAR dove qui erano liberi; i suoi `F5`, `F6` e `F9`
prendono `Ctrl`, perché il visualizzatore usa già quei tre.

## Modificare una tabella dBase

Un `.dbf` su un disco locale si può modificare lì dove lo si legge, un record alla volta. I
tasti sono quelli dei pannelli con `Ctrl` premuto, come per l'ordinamento:

| Tasto | Che cosa fa |
| --- | --- |
| `Ctrl+F4` | scrive un nuovo valore sulla cella: il record del cursore, la colonna su cui è la vista (`Ctrl+←`/`Ctrl+→` la scelgono) |
| `Ctrl+N` | aggiunge un record vuoto e ci porta il cursore, per riempirlo |
| `Ctrl+F8` | cancella il record sotto il cursore, o lo richiama: l'asterisco nella prima colonna |
| `Ctrl+D` | cancella tutti i record marcati, dopo una sola domanda che dice quanti sono |
| `Ctrl+R` | richiama tutti i record marcati, allo stesso modo |
| `Shift+Canc` | `Pack`: toglie per sempre i record cancellati |

**Prima della prima modifica** a una tabella in una sessione, un dialogo dice che la tabella
sta per essere modificata e che prima serve una copia di sicurezza, e la fa: una copia della
tabella, del suo file memo e dei suoi file indice accanto a loro, con la data e l'ora nel nome — `CLIENTI.DBF`
diventa `CLIENTI.20261125-083015.DBF`, `CLIENTI.DBT` diventa `CLIENTI.20261125-083015.DBT` —
anno, mese, giorno, poi ore, minuti e secondi, così le copie in ordine di nome sono in ordine
di tempo, e l'estensione per ultima, così una copia si apre ancora come tabella. I pulsanti
sono *Copia e modifica* e *Annulla*, e prima della risposta non viene scritto niente. Dopo, le
altre modifiche di quella sessione a quella tabella passano senza domande.

**Una tabella con dei file indice viene scritta solo dopo che ne sei stato avvisato.** Un
indice è della tabella quando il suo nome comincia con il nome della tabella e finisce in
`.ntx`, `.cdx`, `.mdx`, `.nsx` o `.idx`: per `pippo.dbf` sono `PIPPO.CDX`, `pippo1.ntx`,
`pippo_nome.ntx`; ogni altro indice nella cartella è di un'altra tabella e non c'entra.
Subito dopo la copia di sicurezza un secondo dialogo nomina quei file e dice che cosa ne
consegue: FinalCommander non aggiorna gli indici, quindi dopo la modifica gli indici non
corrispondono più alla tabella e **vanno ricostruiti (reindicizzati) dal programma a cui
appartengono** — il programma Clipper, Harbour o FoxPro che usa la tabella. *Prosegui*
scrive; *Annulla* non scrive niente. La domanda viene fatta una volta per tabella in una
sessione, e di nuovo se compare un indice nuovo. La copia di sicurezza contiene gli indici
com'erano.

Quello che si scrive viene controllato con il campo, e scritto esattamente o per niente:

- un campo **carattere** prende quello che sta nella sua larghezza, nella code page della
  tabella. Una lettera per cui quella pagina non ha un byte viene rifiutata e nominata, mai
  sostituita con un `?`. Una tabella la cui testata non nomina una code page — una tabella
  Clipper non lo fa — prende solo ASCII finché non ne hai scelto la pagina con `Ctrl+T` (vedi
  sopra), e così una in una pagina DOS che questo programma legge solo per approssimazione
  (860, 861, 863), per lo stesso motivo: una `è` tirata a indovinare finirebbe sul byte
  sbagliato;
- un **numero** (`N`, `F`) è fatto di cifre, un segno meno e un punto decimale, e viene
  disposto secondo larghezza e decimali del campo. `12.5` entra in due decimali come `12.50`;
  `12.505` non entra, perché andrebbe arrotondato;
- una **data** si scrive come la si vede, `1975-03-12` (vanno bene anche le otto cifre da
  sole), e deve essere un giorno del calendario;
- un **logico** è `true` o `false` (vanno bene anche `T`, `F`, `Y`, `N`);
- una risposta vuota svuota il campo;
- un campo **memo**, e i tipi binari (intero, valuta, doppia precisione, data e ora), vengono
  mostrati e non scritti: il tasto lo dice.

`Pack` prima conta i record cancellati e chiede, dicendo quanti se ne andranno. Non riscrive la
tabella lì dov'è: i record che restano vengono scritti in un file nuovo accanto, e quando quel
file è intero viene rinominato al suo posto — su disco non c'è mai mezza tabella compattata.

Ogni modifica lascia la testata a posto — il numero dei record, la data dell'ultimo
aggiornamento, il byte di fine file dopo l'ultimo record. La tabella viene aperta in scrittura
solo per l'istante di ogni modifica, così un programma che la tiene aperta non resta ad
aspettare; quando non si riesce ad aprirla in scrittura — sola lettura, o tenuta da un altro
programma — la riga di stato lo dice e non cambia niente. Nemmeno una tabella che un altro
programma ha ristrutturato mentre era a video viene scritta: va riaperta. Una tabella dentro
un archivio o su un server è una copia, e non viene modificata. Una tabella Visual FoxPro con
un campo che numera da sola qui non prende record nuovi.

Come un documento Markdown impaginato, una tabella di testo viene letta tutta — la larghezza di
una colonna non si può sapere dal pezzo di file che è sullo schermo — quindi oltre i sedici
megabyte il file si apre come testo e lo dice. *Interfaccia → Apri un .csv o un .jsonl come
tabella* riporta la prima schermata al sorgente per sempre. Una cella più lunga di quaranta
colonne viene tagliata con un `…`; lo scorrimento orizzontale è il modo di leggere il resto.

Cosa questo modo non è: un foglio di calcolo e uno strumento di interrogazione. Non si
modifica, non si ordina e non si filtra, perché ognuna di quelle cose vuole una risposta su
come riscrivere il file, che un visualizzatore non ha.

Il testo è colorato secondo il linguaggio che il nome del file implica, come nell'editor. Il
visualizzatore legge solo quello che mostra, quindi la colorazione comincia in cima allo
schermo: un commento aperto più su nel file non viene portato fin lì. È il prezzo di aprire
subito un log da quaranta gigabyte, e lo paga solo il visualizzatore — l'editor ha tutto il
file e lo colora esattamente.

# I binari

`F5` disassembla, a colori: salti, chiamate e ritorni spiccano sul resto, registri e numeri si
distinguono, e il nome di ogni funzione apre il suo codice. La vista esadecimale è colorata per
byte — gli zeri attenuati, così il codice e le stringhe di un file sono dove sta il colore. x86,
x86-64 e AArch64 sono decodificati nel programma stesso; su un'altra
architettura chiede a `objdump`, e lo dice invece di indovinare. Un modulo WebAssembly viene
stampato nel suo formato testuale (WAT), con i nomi che dà la sua sezione `name`, e
`Shift+F11` ne elenca sezioni, import, export e funzioni. Le istruzioni AArch64 sono
lunghe quattro byte ciascuna, quindi una parola che non si decodifica è una riga `(bad)` e non
quattro, e un salto è mostrato come l'indirizzo a cui arriva, non come lo scostamento scritto
nell'istruzione. `Enter` su una `call` o una
`jmp` la segue e `Backspace` torna, con i posti da cui sei saltato tenuti sullo schermo.

Su un disassemblato `F7` cerca le *istruzioni*, non i byte: `call` trova tutte le chiamate,
`mov *, eax` tutti gli spostamenti in quel registro, e `*` sta per quello che c'è fra i pezzi
del modello.

`Shift+F11` apre la struttura di un eseguibile: ELF, PE, Mach-O, `ar` e le famiglie più vecchie — NE,
LE e LX, e il TE di cui è fatto il firmware UEFI — ogni campo di testata con i
byte grezzi accanto al significato, le sezioni, gli import e gli export, e i simboli — che poi
danno il nome alle funzioni nel disassemblato. `Enter` su una posizione prende i byte che stanno
lì.

Dice anche quello che il programma dice di sé:

- **un programma Windows** (PE): la risorsa di versione — versione del file e del prodotto,
  azienda, descrizione, copyright, nome originale — il livello di esecuzione che chiede il suo
  manifest (se avviarlo fa comparire il prompt UAC), le mitigazioni che attiva (ASLR, DEP,
  Control Flow Guard), il PDB in cui sono finite le informazioni di debug, e se è **firmato** e
  da chi;
- **un programma Linux** (ELF): il build id, il kernel più vecchio su cui gira, i compilatori
  che l'hanno prodotto, il file in cui sono state separate le informazioni di debug, un build
  id di Go o il pacchetto da cui viene;
- **un programma macOS** (Mach-O): l'UUID, il macOS o iOS più vecchio su cui gira e l'SDK, gli
  strumenti, la versione di ogni libreria, e la **firma del codice** — identificativo, team, ad
  hoc o no, hardened runtime.

Una firma viene letta e **non verificata**: il pannello nomina i certificati, e lo dice. Se una
firma è valida dipende dalla macchina che dovrà fidarsene, quindi quel controllo è lasciato
agli strumenti del sistema.

Lo stesso tasto risponde anche per i file che non sono programmi:

- **un video o un suono** — MP4, MOV, M4A, MKV, WebM, AVI, WAV: quanto dura, le tracce, il
  codec di ognuna, la risoluzione o la frequenza di campionamento, la lingua, i tag, e i box o
  i chunk del contenitore come righe su cui `Enter` salta;
- **un PDF**: la versione, quante pagine, il formato della prima, il titolo, l'autore e il
  produttore, se è cifrato e cosa permette allora, quante volte è stato salvato da quando è
  stato scritto — e le pagine stesse, ogni riga che porta al suo oggetto;
- **una foto** — JPEG, PNG, GIF: le dimensioni, e per un JPEG l'EXIF — fotocamera, obiettivo,
  quando è stata scattata, esposizione, diaframma, ISO — e **dove è stata scattata**, su una
  riga a sé, perché è la cosa di una foto che più spesso non si sa di stare mandando; il testo
  (compresso o no) e la data di un PNG; dimensioni, animazione ed EXIF di un WebP;
- **un'immagine fatta da un modello** — una sezione **AI generation** con cosa è stato usato e
  come: lo strumento (ComfyUI, AUTOMATIC1111, Forge, Fooocus, SwarmUI, InvokeAI, NovelAI), il
  modello, le LoRA con il loro peso, gli encoder di testo e il VAE, il prompt e quello
  negativo, il seed, gli step, cfg e guidance di Flux, il sampler, lo scheduler e le
  dimensioni. Il grafo di ComfyUI viene seguito a ritroso dal sampler — `KSampler`, oppure
  `SamplerCustomAdvanced` di Flux attraverso `RandomNoise`, `FluxGuidance`, `BasicScheduler`,
  `UNETLoader` e `DualCLIPLoader` — così il riassunto è quello che è girato davvero. `Enter`
  sulla riga *prompt (graph)* o *workflow* lo apre tutto, il JSON impaginato, e `F4` torna
  indietro. Un'immagine con le **content credentials** (C2PA) dice chi ha firmato la
  dichiarazione e se la dichiara generata. Per togliere tutto questo, **File → Togli i
  metadati dalle immagini** (`file.strip_metadata`) sulle immagini del pannello: tutti, solo
  quelli scritti dal modello, o tutti tranne l'EXIF della fotocamera e il copyright (la
  posizione GPS se ne va). L'immagine non viene ricodificata — i pixel restano gli stessi byte
  — e `Ctrl+Alt+Z` rimette i metadati;
- **un documento d'ufficio** — `.docx`, `.xlsx`, `.pptx`, `.odt`, `.ods`, `.odp`, e i più
  vecchi `.doc`, `.xls` e `.ppt`: titolo, autore e chi l'ha salvato per ultimo, quando è stato
  creato e modificato, quante revisioni, pagine, parole o diapositive, l'azienda e il
  programma che l'ha scritto; per i più vecchi anche i flussi di cui è fatto il file;
- **un messaggio di posta** — `.eml` e il `.msg` di Outlook: chi l'ha mandato, a chi,
  l'oggetto e la data, e sotto l'albero delle sue parti, ognuna con tipo, codifica, dimensione
  e nome — lo stesso albero che `structure.txt` mostra quando il messaggio è aperto come
  cartella (*File di posta*). `Enter` su una parte di un `.eml` porta dove comincia nel file;
- **la musica** — MP3, FLAC, Ogg Vorbis, Opus: titolo, artista, album, anno, traccia, genere,
  la copertina (fronte, retro… e il formato; `Invio` la mostra, `F2` torna ai byte), e per FLAC e Ogg il flusso e la durata. Un MP3
  mostra anche i suoi link (la pagina del brano), i testi aggiuntivi che porta, il **testo del
  brano** — su una riga, con `Invio` che apre le parole riga per riga — e, dal primo frame
  audio, formato, frequenza, canali, bitrate e durata esatta. Un brano fatto con Suno lo dice,
  con il momento in cui è stato creato e il suo id su Suno, e il suo manifest C2PA firmato
  compare come credenziali del contenuto.

`Shift+F11` non mostra un'immagine del file. I fotogrammi di un video li mostra `F3` stesso (*I
video*, qui sopra); per il testo di un PDF o per quello che `ffprobe` dice di un film si
prepara una regola `[[decompile]]` (`pdftotext`, `ffprobe`) e si preme `Shift+F6`.

`Shift+F5` fa la stessa cosa senza regola: chiede un comando, gli passa questo file, e legge
quello che il comando ha stampato invece del file — `strings`, `xxd`, `pdftotext`, `objdump
-d`, `jq .`, uno script tuo. Il file va in coda alla riga a meno che la riga non lo nomini già
(`!.!` è dove finisce se lo vuoi in mezzo), la riga la esegue la tua shell, quindi le pipe
funzionano, e `Backspace` torna al file vero. È la *filtered view* di Midnight Commander, ed è
la risposta a tutti i formati per cui nessuno ha scritto una regola.

`Ctrl+Alt+G` — il tasto git del pannello — chiede a git chi ha scritto il file: `git blame`, il
commit, l'autore e la data davanti a ogni riga, aperto sulla riga che era in cima, così quello
che stavi leggendo è ancora sullo schermo. `Backspace` torna al file.

I file sorgente, i class file e il bytecode hanno un listato tutto loro dove ha senso: un
`.class` è mostrato come lo mostra `javap -c`, con la constant pool risolta nei commenti.

# Due file affiancati

`Ctrl+Shift+D` — *Confronta due file* nel menu Comandi — mette il file sotto il cursore
del pannello di sinistra accanto a quello sotto il cursore di destra e segna quello che
cambia. *Confronta per contenuto* risponde a quali di cento coppie sono diverse; questo
risponde a cosa, in una coppia, è diverso.

Il file di sinistra è il *prima* e quello di destra il *dopo*, e la schermata si legge come un
diff: quello che c'è solo a sinistra ha la riga intera su fondo rosso con un `-` accanto al
numero, quello che porta la destra la ha su fondo verde con un `+`, e una riga cambiata è tutte e due le cose — rossa a sinistra, verde
a destra — con dentro segnata la parte che è davvero cambiata, così l'occhio va al carattere
che conta. Ogni colonna porta i propri numeri di riga, e una riga che esiste da un solo lato ha
il numero da quel lato e niente di fronte. Il piede dice quale differenza di quante è sullo
schermo, e quante righe sono andate e venute (`-3 +5`).

`Alt+↓` e `Alt+↑` vanno da una differenza all'altra, che è il modo in cui si legge un diff;
l'ultima dice che è l'ultima invece di ricominciare dall'inizio. Le frecce, `PgSu`, `PgGiù`,
`Home` e `Fine` muovono per righe, `←` e `→` scorrono le due colonne insieme, e `Tab` cambia
quale delle due stai leggendo. `F12` elenca questa schermata con i visualizzatori e gli editor
aperti, `F1` apre questo capitolo, e `Esc`, `F3` o `F10` la chiude.

`F5` porta una differenza da una parte all'altra: la colonna in cui stai prende la versione
dell'altra della differenza in cima allo schermo, quindi `Tab` scegli quale file cambia e
`Alt+↓` quale differenza. Si spostano righe intere — una riga che ha solo l'altro lato viene
aggiunta, una riga che ha solo questo lato va via — e una riga che esce da un file Unix per
entrare in uno DOS riceve i fine riga DOS, così non ti ritrovi con l'unica riga strana dentro.
Su una riga su cui i due file sono d'accordo, `F5` dice che qui non c'è nessuna differenza
invece di prendere la prossima di sorpresa.

Niente viene scritto fino a `F2`. Il file che ha preso qualcosa porta un `*` accanto al nome,
`F2` lo scrive — accanto all'originale e rinominato sopra, così un'interruzione lascia intero
quello che c'era — e appena scritto il `*` va via, così un secondo `F2` non ha niente da fare
e lo dice. `Esc` con qualcosa non scritto lo dice e se ne va alla pressione dopo, che è il modo
in cui una schermata senza un dialogo proprio ti chiede se hai fatto sul serio.

`U` mostra lo stesso confronto in una colonna sola invece di due, come si legge una patch: una
riga che hanno entrambi i file una volta, con il suo numero in ciascuno, e una differenza come
le righe andate via, `-` e rosse, seguite da quelle arrivate, `+` e verdi. Tutto il resto è la
stessa schermata — `Alt+↓`, `F5`, `F2`, i tre tasti qui sotto — e un altro `U` rimette le due
colonne.

`Shift+F2` salva il confronto come patch: un diff unificato con tre righe di contesto attorno
a ogni modifica, quello che `patch` e `git apply` accettano. Chiede un nome, proponendo quello
del file di destra con `.diff` in fondo; un nome senza cartella davanti finisce nella cartella
del pannello attivo, ed `Esc` alla domanda torna al confronto. Si salva ciò che è sullo
schermo, quindi le differenze portate di là con `F5` ci sono, e con spazi o maiuscole ignorati
la patch è da leggere più che da applicare. Due file uguali non hanno patch, e il tasto lo
dice.

Tre tasti cambiano cosa conta come differenza, e ognuno riallinea subito i due file: `W` ignora
gli spazi, `C` ignora le maiuscole, `E` ignora come finiscono le righe. I fine riga partono da
quello che è stato detto l'ultima volta al dialogo del confronto, così i due sono d'accordo su
cosa vuol dire "uguale" — lo stesso checkout su Windows e su Linux è diverso in ogni riga e in
niente che conti.

Due file uguali si aprono comunque, e la schermata lo dice invece di lasciarti scorrere alla
ricerca di una differenza che non c'è.

I due file devono essere su questo disco e sotto i 16 MiB: di ognuno si legge tutto in memoria
per allinearli, quindi un file su un server o dentro un archivio lo dice col suo nome invece di
scaricarne una copia che non hai chiesto.

**Due file che non sono testo** — due build di un programma, due immagini di firmware, due
fotografie — vengono invece confrontati byte per byte: il byte 0 con il byte 0, fino alla fine
del più lungo. Il tasto è lo stesso; quale schermata si apre lo decide ciò che i file sono. Il
confronto gira in background, per quanto grande sia la coppia, ed `Esc` lo ferma. Quando è
finito la schermata è sulla prima differenza: una colonna di offset, poi i byte di ciascun
file in esadecimale e come caratteri, quelli del file di sinistra a sinistra. Un byte su cui
i due non concordano è rosso a sinistra e verde a destra, e dove il file più corto è finito
il suo lato resta vuoto. La riga con i nomi dice quanto è lungo ciascun file, al byte; il
piede dice quale differenza di quante è sullo schermo, l'offset della prima e quanti byte
sono diversi in tutto.

`Alt+↓` e `Alt+↑` vanno da una differenza alla successiva — una differenza è una sequenza di
byte diversi — e le frecce, `PgSu`, `PgGiù`, `Home` e `Fine` si muovono per righe. Due file con
gli stessi byte lo dicono, con la loro lunghezza. Qui non si unisce e non si scrive nulla: per
cambiare un byte, `F4` sul file è l'editor esadecimale. Il confronto è per posizione, come fa
`cmp`, quindi un byte inserito all'inizio rende diverso tutto ciò che segue.

# Delphi

I file propri di Delphi si leggono come li mostra Delphi.

**Form.** Una `.dfm`, `.fmx`, `.lfm` o `.xfm` salvata come testo è colorata — `object`, `end`,
le proprietà, le stringhe, i dati binari in `{ … }`. Una salvata in **binario**, che comincia
con `TPF0` e che i progetti più vecchi conservano, si apre sul testo che mostrerebbe *View as
Text* di Delphi: gli oggetti annidati, `inherited` e `inline` dove ci sono, ogni proprietà
`Nome = valore`, gli insiemi in `[ … ]`, le liste in `( … )`, le collection in `< … >` e i
dati binari in esadecimale. `F4` passa ai byte, e torna indietro.

**Programmi.** `Shift+F11` su un `.exe`, `.dll` o `.bpl` compilato con Delphi o C++Builder ha una
parte *Delphi*: quale dei due l'ha compilato, i package che richiede, quante unit contiene e i
loro nomi, e ogni form al suo interno con nome e classe. `Invio` su una form la apre come
testo, come se fosse la sua `.dfm`.

**Sorgenti.** `.pas`, `.dpr`, `.dpk`, `.lpr`, `.pp` e `.inc` sono colorati come Pascal, con
le parole riservate e le direttive di Delphi come parole chiave in qualunque maiuscolo, `$FF`
e `#13` come numeri, e le direttive `{$…}` distinte dai commenti; un membro dopo un punto —
`E.Message` — è un nome, non la direttiva che si scrive uguale. Una linea sottile scende lungo
ogni `begin … end`, `try … end`, `case`, `repeat … until` e `class` o `record` dichiarati, come
la disegna l'IDE, e lungo ogni `object … end` di una form. Un `{ … }` di dati binari in una
form, o qualunque commento aperto sopra la finestra, tiene il suo colore quando la sua prima
riga esce dallo schermo. Il tema `delphi-dark-2027` dà a tutto il programma i colori scuri
dell'IDE.

**Progetti.** `.dproj`, `.groupproj` e `.cbproj` sono colorati come XML; `.dof` e `.dsk` come
INI.

**Quello che l'IDE lascia in giro.** Il gruppo `<delphi>` — `*.~*`, `__history`, `__recovery`,
`*.dcu`, `*.identcache`, `*.local`, `*.dsk` e il resto — è disegnato spento, come i file
temporanei, e `Grigio +` con `<delphi>` lo seleziona tutto per `F8`.
