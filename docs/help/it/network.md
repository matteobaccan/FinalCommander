# I server

`Alt+F1` e `Alt+F2` elencano le connessioni salvate accanto ai dischi. `n` scrive un URL:

    sftp://io@host/srv/www
    ftp://io@host/pub
    ftps://io@host/pub        lo stesso server con TLS
    webdavs://io@host/remote.php/dav/files/io/
    webdav://io@host:8080/share

Un pannello connesso è un pannello normale: i tasti sono gli stessi, una copia da o verso di
esso è un lavoro normale con una normale barra di avanzamento, e `F4` modifica un file remoto
portandolo qui e riscrivendolo quando salvi. La porta segue il protocollo quando l'URL non la
dice — 22 per SFTP, 21 per entrambe le grafie di FTP — e un server che offre `ftp` e `ftps`
sulla porta 21 è due connessioni, non una.

`Invio` su una sessione salvata — nel pannello NetBox o nell'elenco *Connessioni* — lascia la
lista sullo schermo con un riquadro che dice cosa si sta aprendo, e il pannello va sul server
solo quando la connessione c'è. Se non riesce, il riquadro dice perché e un tasto qualsiasi ti
lascia sulla lista, sulla stessa riga: non resti mai su un pannello che sembra connesso e non lo
è. `Esc` smette di aspettare. Una sessione salvata dal pannello NetBox ti riporta sul pannello,
sulla sua riga, e su una lista vuota `Invio` (o `Shift+F4`) crea la prima.

Una password digitata per un server viene conservata, quando la connessione è riuscita, in
`fcmd-secrets.vault` — il file cifrato di fcmd accanto alle impostazioni — e la connessione
successiva la prende da lì; la prima volta scegli la password del file (vuota: non si
conserva). Quella password si chiede quando serve il primo segreto, resta in memoria mentre
lavori e viene dimenticata dopo cinque minuti senza tasti. Una password conservata che il
server rifiuta viene richiesta, non riprovata.

Una sessione salvata può limitare la velocità di una copia da o verso di essa: *Limite di
velocità* nel suo dialogo (`max_kbps` nel blocco `[[site]]`), in kilobyte al secondo, così un
grosso caricamento lascia usabile il resto della linea. Una copia fra due server limitati va
alla velocità del più lento.

## Cosa FTP non può fare, e lo dice

SFTP è un filesystem; FTP è un protocollo di *trasferimento* di file, e la differenza si vede:

* **Niente link.** Niente in FTP ne crea uno, e un elenco solo a volte dice dove punta.
* **Niente su cui posizionarsi.** Il visualizzatore legge un file remoto scaricandolo prima in
  ogni caso, quindi questo si vede solo su un file molto grande, dove l'attesa è tutto il file
  invece della prima pagina.
* **Tempi e permessi sono estensioni.** `MFMT` imposta un orario e `SITE CHMOD` i permessi; la
  maggior parte dei server ha entrambi, e uno che non li ha lo dice con le proprie parole
  invece di perdere in silenzio la data di una copia.
* **Una data è affidabile solo da un server moderno.** `MLSD`, che è la prima cosa che viene
  chiesta, dà l'orario in UTC al secondo. Un server troppo vecchio per averlo risponde con il
  testo che stampa il suo `ls`, dove sui file recenti manca l'anno e il fuso orario non è mai
  detto — quindi quelle righe sono mostrate **senza** data. Una data sbagliata di un anno è
  peggio di nessuna data: ordinare per data, e "solo i file più nuovi di questi" nel dialogo
  di copia, le crederebbero entrambi.

Un trasferimento apre una connessione tutta sua e fa di nuovo il login, che è quello che fanno
i client FTP grafici e quello che evita che un elenco resti in attesa dietro a uno scaricamento.
Una password è quindi tenuta in memoria mentre la connessione è aperta — e nel file cifrato dei
segreti quando ha funzionato, mai in chiaro da nessuna parte — e a un utente chiamato `anonymous` o `ftp` non viene chiesta affatto.

