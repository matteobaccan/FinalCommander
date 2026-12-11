# Che cos'è

FinalCommander è un file manager a due pannelli che funziona nello stesso modo su Linux, macOS
e Windows. Un solo programma, una sola serie di tasti, un solo file di configurazione — su
ogni macchina davanti a cui ti siedi.

Quella somiglianza è il punto. Il file manager ortodosso è un'idea di quarant'anni che ogni
piattaforma ha reinventato per conto proprio: Norton Commander, poi FAR su Windows, Midnight
Commander su Unix, una mezza dozzina di altri su ciascuna. Ognuno è buono; nessuno è
ovunque, e i tasti non sono mai esattamente gli stessi due volte. Così le abitudini imparate
su una macchina smettono di funzionare su quella dopo.

Questo programma ricostruisce l'idea in modo portabile invece di portare uno di quelli. I
tasti sono quelli di FAR per default, perché è il più completo; c'è un profilo Midnight
Commander per le dita che hanno imparato quelli; il pannello è disegnato con i colori di FAR;
e le parti che sono sempre state solo su una piattaforma — la gestione degli archivi, il
disassemblatore del visualizzatore, l'editor esadecimale — qui ci sono su tutte e tre.

# Da dove cominciare

`F1` apre l'aiuto per il posto in cui sei, a tutto schermo: i tasti di quella schermata,
ognuno con una riga che dice cosa fa, raggruppati per argomento — dieci tasti che fanno la
stessa cosa a dieci scorciatoie sono una riga sola, `Alt+0…9` — e sotto gli argomenti del
manuale su quella schermata. `Invio` li mostra nell'indice. L'indice (`Shift+F1`) è un
albero: ogni capitolo e, sotto, gli argomenti di cui è fatto, una pagina ciascuno.
`Ctrl+PgGiù` passa all'argomento successivo e `Ctrl+PgSu` a quello prima, `Backspace` torna
alla pagina di prima, ed `Esc` esce dall'aiuto da qualunque punto e ti rimette dove eri,
come in FAR. `F7` ovunque nell'aiuto cerca una parola in tutti gli argomenti insieme ed
elenca le righe che la contengono; `Invio` su una apre il suo argomento in quel punto. `F9` è la
barra dei menu, che nomina ogni dialogo e il tasto che lo apre: si accende senza coprire
niente, e `Invio`, `↓` o la lettera disegnata su un titolo tira giù quel menu — `Esc` lo
richiude e un secondo `Esc` restituisce i pannelli. `F10` esce da qualunque cosa tu sia
dentro.

La barra dei tasti in fondo dice sempre cosa fanno `F1`…`F12` *in questo momento* — nel
pannello, nel visualizzatore, nell'editor — e segue il modificatore che tieni premuto, quindi
tenendo `Shift` mostra la riga con lo `Shift`.

Niente è nascosto dietro un mouse: ogni azione del programma è un comando con un nome, ogni
comando si può legare a un tasto, e le pagine "I tasti" e "Tutti i comandi" di questo aiuto
sono generate dalla mappatura che il programma sta davvero usando, quindi non possono
allontanarsi dalla verità.

# Entrare, e uscire

`fcmd --view FILE` parte sul visualizzatore, `fcmd --edit FILE` sull'editor e `fcmd --diff A B`
sui due file affiancati; lasciare quella schermata chiude il programma invece di finire sui
pannelli. È questo che lo rende usabile dove un file manager viene *chiamato*: come `$VISUAL`,
come `git difftool`, come pager in uno script. Un nome che non esiste apre un editor vuoto, come
fa `Shift+F4`.

Uscendo, il programma può lasciare la shell dove era il pannello, come fa quello di Midnight
Commander. Un programma non può cambiare la cartella della shell che l'ha avviato, quindi serve
una piccola funzione nella shell, che `fcmd --shell-init` stampa per `bash`, `zsh`, `fish` o
`powershell`. Basta una riga nel file di avvio della shell:

    eval "$(fcmd --shell-init bash)"

Da lì in poi `fcmd` è la funzione: lancia il programma con `-P FILE`, che annota la cartella in
cui è finito il pannello attivo, e ci va. Uscire dentro un archivio ti lascia nella cartella che
lo contiene; un pannello su un server lascia la shell dov'era.