FTPS è TLS esplicito: la connessione parte in chiaro e viene protetta con `AUTH TLS` prima che
la password parta, e anche le connessioni dati sono protette. Il certificato è verificato
contro le autorità di questa macchina, che è quello che fa funzionare un server dietro la CA
aziendale senza spegnere niente. L'FTPS implicito sulla porta 990 è deprecato e qui non c'è.

## WebDAV

`webdav://` è HTTP e `webdavs://` è HTTPS — le porte sono 80 e 443 quando l'URL non le dice —
e il percorso è quello che pubblica il server, che su Nextcloud e ownCloud è
`/remote.php/dav/files/<utente>/` e su un Apache con `mod_dav` è quello che dice l'`Alias`.

Un elenco è una richiesta, un file è un `GET`, scriverne uno è un `PUT` del file intero, una
cartella è un `MKCOL`, e cancellare una cartella porta via il suo albero in una sola richiesta.
Quello che questo costa:

* **Un file si scrive intero.** Non c'è niente da troncare e niente in cui scrivere nel mezzo,
  quindi `F4` su un file remoto lo salva mandandolo tutto — che è comunque quello che fa
  l'editor, dato che porta il file qui e lo riscrive.
* **Un orario non si può impostare e nemmeno i permessi.** In WebDAV la data di modifica di un
  file è del server — è una proprietà *viva* — e HTTP non ha bit di permesso. Una copia verso
  un pannello WebDAV dice quindi che non ha potuto portare la data, invece di dichiarare
  successo e lasciare il file datato adesso. (`Ctrl+A` non ha niente da offrire su un percorso
  così.)
* **Una rinomina non sostituisce niente.** `F6` su un nome già occupato viene rifiutato dal
  server invece di sovrascriverlo in silenzio.
* **Una password viene mandata a ogni richiesta**, come autenticazione HTTP basic sulla
  connessione — che è il motivo per cui `webdavs://` è quello da usare e `webdav://` è per un
  server su questa macchina o dietro una VPN. Una condivisione che non chiede login si
  raggiunge lasciando fuori l'utente dall'URL.

Quello che non c'è ancora: l'autenticazione digest (basic è quello che in pratica accettano
tutti i server su TLS), il locking e le proprietà di quota.

Una host key che il programma non ha mai visto lo fa fermare e la mostra prima che venga
mandato qualcosa, e la registra solo se glielo dici. Una password viene chiesta quando serve,
non viene mai mostrata e non viene mai scritta in chiaro: se funziona, va nel file cifrato dei
segreti.

Una host key **registrata e diversa** viene rifiutata, e qui niente la accetta: un server che
qualcuno ha rifatto e qualcuno che si è messo in mezzo, da questa parte, sono identici. Il
dialogo dice quale file `known_hosts` e quale riga contiene la chiave vecchia, e il suo altro
bottone apre quel file nell'editor su quella riga — sotto il cursore c'è *Annulla*. Togliere la
riga tocca a te, con gli occhi sopra: è quello che `ssh` ti fa fare, per lo stesso motivo.

`F7` nel gestore delle connessioni salva una sessione, `F4` ne modifica una, e `d` disconnette.
Quello che viene salvato è l'host, l'utente e il percorso — non la password.

## I tunnel

`F9 → Comandi → Apri un tunnel…` (o `net.tunnel` dalla palette dei comandi) inoltra una porta
sulla connessione su cui sta il pannello — la stessa cosa di `ssh -L`, senza un secondo ssh e
senza una seconda autenticazione:

    8080:db.interno:5432     la 8080 di questa macchina raggiunge db.interno:5432 dal server
    db.interno:5432          la stessa porta su entrambi i lati
    5432                     la 5432 del server

Qualunque cosa si colleghi alla porta locale viene portata sulla sessione ed esce dall'altro
capo come se fosse stata aperta là — un client di database, un browser, o il pannello `s3://`
di questo stesso programma puntato su un MinIO che nessuno fuori dalla sala macchine può
raggiungere.

La porta locale è aperta su **127.0.0.1**, non su tutte le interfacce: un tunnel è la rete del
server consegnata a questa macchina, e aprirlo ovunque la consegnerebbe al resto dell'ufficio.
`Tunnel…` nello stesso menu elenca quelli aperti con tre contatori — connessioni portate,
aperte ora, rifiutate dall'altro capo — e `Enter` su una riga lo chiude, liberando subito la
porta.

## Un altro FinalCommander in rete (Link)

Una cartella di un altro computer della stessa rete locale, in un pannello, senza installare
nulla oltre a FinalCommander su entrambi — e senza che nulla sia raggiungibile finché la
persona all'altra macchina non dice sì.

**Sulla macchina che condivide**: porta un pannello sulla cartella e scegli `F9 → Comandi →
Link: accetta chiamate sì/no`. La riga di stato dice l'ID della macchina — nove cifre,
`123 456 789` — e nell'angolo resta `LINK` finché le chiamate sono accettate. La cartella è
offerta in sola lettura. Per condividerla a ogni avvio, imposta `link.accept = true` e la
cartella in `link.share`.

**Sulla macchina che chiama**: nel NetBox (`Alt+N`), `Ins` per una nuova sessione, protocollo
*Link*, l'ID dell'altra macchina come host e l'utente vuoto (o il nome della cartella).
Aprendola, la macchina viene cercata con un broadcast sulla rete locale e chiamata; la riga di
stato mostra un codice di sei cifre.

**Su un'altra rete** — un secondo router, un Wi-Fi tenuto separato dalla rete via cavo — la
ricerca non arriva, perché nessun broadcast passa da una rete all'altra. Come host metti
l'indirizzo IP dell'altra macchina al posto dell'ID: la sua riga di stato lo mostra accanto
all'ID quando il Link è acceso (`568 765 292 · 192.168.1.10`). La chiamata va allora diretta
alla porta TCP 47831, che è quella che il suo firewall deve lasciar passare.

**La chiamata**: la macchina chiamata mostra chi chiama, la cartella chiesta e le stesse sei
cifre. Confrontale — al telefono, o da una scrivania all'altra — e accetta solo se sono
uguali: un codice diverso vuol dire qualcuno in mezzo. Il pulsante acceso è *Annulla*, così
un `Invio` battuto per caso rifiuta. Accettata la chiamata, il pannello di chi chiama elenca
la cartella; vedere, copiare fuori, cercare e confrontare funzionano come su qualunque server.

Mentre qualcuno legge, nell'angolo c'è `LINK 1`; `Ctrl+Alt+L` sui pannelli chiude tutte le
chiamate insieme, e così anche spegnere il Link. Tutto è cifrato (TLS 1.3), si accettano solo
indirizzi privati, e una macchina la cui chiave cambia viene rifiutata la volta dopo, con il
nome del file da correggere — `link-known`, accanto alle impostazioni — se è stata
reinstallata.

**Chi è connesso.** Nell'angolo della riga di stato resta `LINK (ID · indirizzo)` finché il
Link è acceso, con il numero di chi è connesso (`LINK 2 (…)`), e la scritta lampeggia mentre
passano dati. *Comandi → Link: connessioni*, o un clic su quell'angolo, apre la finestra del
Link: chi sta leggendo questo computer, da quale indirizzo e da quando. `F8` chiude quella sotto
il cursore, `Ctrl+Alt+L` tutte. Più computer possono essere connessi nello stesso momento.

**Un PIN, per le proprie macchine.** `fcmd --link-pin` sulla macchina che condivide imposta
un PIN (almeno sei caratteri; vuoto lo toglie). Chi lo conosce entra senza la domanda: nella
sua sessione del NetBox scegli *ask* come autenticazione e dai il PIN quando viene chiesta la
password. Il PIN non viene mai spedito — i due lati dimostrano di conoscerlo senza dirlo — e
cinque PIN sbagliati bloccano chi chiama per dieci minuti.

**Una macchina senza nessuno davanti** — un router con una chiavetta USB, un server di casa —
condivide una cartella con `fcmd --link-serve /mnt/usb`, senza schermo e finché non viene
fermato. Non essendoci nessuno a rispondere, entra solo chi ha il PIN, quindi va impostato
prima. Stampa l'ID della macchina e poi una riga per ogni chiamata. `link.port` fissa la porta
TCP quando va aperto un firewall (e la UDP 47831, per farsi trovare).
`packaging/openwrt/fcmd-link` lo fa girare come servizio OpenWrt, e
`packaging/systemd/fcmd-link.service` come servizio systemd.

## Attraverso un host di salto

Un server che da qui non si raggiunge, ma che si raggiunge da una macchina che invece sì, è un
campo nell'editor della sessione e non un problema: `Alt+N`, `F4` sulla sessione, pagina
*SFTP*, **Host di salto**.

    bastion.example.net               l'utente della sessione, porta 22
    gate@bastion.example.net          un altro account per entrare
    gate@bastion.example.net:2222     e un'altra porta
    [2001:db8::1]:2222                un indirizzo, fra parentesi quadre come altrove

È `ssh -J`, e funziona come lo fa `ssh`: prima una sessione sul bastione, poi un canale dal
bastione alla destinazione, poi la sessione SSH della destinazione *dentro quel canale*. Il
bastione trasporta byte che non può leggere — scambio di chiavi, autenticazione e file della
destinazione restano da un capo all'altro — e non vede nessuna chiave tua, che è ciò che rende
questa strada più sicura dell'inoltro dell'agente.

La chiave di ogni macchina è verificata sotto il proprio nome, quindi la prima connessione può
chiedere due volte: una per il bastione, una per il server dietro di lui. Dire di sì a uno non
è dire di sì all'altro, ed è esattamente il punto.

**Il bastione viene autenticato con l'agente, oppure con lo stesso file di chiave della
sessione.** Una password scritta per una macchina non viene mai mandata a un'altra, così una
sessione impostata su *chiedi la password* arriva all'host di salto con l'agente, e lo dice
quando un agente non c'è. L'host di salto è solo di SFTP: FTP e WebDAV non hanno nulla con cui
costruire un tunnel, e per loro la pagina del campo è grigia.

Un salto solo, non una catena: `ssh -J a,b,c` è una lista, questo è un host.

## Un server con SSH ma senza SFTP

Router, NAS e piccole schede spesso hanno un server SSH senza SFTP dietro. Una sessione
`sftp://` (o `scp://`) verso uno di questi si apre comunque: quando il server rifiuta SFTP, il
pannello lavora attraverso la sua shell — `ls` per elencare, `cat` per leggere e scrivere,
`mkdir`, `mv`, `rm`, `chmod` per il resto — e i tasti sono gli stessi, solo più lenti su una
cartella grande.

## La posta su un server (IMAP)

`imap://io@host/` (porta 143) e `imaps://io@host/` (porta 993, TLS — quello che offrono i
provider di posta) aprono un server di posta come pannello, in sola lettura. Le cartelle sono
le caselle; dentro una, ogni messaggio è un file che porta il suo numero e il suo oggetto,
`41 Riunione spostata.eml`, con la sua dimensione e l'ora di arrivo. `F3` ne legge uno, `F5`
lo copia qui, e `Enter` sulla copia lo apre come fa il contenitore della posta — intestazioni,
testo e allegati. Leggere un messaggio non lo segna come letto, e sul server non cambia mai
niente: nessun messaggio viene cancellato, spostato o contrassegnato. La password viene chiesta
alla connessione, come per FTP.

## I bucket

Un servizio di object storage — S3 stesso, o MinIO, Ceph, R2, Wasabi, qualunque cosa parli lo
stesso protocollo — è anch'esso un pannello, una volta che `fcmd.toml` ha un blocco `[[s3]]`
che dice dov'è:

    s3://logs/2024/08/
    s3://lavoro@logs/2024/08/     il servizio chiamato `lavoro`
    s3://lavoro@/                 i bucket che quel servizio vede

Un bucket non ha cartelle dentro. `2024/08/13/access.log` è una chiave con delle barre dentro,
e quello che il pannello mostra come cartella è l'insieme delle chiavi che cominciano allo
stesso modo fino alla barra successiva — cosa che calcola il servizio, non questo programma. È
per questo che un prefisso si apre in un bucket da dieci milioni di oggetti alla stessa
velocità che in uno da dieci.

Chiedere tutto quello che sta sotto un prefisso, a qualunque profondità, è un'altra cosa:
quello è davvero un elenco di tutto il bucket, mille richieste per un milione di chiavi, e si
ferma a `listing_cap` righe. Quando si ferma, il piede del pannello dice `(parziale)` per tutto
il tempo in cui quell'elenco resta sullo schermo, perché un conteggio che non è il conteggio
totale non deve sembrarlo.

Le chiavi non stanno mai in `fcmd.toml`. Vengono da `AWS_ACCESS_KEY_ID` e
`AWS_SECRET_ACCESS_KEY`, o da `~/.aws/credentials` — il file che gli strumenti AWS si dividono,
profili compresi. Un bucket che chiunque può leggere vuole `credentials = "anonymous"` e nessuna
chiave.

**Quale profilo.** `credentials = "aws:lavoro"` nel blocco ne nomina uno, e *Comandi → Profilo
AWS di un object store* (`net.s3.profile`) ne sceglie uno da un elenco: con il pannello in un
bucket del servizio, o il cursore sulla sua riga `s3://nome@` nel pannello delle sessioni,
mostra *Ambiente* — le variabili `AWS_*`, altrimenti il profilo `default` — poi ogni profilo
trovato in `~/.aws/credentials` e in `~/.aws/config` con accanto la sua regione, poi *Anonimo*.
`Invio` firma da lì in poi le richieste del servizio con quel profilo, e rilegge un pannello
che si trova in uno dei suoi bucket. La scelta vale per la sessione; *Opzioni → Salva
impostazioni* la conserva.

La regione è quella del blocco, `region`, quando c'è; altrimenti `AWS_REGION`, poi la `region`
che il profilo ha in `~/.aws/config`, poi `us-east-1`. `AWS_SHARED_CREDENTIALS_FILE` e
`AWS_CONFIG_FILE` sono rispettate quando i due file stanno altrove. Un profilo segnato *senza
chiavi* firma a modo suo — single sign-on, un ruolo — cosa che parlano solo gli strumenti AWS:
`aws configure export-credentials --format env` lo trasforma in variabili che questo programma
legge.

`F3` su un oggetto lo porta giù in una copia temporanea e mostra quella, come fa per un file su
un server, e `net.fetch_limit_mb` è il tetto a quello che scarica. `F4` modifica quella copia e
il salvataggio la rimanda su con una sola scrittura.

`F5`, `F6`, `F7` e `F8` funzionano su un bucket come funzionano altrove, con lo stesso dialogo,
la stessa barra di avanzamento, la stessa domanda sulla sovrascrittura e lo stesso `Esc`. Una
copia dentro un bucket è un caricamento preso dal disco mentre scorre; una copia fuori è uno
scaricamento scritto direttamente nel file; una copia da una chiave a un'altra dentro lo stesso
servizio la fa il servizio, quindi i byte non passano da qui, ed è questo che rende
sostenibile copiare un oggetto grande.

**Un link da dare a qualcuno.** `Ctrl+Alt+O` su un oggetto — *Comandi → Link condiviso a un
oggetto* — chiede per quanto tempo, **1 ora, 24 ore o 7 giorni**, e mette negli appunti un URL
che legge quell'oggetto senza chiavi e senza account, in un browser o con `curl`, finché il
tempo non scade. Sette giorni è il massimo che il servizio concede. Il link è firmato su questa
macchina con la chiave del servizio, e per farlo non viene mandato niente a nessuno. È anche
quello che conviene sapere prima di mandarne uno:

* chi ha il link può leggere l'oggetto finché non scade — trattalo come una password per quel
  solo file, con una data sopra;
* non si può ritirare, se non cancellando l'oggetto o revocando la chiave;
* se le chiavi sono temporanee — un token di sessione da single sign-on o da un ruolo — il
  link smette di funzionare quando smettono loro, qualunque durata sia stata chiesta.

Un servizio senza chiavi non può firmarne uno, e una cartella non ne ha: un link è a un solo
oggetto.

Alcune cose sono la natura dell'object storage, non lacune:

* **Non ci sono cartelle.** `a/b/c.txt` è una chiave, e la `a/` che un pannello mostra è
  ricavata dalle chiavi. `F7` scrive l'oggetto vuoto chiamato `a/b/` che usano tutte le console
  per rendere visibile un prefisso prima che ci sia qualcosa dentro, e la prima chiave vera
  sotto di esso rende quel segnaposto inutile.
* **Una rinomina è una copia e una cancellazione**, che il servizio fa da sé. Non è atomica: un
  errore fra le due lascia entrambe le chiavi, e il programma lo dice invece di nasconderlo.
* **Tempi e permessi non si conservano.** Un oggetto porta l'orario in cui il servizio l'ha
  scritto e nessun altro; l'accesso a un bucket è la sua policy, che non è un insieme di bit di
  permesso. Una copia dentro un bucket non conserva quindi la data di modifica del file, perché
  non c'è dove metterla.
* **Una scrittura è un oggetto.** Non si accoda, non si scrive nel mezzo e non si riprende — e
  non esiste nemmeno un oggetto scritto a metà, che è l'altra faccia della stessa medaglia. Un
  oggetto sopra i cinque gigabyte vuole un caricamento multipart, che qui non c'è ancora; è il
  rifiuto del servizio stesso a dirlo.
* **Un servizio configurato senza credenziali legge e nient'altro.** Le sue righe sono marcate
  in sola lettura, e i tasti che scriverebbero non vengono offerti.

## Le sessioni di FAR, WinSCP o NetBox

Esporta le sessioni dall'altro programma — `regedit` → *Esporta* sulla chiave
`Software\Far\Plugins\FTP\Hosts` di FAR, o su `Software\Martin Prikryl\WinSCP 2\Sessions` di
WinSCP (NetBox tiene le sue sessioni nella stessa forma, sotto la chiave del plugin di FAR), oppure
il `WinSCP.ini` di WinSCP — metti il cursore sul file in un pannello locale e scegli *Comandi →
Importa sessioni…*. Le sessioni si aggiungono a quelle salvate; una già presente resta com'è, e
la lista si apre su quelle aggiunte.

Le cartelle di FAR e i prefissi `ETICHETTA:` diventano gruppi. Una password salvata da FAR finisce
nel file dei segreti se quel file è aperto, e solo lì; altrimenti, e per WinSCP, la password viene
chiesta la prima volta che si apre la sessione.

Su Windows non serve esportare niente: con il cursore su qualcosa che non sia un `.reg` o un
`.ini`, *Importa sessioni…* legge le chiavi di FAR, WinSCP e NetBox direttamente dal registro
di sistema, compresa la cronologia dei comandi di FAR.

Un export dell'intera chiave di FAR (`Software\Far`) porta anche la cronologia dei comandi di
FAR (`SavedHistory`): dopo le sessioni una domanda dice quante righe ci sono e quante sono
nuove, e con *Importa* vanno prima della cronologia di questo programma, dalla più vecchia,
con le date tenute da FAR. Una riga scritta a un prompt può contenere una password, ed è per
questo che lo chiede.

# L'indirizzo di una sessione

`Ctrl+Ins` su una sessione salvata nella lista NetBox copia il suo indirizzo —
`sftp://utente@host:22/cartella` — negli appunti, per un terminale, uno script o un collega: il
*Generate URL* di NetBox. La password non c'è mai. `Ctrl+L` con quell'indirizzo ci si ricollega.
