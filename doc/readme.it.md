# Manuale utente di whatSnap

[whatSnap](https://github.com/aryanchoudharypro/whatSnap) è un client WhatsApp nativo per Windows, pensato per la tastiera e per chi usa uno screen reader. Si collega all'account WhatsApp del tuo telefono, come fanno WhatsApp Web e WhatsApp per Windows. Non usa un browser.

whatSnap è in fase di sviluppo. Le funzioni sono provate con un vero account WhatsApp.

In questa guida i nomi di menu, pulsanti e opzioni sono quelli dell'interfaccia italiana. I tasti sono scritti come sulla tastiera italiana: `Maiusc` per Shift, `Invio`, `Esc`, `Backspace` e `Canc`.

## Avvertenze
whatSnap è un client non ufficiale. Non è realizzato, supportato o approvato da WhatsApp o da Meta, e non è affiliato a loro.

Usare un client di terze parti può violare i Termini di servizio di WhatsApp. WhatsApp potrebbe limitare, sospendere o bloccare un account che lo usa, in qualsiasi momento e senza preavviso. Gli sviluppatori di whatSnap non possono annullare queste decisioni.

Usi whatSnap a tuo rischio. Se non puoi permetterti di perdere il tuo account WhatsApp, non usare whatSnap con quell'account. whatSnap è fornito così com'è, senza alcuna garanzia. I suoi autori e collaboratori non sono responsabili di quello che succede al tuo account, ai tuoi dati o al tuo dispositivo per averlo usato, comprese limitazioni, blocchi e messaggi persi.

## Requisiti di sistema
- Windows 10 o 11, su x64 o arm64. Una versione per Linux è in anteprima, per x64.
- WhatsApp sul telefono. whatSnap è un dispositivo collegato, quindi ti serve un telefono con WhatsApp per collegarlo la prima volta.

## Funzioni principali
- Un'interfaccia nativa, con controlli che funzionano bene con gli screen reader. whatSnap annuncia i cambiamenti mentre avvengono, come i nuovi messaggi, chi sta scrivendo e lo stato della connessione. L'elenco dei messaggi è un controllo personalizzato che usa [AccessKit](https://accesskit.dev). Lo screen reader legge il testo completo di ogni messaggio.
- Chat, gruppi, community, canali, aggiornamenti di stato, messaggi importanti, chat archiviate e cronologia delle chiamate.
- Messaggi, con:
  - Risposte, inoltro, modifica, eliminazione, reazioni e messaggi importanti.
  - Foto, video, file audio, documenti, contatti (apri un contatto che ti hanno inviato per scrivergli o salvarlo), sticker e invio di contenuti visualizzabili una volta. Come in WhatsApp Web, i messaggi visualizzabili una volta che ricevi si possono aprire solo sul telefono.
  - Messaggi vocali, che puoi mettere in pausa mentre registri. whatSnap può togliere il rumore di fondo.
  - Trascrizioni dei messaggi vocali, con un servizio di trascrizione compatibile con OpenAI che configuri tu (disattivate di base). Vedi [Trascrivere i messaggi vocali](#trascrivere-i-messaggi-vocali).
  - Sondaggi, quiz ed eventi. I sondaggi possono chiudersi a un'ora stabilita, nascondere chi ha votato e avere la domanda modificata, quando WhatsApp attiva queste funzioni per il tuo account.
  - Sticker sonori, brani condivisi e i messaggi recenti che un membro condivide con te quando ti aggiunge a un gruppo.
  - Menzioni, anteprime dei link e messaggi effimeri.
  - Risposte di Meta AI. whatSnap le mostra come testo semplice, senza i simboli markdown, e annuncia una risposta quando Meta AI ha finito di scriverla.
- Chiamate vocali e videochiamate, nelle chat singole e nei gruppi:
  - Rispondi o rifiuta una chiamata da qualsiasi programma, con una scorciatoia globale.
  - Condivisione dello schermo. Puoi anche tenere accesa la videocamera mentre condividi lo schermo.
  - Cancellazione dell'eco e riduzione del rumore. Il suono che esce dagli altoparlanti o dalle cuffie, come la voce dell'altra persona o lo screen reader, viene tolto da quello che invia il microfono, insieme al rumore di fondo.
  - Alza la mano, invia reazioni, aggiungi persone, e silenzia o rimuovi persone nelle chiamate di gruppo.
  - Link di chiamata. Crea un link, o entra in una chiamata da un link.
  - Entra in una chiamata di gruppo già in corso.
  - whatSnap si ricollega da solo se la rete cade durante una chiamata.
- Più account WhatsApp in una sola finestra. Ogni account resta connesso e ti avvisa, e passi da uno all'altro con `Ctrl+Maiusc+A`.
- Un visualizzatore degli stati e un lettore video nell'app.
- Emoji, sticker e GIF, compresi il negozio di sticker di WhatsApp, i tuoi sticker preferiti e la ricerca di GIF con le stesse categorie di WhatsApp Web.
- Controllo ortografico nella casella del messaggio, con il correttore di Windows.
- Elenchi di chat e filtri, blocco delle chat, silenzia, fissa, archivia, esporta e segnala.
- Impostazioni che si sincronizzano con WhatsApp Web e WhatsApp per Windows.
- Scorciatoie da tastiera che puoi cambiare.
- Un'icona nell'area di notifica, le notifiche di Windows e un suono per ogni tipo di evento.
- I link `whatsapp://` e le pagine `wa.me` si aprono in whatSnap.
- Invia file a whatSnap da Esplora file o dal menu Condividi di Windows.

## Installazione
Scarica la versione di sviluppo di whatSnap dalla [pagina delle release](https://github.com/aryanchoudharypro/whatSnap/releases). Contiene ogni modifica appena viene fatta.

La release contiene questi file:

- `whatSnap_setup.exe` installa whatSnap. Il programma di installazione può aggiungere un'icona sul desktop e può aggiungere whatSnap al menu Condividi di Windows.
- `whatSnap.zip` è la versione portable. Estraila in una cartella, poi avvia `whatSnap.exe`. Tieni la cartella `backend` accanto a `whatSnap.exe`.
- `whatSnap_setup-arm64.exe` e `whatSnap-arm64.zip` sono gli stessi file per i computer Windows su ARM.
- `whatSnap.AppImage` è l'anteprima per Linux sui computer x64. Funziona sulla maggior parte delle distribuzioni dal 2022 in poi. Salvalo nella tua cartella home, consenti che venga eseguito (nelle proprietà del file, o con `chmod +x whatSnap.AppImage`), poi aprilo.
- `whatSnap.tar.gz` è la stessa cosa sotto forma di cartella. Estrailo in una cartella a parte nella tua cartella home, poi avvia `whatSnap` da lì.

Per un breve periodo c'è stato anche un `whatSnap.rpm`. Non riceve più aggiornamenti: rimuovilo con `sudo dnf remove whatsnap`, poi usa l'AppImage. Il tuo account e le impostazioni restano.

Le videochiamate, la condivisione dello schermo o dell'audio del computer, la riproduzione dei video, il controllo ortografico e la risposta da una notifica non sono ancora disponibili su Linux.

## Aggiornamento
whatSnap controlla se c'è una nuova versione quando si avvia. Se c'è, ti mostra cosa è cambiato e ti chiede se vuoi aggiornare. Se rispondi di sì, whatSnap scarica l'aggiornamento, si chiude, lo installa e si riavvia. Non devi collegare di nuovo il telefono.

Per controllare tu, usa `Guida -> Controlla aggiornamenti...`. Per disattivare il controllo all'avvio, usa la scheda Generali delle impostazioni. Dalla versione 0.2.0, whatSnap si aggiorna sempre all'ultima versione di sviluppo; non c'è un canale stabile da scegliere.

whatSnap installa un aggiornamento solo se la sua firma è corretta. Una copia portable aggiorna i file nella propria cartella, e un'AppImage sostituisce sé stessa. Su Linux, una copia in una cartella in cui non puoi scrivere si aggiorna da dove l'hai installata. Una copia installata avvia il nuovo programma di installazione.

## Flag del server
WhatsApp attiva le nuove funzioni un account alla volta, usando dei flag delle funzioni che il suo server invia a ogni dispositivo collegato. Per vederli, usa `Guida -> Esporta i flag del server...` e scegli dove salvare il file di testo. Il file elenca per primi i flag diversi dai valori predefiniti di WhatsApp Web, così le funzioni che il tuo account ha ricevuto in anticipo si notano subito. Poi vengono i flag che WhatsApp Web non conosce ancora, poi quelli uguali ai valori predefiniti.

whatSnap segue questi flag come fa WhatsApp Web. Quando WhatsApp li attiva per il tuo account, hai:

- Fino a 4 messaggi fissati in una chat invece di 3, e la scelta `Senza scadenza` quando fissi un messaggio.
- `@all` nei gruppi, per menzionare tutti. Scrivi `@` e scegli `Tutti (@all)`. In un gruppo grande solo gli amministratori possono farlo. In un gruppo silenziato, `Silenzia le menzioni @all` nel menu contestuale dell'elenco delle chat fa sì che `@all` non ti avvisi.
- Le etichette dei membri accanto al nome di chi scrive nei gruppi, per esempio `Ana (Organizer)`.
- L'ora di chiusura dei sondaggi e i nomi dei votanti nascosti. Vedi Sondaggi più avanti.
- Sticker sonori. Uno sticker sonoro viene letto come `Sticker sonoro`, e `Riproduci suono` nel suo menu delle azioni riproduce il suono tre volte, come fa WhatsApp.
- Programmazione di foto e video. Vedi Messaggi programmati più avanti.
- Gli aggiornamenti di stato dei canali che segui, nella sezione Stato.
- I temi delle chat. Il tema di una chat impostato in WhatsApp colora i tuoi messaggi e lo sfondo della chat. Gli screen reader leggono la chat come prima.

## Collegare il telefono
La prima volta che avvii whatSnap, ti chiede di collegare il telefono. Ci sono due modi:

- Con il numero di telefono. Scegli il tuo paese (all'inizio è quello impostato in Windows), scrivi il tuo numero di telefono e premi `Continua`. whatSnap mostra un codice di collegamento. Sul telefono, apri WhatsApp, vai in `Dispositivi collegati`, scegli `Collega un dispositivo`, poi scegli `Collega con il numero di telefono` e scrivi il codice.
- Con un codice QR. Premi `Collegati con codice QR`. Sul telefono, apri WhatsApp, vai in `Dispositivi collegati`, scegli `Collega un dispositivo` e inquadra il codice. Il codice cambia da solo ogni tanto. Dopo qualche minuto si ferma, e un pulsante `Ricarica codice QR` te ne dà uno nuovo. `Esc` torna al numero di telefono.

Dopo il collegamento, whatSnap prende dal telefono le tue chat recenti. Può volerci qualche minuto.

Nel frattempo, la barra di stato dice `sincronizzazione dei messaggi meno recenti` e quanto è stato fatto, per esempio `45% completato`, come in WhatsApp Web. Tieni WhatsApp aperto sul telefono finché non ha finito. Se il telefono smette di inviare per due minuti, la barra di stato dice `sincronizzazione in pausa. Apri WhatsApp sul telefono per continuare.` Quando whatSnap si avvia dopo essere rimasto chiuso per un po', la barra di stato mostra `download dei messaggi` con quanta parte di quello che ti sei perso è arrivata.

Per scollegare questo computer, usa `Account -> Disconnetti`. Disconnetti non ha una scorciatoia, così non puoi disconnetterti per sbaglio.

## Più account
Puoi collegare più di un account WhatsApp, per esempio un numero personale e uno di lavoro. Usa `Account -> Account...` (`Ctrl+Maiusc+A`). L'elenco `Account collegati` mostra ogni account con il suo nome e numero, quale è sullo schermo, e quante chat non lette hanno gli altri.

- Per mostrare un altro account, selezionalo e premi `Invio`, oppure premi `Passa a questo`. Il pulsante `Passa a questo` c'è solo quando l'account selezionato non è quello sullo schermo. La finestra si svuota e si riempie di nuovo con le chat di quell'account. Le bozze che non hai inviato restano con il loro account.
- Per aggiungere un account, premi `Aggiungi account...`. whatSnap mostra la finestra di accesso, e colleghi il nuovo telefono come il primo. Se invece chiudi la finestra di accesso, whatSnap torna all'account che stavi usando.
- Per dare a un account un nome tuo, come Lavoro, premi `Rinomina...`. Lascia il nome vuoto per usare il nome WhatsApp dell'account.
- Per scegliere come ti avvisa un account mentre sullo schermo ce n'è un altro, premi `Notifiche...`. Per i messaggi, scegli notifica e suono, solo notifica, solo suono o disattivato. Per le chiamate, scegli di passare all'account e squillare, solo una notifica, o disattivato. Le impostazioni di notifica di ogni chat valgono comunque, e l'account sullo schermo usa sempre le impostazioni normali.
- Per rimuovere un account, premi `Rimuovi...`. whatSnap lo disconnette da WhatsApp, quindi sparisce anche dai dispositivi collegati del telefono, e cancella i suoi messaggi e file multimediali da questo computer. Il telefono conserva le sue chat. Non puoi rimuovere l'unico account; per quello usa `Account -> Disconnetti`.

Ogni account resta connesso finché whatSnap è aperto, non solo quello sullo schermo. Un messaggio per un altro account riproduce il suo suono e mostra una notifica con il nome dell'account tra parentesi dopo il nome della chat, usando le stesse impostazioni di notifica. Se scegli la notifica, whatSnap passa a quell'account e apre la chat. `Segna come letta` nella notifica segna la chat come letta senza cambiare account. Quando un altro account riceve una chiamata, whatSnap passa a quell'account e squilla, così puoi rispondere come al solito. Durante una chiamata o mentre registri un messaggio vocale, whatSnap non cambia account: una notifica ti dice chi sta chiamando e quale account.

Con più di un account, il titolo della finestra inizia con il nome dell'account sullo schermo. Quando gli altri account hanno chat non lette, anche il titolo della finestra e l'icona nell'area di notifica dicono quante sono, per esempio `2 chat non lette in altri account`. Le chat silenziate e archiviate non contano, e nemmeno gli account con le notifiche dei messaggi disattivate.

## Struttura della finestra principale
La finestra principale ha tre parti:

- L'elenco Navigazione principale mostra le sezioni di whatSnap: Chat, Stato, Messaggi importanti, Chat archiviate, Community, Canali e Chiamate.
- L'elenco della sezione attuale, per esempio le tue chat. Sopra ci sono il campo di ricerca (`Cerca o inizia una nuova chat` in Chat), la casella `Filtri` e il pulsante `Nuova chat`.
- La chat aperta. Contiene l'elenco Messaggi e la casella del messaggio.

Usa `Tab` e `Maiusc+Tab` per spostarti tra i controlli. Usa da `Alt+1` ad `Alt+7` per andare a una sezione da qualsiasi punto. Trovi queste scorciatoie nel menu Vai.

In qualsiasi elenco, scrivi velocemente le prime lettere di un nome per raggiungerlo: `a`, `l`, `i` va alla prima riga che inizia con "Ali". Scrivi di nuovo la stessa lettera per andare alla riga successiva che inizia così. Aspetta un secondo per iniziare una nuova ricerca.

Per cambiare l'ordine delle sezioni, seleziona una sezione nell'elenco Navigazione principale e premi `Ctrl+Maiusc+Freccia sinistra` o `Ctrl+Maiusc+Freccia destra`. Il menu Vai segue lo stesso ordine. Le scorciatoie con `Alt` restano legate alle loro sezioni.

## Sezioni

| Sezione | Scorciatoia | Cosa mostra |
|---|---|---|
| Chat | `Alt+1` | Le tue chat e i tuoi gruppi. |
| Chiamate | `Alt+2` | Le tue chiamate recenti. Una sezione `In corso ora` in alto elenca la chiamata in cui sei, premi `Invio` su di essa per riportare in primo piano la finestra della chiamata, e le chiamate di gruppo in cui puoi ancora entrare. |
| Stato | `Alt+3` | Gli aggiornamenti di stato dei tuoi contatti, e i tuoi. |
| Messaggi importanti | `Alt+4` | I messaggi che hai segnato come importanti, in tutte le chat. |
| Chat archiviate | `Alt+5` | Le chat che hai archiviato. |

Una chat archiviata esce dall'archivio quando arriva un nuovo messaggio, a meno che `Mantieni le chat archiviate` non sia attivo nelle impostazioni di WhatsApp sul telefono. whatSnap segue l'impostazione del telefono, come WhatsApp Web.
| Community | `Alt+6` | Le tue community e i loro gruppi. |
| Canali | `Alt+7` | I canali che segui. |

## Chat

### L'elenco delle chat
Ogni chat dell'elenco mostra il nome, il numero di messaggi non letti e l'ultimo messaggio. Un gruppo dice anche quanti dei suoi messaggi non letti ti menzionano, menzionano tutti o rispondono a te, per esempio "3 messaggi non letti, 1 menzione". Quando lasci una chat con del testo che non hai inviato, la chat mostra "Bozza:" e quel testo al posto dell'ultimo messaggio, come in WhatsApp Web, finché non lo invii, lo cancelli o arrivano nuovi messaggi. Premi `Invio` per aprire una chat. Premi il tasto Applicazioni o `Maiusc+F10` per aprire il menu delle azioni di una chat. Il menu ha queste voci, quando valgono per la chat:

- `Info contatto`, oppure `Info canale` per un canale. `Info canale` mostra i dettagli del canale senza aprirlo, così non viene segnato come letto.
- `Fissa chat` o `Rimuovi chat fissata`. Una chat archiviata non ha `Fissa chat`; fissare una chat la toglie dall'archivio, e archiviare una chat la toglie dalle chat fissate, come in WhatsApp Web.
- `Archivia chat` o `Estrai chat dall'archivio`
- `Blocca chat` o `Sblocca chat`
- `Segna come letta` o `Segna come non letta`
- `Aggiungi ai preferiti` o `Rimuovi dai preferiti`
- `Aggiungi a una lista...`
- `Esporta chat...` ed `Esporta solo il testo (Markdown)...`
- `Abbandona il gruppo...`
- `Svuota chat...`
- `Segnala...`
- `Blocca contatto...` o `Sblocca contatto`
- `Elimina chat...`
- `Silenzia notifiche` o `Riattiva notifiche`
- `Impostazioni notifiche...`

### Ricerca e filtri
Scrivi nel campo `Cerca o inizia una nuova chat` per trovare chat, contatti e messaggi. Premi `Ctrl+/` per andare al campo da qualsiasi punto. Come in WhatsApp Web:

- Una chat si trova con il suo nome o il nome del gruppo, il nome WhatsApp o il nome dell'attività della persona, il suo numero di telefono, oppure "Io" per la tua chat personale. Maiuscole e accenti non contano, e quando scrivi più di una parola, ogni parola deve trovarsi nello stesso nome, in qualsiasi ordine. Il testo dei messaggi, l'ultimo messaggio e le bozze non trovano una chat.
- Con il filtro `Tutte le chat`, i risultati hanno fino a tre parti, ognuna con un titolo: `Chat`, comprese le chat archiviate, poi i `Contatti` con cui non hai ancora una chat, poi i `Messaggi` che contengono quello che hai scritto, dal più recente. I messaggi vengono cercati quando smetti di scrivere, se scrivi almeno due lettere o un'emoji. Quando arrivi all'ultimo messaggio trovato, whatSnap ne carica altri. Premi `Invio` su un messaggio per aprire la sua chat su quel messaggio.
- Con un altro filtro, vengono cercate solo le chat di quel filtro, e il campo prende il suo nome, per esempio `Cerca nelle chat non lette`.
- Nel campo, `Invio` apre il primo risultato, e `Freccia giù` alla fine del testo va al primo risultato. `Freccia su` sul primo risultato torna al campo. `Esc` svuota la ricerca, mantiene il filtro e passa all'elenco delle chat. Dopo che hai chiuso una chat aperta da una ricerca, `Esc` sull'elenco delle chat svuota la ricerca e mostra l'elenco completo.

Quando scrivi un numero di telefono che non è tra le tue chat o i tuoi contatti, whatSnap lo chiede a WhatsApp quando smetti di scrivere, come WA Web. Se il numero ha WhatsApp, compare sotto `Non è nei tuoi contatti`, con il nome WhatsApp della persona quando whatSnap lo conosce. Premi `Invio` su di esso per aprire una chat. Altrimenti l'elenco dice che il numero non è su WhatsApp.

Quando non si trova niente, l'elenco dice "Nessuna chat, contatto o messaggio trovato". Quando un filtro non ha chat, l'elenco lo dice, per esempio "Nessuna chat non letta".

La casella `Filtri` mostra solo alcune chat: Tutte le chat, Non lette, Preferiti, Gruppi e le tue liste di chat. Per creare, rinominare o eliminare le liste di chat, usa `Chat -> Gestisci liste...`. Le tue liste di chat si sincronizzano con il telefono.

### Nuove chat e gruppi
- `Ctrl+N` inizia una nuova chat. Puoi scegliere un contatto o scrivere un numero di telefono. Dove WhatsApp ha attivato i nomi utente per il tuo account, puoi anche scrivere `@username`, oppure `@username:key` per chi usa una chiave del nome utente. Se serve una chiave che non hai scritto, premi `Invio` sulla riga e scrivila.
- `Ctrl+Maiusc+N` crea un nuovo gruppo.
- `Chat -> Nuova community...` crea una nuova community.

### Blocco app
Il blocco app blocca tutto whatSnap con una password, come il blocco app di WhatsApp Web. Attivalo in `Impostazioni -> Privacy -> Blocco app` selezionando la casella `Attiva il blocco app`. Una finestra chiede la password due volte, in `Password` e `Conferma password` (da 6 a 128 lettere, numeri e segni di punteggiatura comuni); premi `OK`. `Blocca automaticamente` sceglie quando si blocca da solo (dopo 1 minuto, 15 minuti, 1 ora o 8 ore senza attività). Il tempo senza attività si conta dall'ultimo tasto premuto o dall'ultimo movimento del mouse mentre whatSnap è la finestra attiva, oppure da quando sei passato a un'altra finestra.

`Account -> Blocca app` (`Ctrl+Maiusc+L`) lo blocca subito. Se il blocco app è disattivato, apre invece le Impostazioni su `Attiva il blocco app`. Finché è bloccato, whatSnap è disconnesso da WhatsApp: non arrivano messaggi, chiamate o notifiche, e la finestra mostra solo la schermata di blocco. Scrivi la password e premi `Sblocca`. whatSnap è bloccato anche quando si avvia.

whatSnap conserva le chat di ogni account in un database cifrato. La sua chiave è protetta da Windows per il tuo account utente e, quando il blocco app è attivo, anche dalla tua password. Finché è bloccato, whatSnap non apre nemmeno il database. Quindi, senza la password, l'unico modo per rientrare è disconnettersi: premi `Password dimenticata?` nella schermata di blocco. Questo elimina le tue chat su questo computer e disattiva il blocco app; poi collega di nuovo whatSnap dal telefono. Dopo 10 password errate whatSnap si disconnette allo stesso modo, come fa WhatsApp Web. Per cambiare quando si blocca, scegli un altro tempo in `Blocca automaticamente`; vale subito. Per disattivare il blocco app, deseleziona `Attiva il blocco app` e scrivi la password attuale.

### Chat bloccate
Una chat bloccata non compare nell'elenco delle chat. Quando hai delle chat bloccate, sotto `Nuova chat` compare un pulsante `Chat bloccate`. Premilo e scrivi il tuo codice segreto per mostrarle.

Mentre le chat bloccate sono mostrate, il titolo dice `Chat bloccate` e la casella di ricerca cerca solo tra queste. `Esc` in una chat bloccata aperta torna alle chat bloccate, e `Esc` lì le blocca di nuovo. Sbloccare l'ultima chat bloccata torna all'elenco delle chat. Le chat bloccate non contano nel numero di non letti dell'icona nell'area di notifica finché sono bloccate.

Se hai attivato `Nascondi chat bloccate` in WhatsApp sul telefono, il pulsante `Chat bloccate` resta nascosto. Scrivi il tuo codice segreto nella casella di ricerca dell'elenco delle chat: whatSnap dice `Chat bloccate disponibili.` e il pulsante compare. Premi `Invio` nella casella di ricerca o premi il pulsante per aprirle.

Per far comparire comunque il pulsante, attiva `Mostra sempre il pulsante Chat bloccate, anche quando le chat bloccate sono nascoste sul telefono` nelle Impostazioni, Blocco chat. All'inizio è disattivato, come in WhatsApp Web. Premere il pulsante chiede comunque il tuo codice segreto.

Se inoltri un messaggio o invii file o testo a un contatto la cui chat è bloccata, whatSnap ti chiede prima il codice segreto e invia quando è giusto, come fa WhatsApp sul telefono.

Per bloccare le chat o aprirle su questo computer, sul telefono serve un codice segreto. Impostalo in WhatsApp sul telefono, in `Impostazioni > Privacy > Blocco chat > Codice segreto`.

Nelle Impostazioni, Blocco chat, `Blocca di nuovo le chat dopo un'inattività di` blocca di nuovo le chat bloccate mostrate dopo quel tempo senza che tu prema un tasto. All'inizio è `Mai`.

`Blocca di nuovo le chat quando whatSnap è ridotto a icona o nascosto` le blocca appena riduci a icona whatSnap o lo nascondi nell'area di notifica. All'inizio è disattivato.

`Notifica i messaggi nelle chat bloccate mentre sono bloccate` all'inizio è attivato, e in quel caso un messaggio di una chat bloccata mostra solo "1 nuovo messaggio" senza il nome né il testo. Disattivalo per non avere nessun suono e nessuna notifica dalle chat bloccate finché sono bloccate.

### Notifiche della chat
`Impostazioni notifiche...` nel menu delle azioni di una chat apre una finestra con queste impostazioni:

- `Quando arriva un messaggio`: `Come nelle Impostazioni`, `Notifica e suono`, `Solo notifica, senza suono`, `Solo suono, senza notifica` oppure `Disattivato su questo computer`. Questo cambia solo questo computer, non il telefono.
- `Tono di notifica`: il suono di questa chat. `Predefinito` usa il tono dei messaggi o dei gruppi delle Impostazioni. Puoi anche scegliere da `Avviso 1` ad `Avviso 10`, `File audio personalizzato`, oppure `Nessuno` per nessun suono. Ogni tono suona quando lo scegli. Il tono è condiviso con WhatsApp per Windows e WhatsApp Web sugli altri tuoi computer, nello stesso modo in cui lo condivide WhatsApp. Un file audio personalizzato resta su questo computer.
- `Suoneria`: il suono con cui squillano le chiamate di questa chat. `Predefinito` usa la suoneria delle chiamate o delle chiamate di gruppo delle Impostazioni. Puoi anche scegliere `WhatsApp`, una suoneria di Windows, `File audio personalizzato`, oppure `Nessuno` per uno squillo silenzioso. Questo resta su questo computer.
- Dopo aver scelto `File audio personalizzato`, premi Tab per arrivare al pulsante `Scegli il file ...` e scegli un file audio, per esempio un file MP3 o WAV. Una volta scelto, il pulsante mostra il nome del file.
- `Nascondi il contenuto dei messaggi`: le notifiche di questa chat non mostrano cosa dice il messaggio.

Per una chat archiviata, `Avvisi delle chat archiviate` imposta come la chat ti avvisa dei nuovi messaggi.

## La chat aperta
La chat aperta ha questi controlli, in questo ordine:

- I pulsanti in alto: `Dati della conversazione`, `Cerca nella conversazione`, `Chiamata` e `Videochiamata`. Quando è in corso una chiamata di gruppo, compare anche un pulsante `Partecipa alla chiamata`.
- L'elenco Messaggi.
- I pulsanti del messaggio selezionato, come `Riproduci messaggio vocale`, `Apri`, `Salva con nome` e `Scarica`.
- I link del messaggio selezionato, fino a cinque, uno dopo l'altro. Un link arrivato con un'anteprima legge prima il titolo e la descrizione dell'anteprima, poi il link, per esempio `Video title. Video description. https://youtu.be/... link`. I link del messaggio a cui si risponde sono esclusi. Invio apre un link: i link di WhatsApp in whatSnap e gli altri nel browser. Invio su un messaggio con più link ti fa comunque scegliere quale, e le scelte si leggono allo stesso modo. Se uno di questi controlli ha il focus quando scompare, per esempio quando un messaggio vocale finisce o il messaggio viene eliminato, il focus torna all'elenco Messaggi.
- Il pulsante `Emoji e sticker`.
- La casella del messaggio, chiamata `Scrivi un messaggio a` e il nome della chat (`Scrivi un messaggio al gruppo` e il suo nome per un gruppo), così sai a chi stai scrivendo.
- I pulsanti `Aggiungi allegato`, `Invia messaggio` e `Registra messaggio vocale`.

I pulsanti che hanno una scorciatoia la dicono dopo il nome e il ruolo, come le voci di menu, per esempio `Registra messaggio vocale pulsante Ctrl+Maiusc+R`, e la mostrano nel suggerimento. Il titolo della finestra inizia con il nome della chat aperta.

Quando apri una chat, ti trovi sull'elenco Messaggi. Per iniziare invece dalla casella del messaggio, come WA Web, attiva `Apri le chat nella casella del messaggio invece che nell'elenco dei messaggi` nella scheda Chat delle impostazioni. Una chat aperta da un risultato di ricerca o da un link va comunque a quel messaggio.

Premi `Alt+Maiusc+A` per chiamare la chat aperta, oppure `Alt+Maiusc+V` per una videochiamata. In un gruppo con una chiamata in corso, entrambi ti fanno partecipare. Premi `Alt+M` per andare all'elenco Messaggi. Premi `Alt+E` per andare alla casella del messaggio. Premi di nuovo `Alt+E` per tornare dov'eri. Premi `Alt+T` per sentire lo stato della chat, per esempio online o sta scrivendo. Premi `Alt+L` per attivare o disattivare la lettura ad alta voce dei nuovi messaggi per la chat aperta. Premi `Alt+I` per aprire le informazioni della chat. Premi `Esc` per chiudere la chat.

### L'elenco Messaggi
Il messaggio più recente è in fondo. Quando sali, whatSnap carica i messaggi più vecchi. Le righe con la data tra i messaggi ti dicono quando inizia ogni giorno. Con il mouse, mentre leggi i messaggi più vecchi, il giorno compare in cima all'elenco, e un pulsante rotondo in basso a destra va al messaggio più recente, con il numero dei messaggi nuovi arrivati nel frattempo. Dalla tastiera, `Fine` fa la stessa cosa.

| Tasto | Azione |
|---|---|
| `Freccia su` e `Freccia giù` | Si spostano di un messaggio. |
| `Pag su` e `Pag giù` | Si spostano di una pagina, o del numero di messaggi scelto in `Pag su e Pag giù nell'elenco chat e nell'elenco messaggi si spostano di` nella scheda Chat delle impostazioni. |
| `Inizio` | Va al messaggio più vecchio della chat. |
| `Fine` | Va al messaggio più recente. |
| `Invio` | Riproduce un messaggio vocale. Su una chiamata, richiama o partecipa alla chiamata. Su una scheda contatto, la apre. Su una posizione, la apre in Google Maps. |
| `Spazio` | Riproduce o mette in pausa un messaggio vocale. |
| `Maiusc+Spazio` | Ferma il messaggio vocale in riproduzione o in pausa. |
| `Maiusc+Invio` | Mostra il testo completo del messaggio in una finestra. |
| `Freccia sinistra` | Su una risposta, legge il messaggio a cui risponde. |
| `Freccia sinistra` due volte | Su una risposta, va al messaggio a cui risponde. Quando la risposta cita un messaggio di un'altra chat, per esempio una risposta privata a un messaggio di gruppo, whatSnap apre quella chat sul messaggio citato, come WhatsApp Web. |
| `Freccia destra` | Su un messaggio che ha delle risposte, legge la risposta successiva. |
| `Freccia destra` due volte | Va alla risposta successiva al messaggio selezionato. Dopo essere andato a un messaggio citato con `Freccia sinistra` due volte, questo ti riporta alla risposta. |
| `T` | Dice solo lo stato e l'ora del messaggio, per esempio "Letto, inviato alle 10:42". |
| `R` | Rispondi. |
| `E` | Modifica il tuo messaggio. |
| `S` | Segna o togli come importante. |
| `F` | Inoltra. |
| `V` | Vota in un sondaggio, o rispondi a un evento. |
| `I` | Info messaggio: chi ha ricevuto e letto il tuo messaggio, o i voti di un sondaggio. |
| `P` | Rispondi in privato a un messaggio di un gruppo. |
| `D` | Scarica il file del messaggio. |
| `Ctrl+S` | Salva il file o il messaggio vocale in un file che scegli tu. Se non è ancora scaricato, lo scarica. |
| `Ctrl+R` | Riprova a inviare un tuo messaggio in attesa o non riuscito. |
| `Ctrl+Maiusc+C` | Copia un link del messaggio. Quando ce ne sono diversi, scegline uno. |
| `X` | Trascrivi un messaggio vocale. |
| `Canc` | Elimina. |
| `Alt+Maiusc+R` | Reagisci, o vedi chi ha reagito. |
| Da `Ctrl+1` a `Ctrl+0` | Reagisci con una delle tue 10 reazioni rapide. Premilo di nuovo per togliere la reazione. |
| `Ctrl+C` | Copia il testo o il file del messaggio. |
| `Ctrl+V` | Invia i file che hai copiato, o uno screenshot o un'immagine che hai copiato. |
| `Ctrl+Spazio` | Attiva o disattiva la modalità di selezione. |
| `Tasto Applicazioni` o `Maiusc+F10` | Apre il menu delle azioni del messaggio. |

In qualsiasi punto di una chat aperta, `Alt+Maiusc+1` legge il messaggio più recente, `Alt+Maiusc+2` quello prima, e così via fino ad `Alt+Maiusc+0` per il decimo più recente, senza spostare il cursore nell'elenco dei messaggi. Premi lo stesso tasto due volte velocemente per aprire quel messaggio nella finestra `Visualizza testo del messaggio`. Se i messaggi più recenti non sono caricati perché sei saltato indietro nella chat, premi prima `Fine` nell'elenco dei messaggi.

Se nelle impostazioni è attivo `Scrivere una lettera nell'elenco messaggi inizia un messaggio`, scrivere una lettera, una cifra o un segno di punteggiatura nell'elenco ti porta nella casella del messaggio con quel carattere. I tasti con le lettere dell'elenco richiedono allora `Alt`: `Alt+R` risponde, `Alt+F` inoltra, `Alt+S` segna come importante, `Alt+V` vota, `Alt+X` trascrive e `Alt+J` torna indietro. `Alt+E`, `Alt+I`, `Alt+L` e `Alt+T` restano `Vai al campo messaggio`, `Info chat` e `Leggi ad alta voce i nuovi messaggi`, quindi per modificare, vedere le info di un messaggio, andare avanti o sentire lo stato dall'elenco, assegna a quelle azioni altri tasti in `Scorciatoie da tastiera...`.

Mentre un messaggio vocale è in riproduzione, `Freccia sinistra` e `J` tornano indietro di 5 secondi, e `Freccia destra` e `L` vanno avanti di 5 secondi. Per andare avanti e indietro di un'altra quantità, da 2 secondi a 1 minuto, usa `Vai avanti e indietro nei messaggi vocali di` nella scheda Chat delle impostazioni. Quando è in pausa, questi tasti non gli fanno niente, quindi resta in pausa. Per cambiare la velocità, premi `[` per rallentare o `]` per accelerare, oppure usa il pulsante della velocità. Il suo nome è la velocità attuale, per esempio `1.0x`. Come in WA Web, la velocità che scegli viene mantenuta per tutti i messaggi vocali.

Se riproduci un altro messaggio vocale mentre uno è in riproduzione o in pausa, whatSnap ricorda a che punto era arrivato il primo: quando lo riproduci di nuovo, continua da lì, finché non chiudi whatSnap. Uno che hai ascoltato fino alla fine riparte dall'inizio. Per fermare un messaggio vocale, premi `Maiusc+Spazio`. La volta successiva che lo riproduci, riparte dall'inizio. Quando chiudi la chat o apri un'altra chat, anche il messaggio vocale si ferma.

### Trascrivere i messaggi vocali

whatSnap può trasformare un messaggio vocale in testo, così puoi leggerlo con lo screen reader o il display braille invece di ascoltarlo. Usa un servizio di trascrizione scelto da te: OpenAI, Groq o un tuo server, per esempio un server faster-whisper installato da te. Va bene qualsiasi servizio che offre un endpoint `/audio/transcriptions` compatibile con OpenAI. Non viene scaricato o installato niente in più.

La trascrizione è disattivata finché non la attivi. I messaggi vocali che trascrivi vengono inviati a quel servizio, e non viene inviato niente finché non chiedi una trascrizione. Per configurarla, apri la scheda Chat delle impostazioni, attiva `Trascrivi i messaggi vocali con un servizio di trascrizione online` e compila:

- `Indirizzo del server`: l'indirizzo dell'API del servizio, per esempio `https://api.openai.com/v1` per OpenAI o `https://api.groq.com/openai/v1` per Groq. Per un tuo server, usa il suo indirizzo, per esempio `http://localhost:8000/v1`.
- `Chiave API`: la chiave del tuo account presso il servizio. Lasciala vuota se il tuo server non la richiede. whatSnap conserva la chiave in Gestione credenziali di Windows, quindi non è mai nel file delle impostazioni né in un backup delle impostazioni.
- `Modello`: di base `whisper-1`, che è quello di OpenAI. Groq lo chiama, per esempio, `whisper-large-v3-turbo`, e un tuo server indica i nomi dei suoi modelli nella sua documentazione.
- `Lingua parlata`: un codice di due lettere, per esempio `it` o `en`, se i tuoi messaggi vocali sono sempre in una sola lingua. Lasciala vuota e il servizio rileva la lingua da solo.

Per trascrivere un messaggio vocale, selezionalo e premi `X`, oppure scegli `Trascrivi` nel suo menu delle azioni. whatSnap dice "Trascrizione del messaggio vocale..." e poi legge la trascrizione. La trascrizione viene aggiunta al messaggio nell'elenco, dopo la sua durata, per esempio `Messaggio vocale Durata: 0:12. Trascrizione: Ci vediamo alle otto.` Per leggerla parola per parola o copiarla, premi `Maiusc+Invio`. whatSnap conserva la trascrizione, quindi premendo di nuovo `X` su quel messaggio la rilegge senza chiederla al servizio. Per chiederla di nuovo al servizio, per esempio dopo aver cambiato il modello o la lingua, scegli `Trascrivi di nuovo` nel menu delle azioni. Quando un messaggio viene eliminato, viene eliminata anche la sua trascrizione. I messaggi vocali a visualizzazione singola non si possono trascrivere.

Il menu delle azioni di un messaggio ha queste voci, quando valgono per il messaggio: `Copia`, `Copia link`, `Rispondi`, `Rispondi in privato`, `Inoltra...`, `Modifica`, `Elimina`, `Reagisci...` (oppure `Reagisci / Reazioni...`, o `Reazioni...` quando non puoi reagire), `Segna come importante` o `Togli importante`, `Riprova l'invio`, `Richiedi di nuovo`, `Salva messaggio vocale...`, `Info messaggio`, `Copia tutte le foto`, `Trascrivi` o `Trascrivi di nuovo`, `Copia numero`, `Scrivi al numero`, `Scrivi al contatto`, `Visualizza contatto...`, `Scarica contatto...`, `Apri nelle mappe`, `Riproduci suono`, `Modifica la domanda del sondaggio...` e `Segnala...`. `Copia link` copia un link del messaggio, e chiede quale quando ce ne sono diversi. Quando reagisci, whatSnap dice "Hai reagito con" e l'emoji, oppure "Reazione rimossa". In un gruppo, un sottomenu per il mittente ti permette di scrivergli o chiamarlo. In un canale, un sottomenu ti permette di fissare un post, o vedere chi ha reagito o votato.

### Reazioni
Un messaggio con delle reazioni le legge dopo il suo testo. In un gruppo con 4 o più reazioni, legge quante persone hanno reagito con ogni emoji, per esempio "reazioni: 👍 3 compreso te, ❤️ 2". Altrimenti legge ogni persona, per esempio "Amir ha reagito con 👍". In tutti e due i casi ne legge al massimo 5, poi "e altre 3 reazioni". `Come vengono lette le reazioni nelle chat`, nella scheda Chat delle impostazioni, può usare sempre i numeri, oppure sempre i nomi.

Quando il messaggio selezionato ha delle reazioni, un pulsante `Vedi reazioni` segue l'elenco dei messaggi nell'ordine del Tab. Apre l'elenco di chi ha reagito.

Quando una chat ha dei messaggi fissati, un elenco `Messaggi fissati` si trova subito prima dell'elenco dei messaggi, come la barra dei messaggi fissati in cima a una chat in WA Web. Premi `Maiusc+Tab` nell'elenco dei messaggi per raggiungerlo. Freccia su e Freccia giù si spostano tra i messaggi fissati, dal più vecchio, e `Invio` va a quel messaggio nella chat. Il menu contestuale ha anche `Rimuovi fissato`. L'elenco non c'è quando non è fissato niente.

`Alt+Maiusc+R`, oppure `Reagisci...` nel menu delle azioni, apre la finestra Reazioni. Quando nessuno ha ancora reagito, ha un campo `Cerca emoji` e un elenco `Reazioni` con prima le tue reazioni rapide, poi le emoji che hai usato di recente. Nell'elenco, `Invio` reagisce con l'emoji selezionata, le cifre da `1` a `0` reagiscono con le tue reazioni rapide, e `Canc` toglie la tua reazione. Anche scegliere l'emoji con cui hai già reagito la toglie. Quando qualcuno ha reagito, la finestra ha due schede, `Reagisci` e `Chi ha reagito`; `Ctrl+Tab` passa dall'una all'altra. `Chi ha reagito` elenca ogni persona con la sua emoji e quando ha reagito, e `Filtra per reazione` mostra una sola emoji. Sulla tua riga, `Canc` toglie la tua reazione.

Da `Ctrl+1` a `Ctrl+0` nell'elenco dei messaggi reagiscono con le tue reazioni rapide senza aprire la finestra. Per sceglierle, usa `Personalizza le reazioni rapide (Ctrl+1 - Ctrl+0)...` nella scheda Chat delle impostazioni.

### Posizioni
Una posizione mostra il nome del luogo e l'indirizzo, quando li ha. Premi `Invio` sulla posizione, oppure usa `Apri nelle mappe` nel suo menu delle azioni, per aprirla in Google Maps, come WhatsApp Web. Come in WhatsApp Web, una posizione in tempo reale si può seguire solo sul telefono; whatSnap apre il luogo da cui è partita la condivisione.

### Schede contatto
Quando qualcuno ti manda un contatto, il messaggio legge `Contatto:` e il nome. Premi `Invio` sul messaggio per aprire la finestra `Visualizza contatto`. Un messaggio con più contatti apre un elenco con tutti, con il nome di ogni contatto seguito dalla sua posizione nell'elenco, per esempio `(2 di 3)`.

Un contatto con solo un nome e un numero è una sola riga. Altrimenti l'elenco mostra il nome e il ruolo di lavoro, ogni numero WhatsApp, poi gli indirizzi email, gli indirizzi di casa e di lavoro, gli altri numeri di telefono, il compleanno, il soprannome e gli altri account, come li mostra WhatsApp Web. I pulsanti agiscono sulla voce che selezioni:

- `Scrivi` apre una chat con la persona. Sul nome, usa il suo numero WhatsApp. Se il contatto ne ha più di uno, ti chiede quale.
- `Invia email` apre il tuo programma di posta su un indirizzo email. `Apri in Mappe` apre un indirizzo in Google Maps.
- `Copia` copia il numero, l'indirizzo o il nome selezionato.
- `Salva contatto` apre il modulo del contatto con il nome e il numero già scritti, così puoi salvare la persona nei tuoi contatti. Se è già salvata, il pulsante è `Modifica contatto`. Serve un numero WhatsApp nel contatto.
- `Visualizza attività` c'è per un contatto aziendale. Apre la chat e le informazioni dell'attività.
- `Aggiungi al gruppo` c'è in un gruppo in cui sei amministratore e la persona non è ancora membro. Chiede conferma prima di aggiungerla. Quando WhatsApp attiva questa funzione per il tuo account, poi chiede se mandarle anche i messaggi recenti del gruppo.

Si può scrivere solo ai numeri che il telefono di chi ha mandato il contatto ha segnato come numeri WhatsApp, come in WhatsApp Web. Gli altri numeri sono solo elencati.

Il menu delle azioni di una scheda contatto ha `Scrivi al contatto`, `Visualizza contatto...` e `Scarica contatto...`, che salva il contatto come file `.vcf`. Se whatSnap non riesce a leggere un contatto, ti propone di scaricarlo, così puoi aprirlo con un altro programma.

### Modalità selezione
In modalità selezione, `Spazio` seleziona o deseleziona un messaggio. whatSnap dice "Modalità selezione" quando ci entri e "1 messaggio selezionato", "2 messaggi selezionati" e così via ogni volta che selezioni o deselezioni un messaggio. Una barra mostra quanti messaggi hai selezionato, con i pulsanti `Elimina` e `Annulla`. Per uscire dalla modalità selezione, premi `Ctrl+Spazio` o `Esc`. `Esc` funziona anche sui pulsanti della barra.

Le foto e i video mandati come album appaiono come un'unica voce, e così anche quattro o più foto o video senza didascalia mandati dalla stessa persona uno dopo l'altro, a meno di dieci minuti l'uno dall'altro, come in WhatsApp Web. Un album appare come `Album: 4 foto`, con le reazioni a tutte le sue foto. Premi Invio sull'album, oppure usa `Apri album`, per elencare gli elementi come `Foto 2 di 4`. In quell'elenco, Freccia su e Freccia giù passano da un elemento all'altro, Invio apre l'elemento (o lo scarica), `Salva con nome...` lo salva, ed Esc torna all'elenco dei messaggi.

### Scrivere i messaggi
Scrivi il messaggio nella casella del messaggio. Se `Invio per inviare` è attivo nelle impostazioni, `Invio` invia il messaggio e `Maiusc+Invio` va a capo. Se è disattivato, usa il pulsante `Invia messaggio`. whatSnap non ti rilegge i tuoi messaggi quando li invii.

I nuovi messaggi nella chat aperta vengono letti ad alta voce. Per fermare questa lettura in tutte le chat, disattiva `Leggi ad alta voce i nuovi messaggi nella chat aperta` nella scheda Notifiche delle impostazioni. Per cambiarla in una sola chat, usa le impostazioni delle notifiche di quella chat, oppure premi `Alt+L` nella chat. I messaggi che mandi tu non vengono letti, a meno che tu non attivi `Leggi ad alta voce anche i messaggi che invii`; in quel caso vengono letti appena il messaggio è inviato.

- Per rispondere, premi `R` su un messaggio. La risposta appare sopra la casella del messaggio. Per toglierla, usa `Rimuovi citazione`, oppure premi `Esc`.
- Per rispondere a un messaggio di un gruppo in una chat privata con la persona che l'ha mandato, scegli `Rispondi in privato` dal menu delle azioni del messaggio. whatSnap apre la tua chat con quella persona e inizia una risposta che cita il messaggio del gruppo, come WhatsApp Web. La persona vede la citazione e da quale gruppo arriva. `Rispondi in privato` non è proposto per i tuoi messaggi. Nel gruppo degli annunci di una community, è proposto solo per le persone nei tuoi contatti, a meno che tu non sia amministratore della community.
- Per modificare, premi `E` su un tuo messaggio. Nella casella del messaggio, quando è vuota, `Freccia su` modifica il tuo ultimo messaggio, come WhatsApp sui telefoni e su Windows. Così si può modificare solo il tuo ultimissimo messaggio, e solo finché WhatsApp ti permette ancora di modificarlo. Per disattivare questa funzione, usa `Freccia su nella casella del messaggio vuota modifica il tuo ultimo messaggio` nella scheda Chat delle impostazioni. Per smettere di modificare, premi `Esc`, oppure usa `Annulla modifica`.
- Per menzionare qualcuno in un gruppo, scrivi `@` e le prime lettere del suo nome.
- Quando scrivi un link, whatSnap mostra la sua anteprima sopra la casella del messaggio quando smetti di scrivere, come WA Web. Premi `Maiusc+Tab` nella casella del messaggio per raggiungerla: legge "Anteprima del link:", il titolo e la descrizione, poi "Rimuovi". Premila per inviare il messaggio senza l'anteprima. La casella del messaggio si allarga mentre scrivi, fino a sei righe.
- `Alt+Maiusc+E` apre il pannello delle emoji. `Alt+Maiusc+S` apre gli sticker. La scheda `GIF` della stessa finestra (`Ctrl+Tab` passa da una scheda all'altra) ha le GIF di tendenza, le categorie e una ricerca. `Invio` su una GIF la invia. Quello che cerchi viene mandato a GIPHY o Klipy, come in WhatsApp Web. Nelle schede delle emoji e delle GIF, `Freccia giù` nel campo di ricerca va ai risultati.
- Per trovare un'emoji mentre scrivi, come WA Web, scrivi `:` e almeno due lettere del suo nome, per esempio `:smi`. Puoi scrivere più di una parola, con uno spazio tra l'una e l'altra, per esempio `:white cane`. Sotto la casella del messaggio appare un elenco di massimo 10 emoji. Usa `Freccia su` e `Freccia giù` per scegliere, e `Invio` o `Tab` per inserirla. `Esc` chiude l'elenco.
- Per formattare il testo come WA Web, selezionalo e premi `Ctrl+B` per il grassetto, `Ctrl+I` per il corsivo, `Ctrl+Maiusc+X` per il barrato, oppure `Ctrl+Maiusc+I` per il codice in linea. Premi di nuovo gli stessi tasti per togliere la formattazione. Senza niente di selezionato, i tasti inseriscono i due segni con il cursore in mezzo. whatSnap scrive i segni propri di WhatsApp, come `*bold*` e `_italic_`, che tutti vedono formattati.

### Controllo ortografico
whatSnap usa il controllo ortografico di Windows. Premi `F7` per selezionare la prossima parola sbagliata e sentirne i suggerimenti. Premi il tasto Applicazioni su una parola sbagliata per vedere i suoi suggerimenti, `Aggiungi al dizionario` e `Ignora`. Per sentire quando scrivi una parola sbagliata, attiva `Avvisa quando una parola che scrivi è sbagliata` nelle impostazioni.

### Sostituzione testo con emoji
Quando questa impostazione è attiva, whatSnap trasforma del testo in emoji mentre scrivi, per esempio `:-)` o `(y)`. Premi `Backspace` subito dopo per tornare al testo. Per l'elenco completo, usa `Sostituzione testo con emoji: vedi la Guida...` nella scheda Chat delle impostazioni.

### Inviare file
Premi `Aggiungi allegato`, oppure `Alt+A` come in WA Web, per aprire un menu:

- `Documento`: invia qualsiasi file come documento. Le foto mantengono la qualità piena.
- `Foto e video`
- `Audio`: invia file audio che si ascoltano nella chat.
- `Contatto`
- `Sondaggio`: crea un sondaggio o un quiz.
- `Evento`
- `Sticker`

Prima di inviare, puoi aggiungere una didascalia e altri file. Per inviare una foto o un video che si può aprire una sola volta, seleziona `Visualizza una volta`. Con una sola foto o un solo video, `Programma...` lo invia invece più tardi, quando WhatsApp permette al tuo account di programmare foto e video.

### Sondaggi
`Aggiungi allegato -> Sondaggio` apre la finestra `Crea sondaggio`. Scrivi la domanda e le opzioni, una per riga. `Consenti più risposte` è attivo di base. `Quiz` crea un quiz con una sola risposta giusta. Quando WhatsApp le attiva per il tuo account, compaiono altre due scelte, tranne nei canali e nei quiz:

- `Nascondi i nomi di chi vota`: le persone vedono il numero dei voti ma non chi ha votato.
- `Fine:` smette di accettare voti dopo 1 ora, 8 ore, 24 ore, 3 giorni o 7 giorni. In una chat con i messaggi effimeri, il sondaggio deve finire prima di sparire.

Quando un sondaggio è finito, `V` dice "Questo sondaggio è terminato." I sondaggi che mandano gli altri dicono quando finiscono, e le opzioni che altre persone aggiungono a un sondaggio sono elencate con chi le ha aggiunte. Per 15 minuti dopo che hai mandato un sondaggio, `Modifica la domanda del sondaggio...` nel suo menu delle azioni cambia la domanda per tutti, quando WhatsApp permette al tuo account di modificare i sondaggi.

Puoi anche trascinare file da Esplora file sulla chat aperta, oppure incollarli con `Ctrl+V` nella casella del messaggio o nell'elenco Messaggi. Una schermata (`Stamp` o `Windows+Maiusc+S`) o un'immagine copiata con "Copia immagine" si incolla allo stesso modo, come PNG con il nome della data e dell'ora. Quando copi del testo che arriva insieme a un'immagine di sé stesso, come fa Word, `Ctrl+V` incolla il testo.

### Messaggi vocali

| Tasto | Azione |
|---|---|
| `Ctrl+Maiusc+R` | Inizia a registrare. |
| `Alt+P` | Mette in pausa o riprende la registrazione. |
| `Alt+Maiusc+P` | Mentre la registrazione è in pausa, riproduce o mette in pausa quello che hai registrato finora. |
| `Alt+D` o `Esc` | Scarta la registrazione. |
| `Ctrl+Invio` | Invia il messaggio vocale. |

Puoi usare anche i pulsanti `Registra messaggio vocale`, `Metti in pausa la registrazione`, `Riproduci anteprima`, `Invia messaggio vocale` e `Scarta messaggio vocale`. Se apri un'altra chat mentre registri, la registrazione viene scartata. Seleziona `Visualizza una volta` prima di inviare, per mandarlo come messaggio vocale da ascoltare una volta sola.

### Altre azioni della chat
Il menu Conversazione ha altre azioni per la chat aperta. Mostra solo quelle adatte a quella chat. Quando il focus è sull'elenco delle chat, le scorciatoie di `Silenzia chat`, `Archivia chat`, `Fissa chat`, `Blocca chat` e `Segna come non letta` agiscono sulla chat su cui ti trovi nell'elenco, come in WhatsApp Web:

- `Cerca nella chat` (`Ctrl+Maiusc+F`). `Esc` chiude la ricerca e torna all'elenco Messaggi.
- `Vai alla data...`: chiede una data nella forma anno-mese-giorno, come `2026-03-27`, e va al primo messaggio di quel giorno o successivo. Una data dopo l'ultimo messaggio va al più recente.
- `Messaggi fissati...`, non nelle liste broadcast.
- `Catalogo aziendale...`, solo in una chat con un'attività.
- `Programma messaggio...` (`Ctrl+Maiusc+T`) e `Messaggi programmati...` (`Ctrl+Maiusc+K`), in una chat con una persona o in un gruppo. Vedi Messaggi programmati più sotto.
- `Silenzia chat` (`Ctrl+Maiusc+M`)
- `Archivia chat` (`Ctrl+Maiusc+E`)
- `Fissa chat` (`Ctrl+Maiusc+P`)
- `Blocca chat` (`Ctrl+L`)
- `Segna come non letta` (`Ctrl+Maiusc+U`)
- `Messaggi effimeri...`, non nei canali.
- `Privacy avanzata della chat...`, non nei canali né nelle liste broadcast.
- `Segnala...`, non nei canali né nelle liste broadcast.
- `Blocca o sblocca contatto`, solo in una chat con una persona.
- `Segna come importante` (`Alt+8`)

### Messaggi programmati
Come in WhatsApp Web, puoi scrivere un messaggio adesso e farlo inviare da WhatsApp più tardi. Lo inviano i server di WhatsApp all'ora scelta, anche quando whatSnap o il computer sono spenti. Funziona nelle chat con una persona e nei gruppi.

- `Conversazione -> Programma messaggio...` (`Ctrl+Maiusc+T`) apre la finestra `Programma messaggio`. Il campo `Messaggio` parte con quello che hai scritto nella casella del messaggio. Scegli `Data`, `Ora` e `Minuti`. L'ora da cui parte è quella che propone WhatsApp Web. L'ora deve essere almeno fra 10 minuti e al massimo fra 14 giorni, a meno che WhatsApp non imposti altri limiti per il tuo account. Premi `Programma messaggio`. La casella del messaggio viene svuotata, come dopo un invio, e la chat mostra "Hai programmato un messaggio".
- `Conversazione -> Messaggi programmati...` (`Ctrl+Maiusc+K`) elenca i messaggi programmati della chat, con quando verrà inviato ciascuno. Selezionane uno e usa `Invia ora`, `Elimina` (o il tasto `Canc`) per annullare la programmazione, oppure `Copia testo`. Un messaggio che non è riuscito a partire dice `Non inviato`.
- Una chat può avere in attesa fino a 30 messaggi programmati. Nei gruppi, le persone che entrano dopo che hai programmato un messaggio non lo riceveranno.
- I messaggi che programmano gli altri compaiono nella chat quando WhatsApp li invia.
- Se WhatsApp permette al tuo account di programmare foto e video, allega una foto o un video e premi `Programma...` nella finestra dell'allegato. La didascalia è facoltativa.
- Se WhatsApp non ha attivato la programmazione per il tuo account, whatSnap te lo dice, e nasconde le voci del menu quando WhatsApp dice che la funzione è disattivata.

### Scheda Panoramica
Info contatto (`Alt+I` in una chat con una persona) e Info gruppo si aprono tutte e due su una scheda `Panoramica`, la prima scheda, come la pagina delle informazioni di WhatsApp Web. In un gruppo inizia con i campi `Nome del gruppo` e `Descrizione del gruppo`, un pulsante `Salva nome e descrizione`, e i pulsanti `Cambia foto del gruppo...` e `Rimuovi foto del gruppo...`. Se solo gli amministratori possono modificare le informazioni del gruppo e tu non sei amministratore, i due campi sono di sola lettura e i pulsanti sono nascosti. Poi arriva un breve riepilogo della chat e solo le voci adatte a questa chat:

- `Dettagli contatto...` (solo con una persona): apre una finestra con il nome, il numero di telefono, il testo delle info e i pulsanti `Chiamata vocale`, `Videochiamata`, `Modifica contatto` ed `Elimina contatto`.
- `Blocca questa chat`: un interruttore per bloccare la chat.
- `Chat con restrizioni (modificata sul telefono)`: compare solo quando la chat ha delle restrizioni. Come in WhatsApp Web è sempre disattivata, perché solo il telefono può cambiarla. Finché una chat ha delle restrizioni, i suoi nuovi messaggi restano sul telefono, come in WhatsApp Web: whatSnap non li mostra e non invia nulla alla chat, e al posto della casella del messaggio c'è il pulsante `Per inviare e ricevere nuovi messaggi in questa chat, usa il telefono principale. Ulteriori informazioni`, che apre la pagina di aiuto di WhatsApp.
- `Impostazioni notifiche...`, `Messaggi effimeri...` (non nei canali) e `Privacy avanzata della chat...` (non nei canali né nelle liste broadcast).
- `Messaggi importanti`: va all'elenco Messaggi importanti.
- `Esporta chat...`, `Svuota chat...`, `Blocca contatto...` o `Sblocca contatto` (solo con una persona), `Segnala...` ed `Elimina chat...`.

I temi delle chat non ci sono ancora in whatSnap.

### Info gruppo
Premi `Alt+I` in un gruppo per aprire le sue informazioni. La scheda Membri ha una casella di ricerca, l'elenco dei membri, e i pulsanti `Aggiungi membro`, `Link di invito...` e `Richieste di partecipazione...` quando sei amministratore, poi `Vedi le modifiche ai membri` per tutti. Quest'ultimo elenca, dal più recente, chi è entrato, uscito, è stato aggiunto o è stato rimosso. Premi `Invio`, il tasto Applicazioni o `Maiusc+F10` su un membro per aprire il suo menu. Come in WhatsApp Web, il menu mostra solo le voci adatte a quel membro:

- `Scrivi` e il nome del membro, per aprire la tua chat con lui.
- `Info contatto`, per vedere le sue informazioni, chiamarlo o salvarlo.
- `Aggiungi ai contatti`, quando non è nei tuoi contatti.
- `Nomina amministratore del gruppo`, quando tu sei amministratore e lui no. whatSnap chiede prima conferma.
- `Rimuovi`, quando sei amministratore. Chi ha creato il gruppo non può essere rimosso. whatSnap chiede prima conferma.
- `Rimuovi come amministratore`, quando tu sei amministratore e lo è anche lui, ma non è chi ha creato il gruppo.
- `Verifica codice di sicurezza`, per tutti tranne te. Mostra i 60 numeri da confrontare con i numeri sul suo telefono, e un codice QR che il suo telefono può inquadrare. `Copia codice` copia i numeri.
- `Invia cronologia messaggi`, per chi è entrato negli ultimi 30 giorni e non l'ha ancora ricevuta, quando sei amministratore o il gruppo permette a tutti i membri di condividere la cronologia. Gli manda fino a 100 messaggi dei 30 giorni prima del suo ingresso. whatSnap chiede prima conferma e ti dice quanti messaggi riceverà.
- `Modifica etichetta del membro`, sul tuo nome. Va alla casella `La tua etichetta in questo gruppo`.

## Chiamate
Per chiamare, apri una chat e usa `Chiama` o `Videochiamata`. Puoi chiamare anche dalla sezione Chiamate, oppure premere `Invio` su una chiamata nell'elenco dei messaggi.

Quando chiami qualcuno, la finestra della chiamata mostra il nome della persona che chiami e il suo numero di telefono, se whatSnap lo conosce. Sotto mostra come sta andando la chiamata, come fa WhatsApp: `Chiamata in corso...` finché il suo telefono non riceve la chiamata, poi `Squilla...`, e `Connessione in corso...` quando risponde.

Quando arriva una chiamata, si apre la finestra della chiamata e whatSnap fa sentire la suoneria. Premi `Alt+Maiusc+Y` per rispondere, o `Alt+Maiusc+N` per rifiutare. Queste due scorciatoie funzionano da tutti i programmi, ma solo mentre una chiamata squilla. Se un altro programma ne usa una, whatSnap te lo dice. `Ignora` (o `Esc`) chiude la finestra della chiamata e zittisce la suoneria, ma la chiamata continua a squillare: una barra in cima alla finestra principale offre allora `Apri finestra della chiamata`, `Rispondi` e `Rifiuta`. Quando una chiamata finisce, la finestra della chiamata resta aperta con `Richiama` e `Chiudi`. La finestra della chiamata funziona anche mentre è aperta una finestra come Info contatto o Impostazioni, quindi puoi rispondere, rifiutare o chiudere una chiamata senza prima chiudere quella finestra.

Se qualcuno ti chiama mentre sei già in chiamata, la chiamata non viene rifiutata: whatSnap dice chi sta chiamando e fa sentire il tono di chiamata in attesa (due bip brevi). Il focus resta dov'era. Il riquadro con le informazioni della chiamata aggiunge la chiamata in attesa sotto quella in corso, con il nome e il numero di chi chiama. La finestra della chiamata mostra allora `Chiudi la chiamata e rispondi`, `Rifiuta la chiamata in attesa`, `Silenzia la chiamata in attesa` (ferma il tono, ma per chi chiama continua a squillare) e `Silenzia (nome) fino alla fine di questa chiamata` (tiene in silenzio anche le altre chiamate di quella persona finché non finisce la chiamata in corso). `Alt+Maiusc+Y` e `Alt+Maiusc+N` rispondono alla chiamata in attesa o la rifiutano. Se la chiamata in corso finisce prima, quella in attesa squilla come una chiamata normale. Se chi chiama rinuncia, whatSnap ti dice che l'hai persa. Le chiamate in attesa silenziate, rifiutate e perse restano nella scheda Chiamate. Una chiamata silenziata viene comunque annunciata, in modo più discreto, e mostra comunque i suoi pulsanti. Può restare in attesa una sola chiamata; un terzo che chiama sente che sei occupato. Le impostazioni delle chiamate in attesa sono nella scheda Notifiche.

La finestra della chiamata ha questi pulsanti:

- `Disattiva microfono`
- `Accendi fotocamera`
- `Condividi schermo`
- `Impostazioni dispositivi`
- `Aggiungi partecipante`
- `Alza la mano`
- `Reagisci...`
- `Termina chiamata`

Nella finestra della chiamata, `Ctrl+Maiusc+V` accende o spegne la fotocamera, `Ctrl+Maiusc+S` avvia o ferma la condivisione dello schermo, `Ctrl+Maiusc+M` disattiva o riattiva il microfono, e `Ctrl+Maiusc+D` apre o chiude le impostazioni dei dispositivi. In una chiamata con un'azienda che ha un menu telefonico, se scrivi una cifra, `*` o `#` nella finestra della chiamata, quel tasto viene premuto nel menu. In Impostazioni, Ingresso e uscita, `Disattiva il microfono in partenza quando avvii o partecipi a una chiamata` fa partire ogni chiamata con il microfono disattivato, `Disattiva tutta l'elaborazione del suono nelle chiamate` invia il tuo microfono esattamente com'è e fa sentire l'altra persona senza miglioramenti (ha effetto subito, anche durante una chiamata, e Annulla o Esc lo annullano), `Invia in stereo nelle chiamate (sperimentale)` invia separati il canale sinistro e il destro mentre condividi l'audio dello schermo, oppure da un microfono stereo mentre tutta l'elaborazione del suono è disattivata (solo gli altri utenti di whatSnap lo sentono in stereo; le app di WhatsApp lo riproducono in mono), e `Mostra i contatti frequenti nella scheda Chiamate` nasconde o mostra quell'elenco. Quando condividi lo schermo con il suo audio, l'audio viene abbassato mentre parli, come fa WhatsApp, così la tua voce si sente sopra. Nella finestra principale e nella finestra della chiamata, `Ctrl+M` disattiva o riattiva il microfono, e `Ctrl+W` termina la chiamata.

In una chiamata di gruppo, l'elenco Persone mostra chi è nella chiamata e dice quando qualcuno ha il microfono disattivato. Come in WhatsApp, chiunque sia in una chiamata di gruppo può usare `Silenzia` per silenziare la persona selezionata; il pulsante è disattivato quando quella persona è già silenziata. `Rimuovi` compare solo in una chiamata da un link di chiamata che hai creato tu o di cui sei amministratore. Quando selezioni qualcuno che non è nella chiamata, per esempio perché l'ha persa o rifiutata, `Fai squillare` lo chiama di nuovo. Mentre qualcuno sta ancora squillando, lo stesso pulsante dice `Smetti di far squillare` e smette di farlo squillare. In una chiamata da un link di chiamata che hai creato tu, `Approva i nuovi partecipanti` fa aspettare le persone finché non le fai entrare. Usa `Fai entrare` e `Non fare entrare` per ognuna. Nella finestra della chiamata puoi anche scegliere microfono, altoparlante e fotocamera.

### Eliminare le chiamate
Nella sezione Chiamate, seleziona una chiamata sotto Chiamate recenti e premi `Canc`, oppure apri il suo menu contestuale e scegli `Elimina chiamata`. Per eliminare tutte le chiamate, scegli `Cancella registro chiamate...` nello stesso menu. whatSnap elimina una chiamata nello stesso modo di WhatsApp Web, quindi la chiamata viene eliminata anche sugli altri dispositivi collegati.

### Link di chiamata
- `Chiamata -> Crea link di chiamata...` crea un link che chiunque può usare per partecipare a una chiamata. Nella finestra Link di chiamata, `Approva i nuovi partecipanti` fa aspettare le persone finché non le fai entrare, come in WhatsApp Web.
- `Chiamata -> Partecipa da link di chiamata...` ti fa entrare in una chiamata da un link.
- Come in WhatsApp Web, ricevi una notifica quando qualcuno entra in una chiamata dal tuo link, o aspetta che tu lo faccia entrare.

## Stato
La sezione Stato mostra gli aggiornamenti di stato dei tuoi contatti, una riga per ogni persona, come in WhatsApp Web. I tuoi aggiornamenti sono per primi, come `Il mio stato`. Poi vengono le intestazioni `Recenti` (persone con aggiornamenti che non hai ancora visto), `Visualizzato` e `Silenziata`. Una riga dice quanti aggiornamenti ha pubblicato la persona, quanti sono nuovi e l'ora del più recente. Una persona con un solo aggiornamento mostra quell'aggiornamento, come prima.

Premi `Invio` su una riga per aprire il visualizzatore degli stati. Il visualizzatore parte dal primo aggiornamento di quella persona che non hai visto, e riproduce gli aggiornamenti uno dopo l'altro. Dopo l'ultimo aggiornamento di una persona, continua con la persona successiva nella stessa parte dell'elenco. `Il mio stato` riproduce solo i tuoi aggiornamenti.

| Tasto | Azione |
|---|---|
| `Freccia sinistra` | Va all'aggiornamento precedente. |
| `Freccia destra` | Va all'aggiornamento successivo. |
| `Spazio` | Mette in pausa o riprende. |
| `H` | Mette Mi piace all'aggiornamento con un cuore, o toglie il tuo Mi piace. `Alt+L` fa la stessa cosa. |
| `Esc` | Chiude il visualizzatore. |

Nel visualizzatore puoi mettere Mi piace, rispondere, reagire, aprire la chat e silenziare la persona. `Mi piace` invia un cuore verde che vede solo la persona che ha pubblicato l'aggiornamento, come il pulsante Mi piace di WhatsApp Web. Le altre emoji inviano una risposta nella chat della persona. Per i tuoi aggiornamenti, puoi vedere chi li ha visualizzati ed eliminarli. Il menu contestuale di una riga ha le stesse azioni. Su `Il mio stato`, se hai più di un aggiornamento, `Visto da...` ed `Elimina...` ti chiedono quale aggiornamento intendi.

Quando WhatsApp attiva lo stato dei canali per il tuo account, gli aggiornamenti di stato dei canali che segui vengono dopo le persone, una riga per ogni canale, con `(canale)` dopo il nome. Mostrano il loro testo e le didascalie.

Per pubblicare uno stato, usa `Pubblica aggiornamento di stato...` e scegli testo, foto o video, oppure voce, oppure usa `Pubblica foto/video nello stato...`. Uno stato vocale si registra in una finestra apposita: premi `Registra`, parla per un massimo di 30 secondi, premi `Ferma`, scegli un colore di sfondo se vuoi, poi `Pubblica stato` (o `Ctrl+Invio`). WhatsApp Web non può pubblicare stati vocali, quindi whatSnap li invia come fa il telefono.

## Canali e Community
- La sezione Canali mostra i canali che segui. Usa `Trova canali...` per cercare canali, e `Crea canale...` per crearne uno tuo.
- La sezione Community mostra le tue community. Apri le informazioni di una community per vederne i gruppi ed entrarci.

## Lettore video
I video e il visualizzatore degli stati usano il lettore video di whatSnap. Nel lettore funzionano questi tasti:

| Tasto | Azione |
|---|---|
| `K` o `Spazio` | Riproduce o mette in pausa. |
| `J` | Torna indietro di 10 secondi. |
| `L` | Va avanti di 10 secondi. |
| `M` | Disattiva o riattiva l'audio. |
| `T` | Annuncia il tempo attuale. |

Sul cursore Posizione, le frecce spostano di 5 secondi, `Pag su` e `Pag giù` spostano di 30 secondi, e `Inizio` e `Fine` vanno all'inizio o alla fine. Sul cursore Volume, le frecce cambiano il volume del 10%.

## Connessione
whatSnap ti avvisa quando perde la connessione a WhatsApp, e quando si riconnette. Per provare a connetterti subito, premi `F5` (`Account -> Riconnetti ora`).

## Visibilità della finestra e area di notifica
- Quando `Mostra un'icona nell'area di notifica` è attivo, chiudendo la finestra whatSnap si nasconde nell'area di notifica. whatSnap continua a ricevere messaggi e chiamate.
- L'icona nell'area di notifica ti dice il numero di messaggi non letti. Il suo menu ha due voci:
  - `Apri whatSnap`
  - `Esci`
- Può essere aperta una sola copia di whatSnap. Se lo avvii di nuovo, la copia già aperta passa in primo piano.

## Impostazioni
Per aprire le impostazioni, premi `Ctrl+,` (`Account -> Impostazioni...`). Alcune impostazioni si sincronizzano con WhatsApp sul telefono e con gli altri dispositivi collegati. Non puoi cambiarle finché whatSnap non le riceve da WhatsApp.

Le Impostazioni hanno nove schede: Generali, Account e profilo, Privacy, Chat, Notifiche, Personalizzazione, Accessibilità, Ingresso e uscita, e Spazio e media. Ogni scheda raggruppa le sue impostazioni sotto brevi titoli.

### Scheda Generali
- `Avvia whatSnap all'avvio di Windows`: whatSnap si avvia in background senza aprire la sua finestra. Si collega, sincronizza e avvisa come sempre; aprilo dall'icona nell'area di notifica o avviando di nuovo whatSnap.
- `Mostra un'icona nell'area di notifica; chiudendo, il programma si riduce lì`
- `Avvia ingrandito`
- `Controlla gli aggiornamenti all'avvio di whatSnap`
- `Registro dettagliato del backend, per risolvere problemi di connessione`: la modifica ha effetto al prossimo avvio di whatSnap.
- `Scorciatoie da tastiera...`
- `Aggiungi whatSnap al menu Condividi di Windows...`
- `Backup delle impostazioni...`, `Ripristina impostazioni...` e `Ripristina tutte le impostazioni predefinite...`

### Scheda Account e profilo
- `Cambia foto profilo...` e `Rimuovi foto profilo...`
- `Nome visualizzato`
- `Info`, con `Cancella le info dopo`.
- `Numero di telefono`
- `Nome utente`: compare quando WhatsApp attiva i nomi utente per il tuo account. `Crea nome utente...` o `Cambia nome utente...` controlla ogni nome mentre lo scrivi e ti dice se è libero. `Elimina nome utente...` lo rimuove. `Aggiungi chiave del nome utente...`, `Cambia chiave del nome utente...` e `Rimuovi chiave del nome utente...` impostano la chiave che serve a chi non ha il tuo numero per scriverti tramite il nome utente. Un nome utente riservato, o legato a un account collegato, si può cambiare solo dal telefono. Chi non ha salvato il tuo numero vede il tuo nome utente al posto del numero, e allo stesso modo i nomi utente dei contatti compaiono nelle chat, nelle info del contatto e negli elenchi dei membri dei gruppi.
- `Mostra notifiche di sicurezza`: avvisa in chat quando cambia il codice di sicurezza di un contatto.
- `Account collegati`: i tuoi account, con `Passa a questo`, `Aggiungi account...`, `Rinomina...`, `Notifiche...` e `Rimuovi...`. Vedi [Più account](#più-account).
- `Disconnetti l'account attivo...`: disconnette da WhatsApp su questo computer l'account sullo schermo, come `Account -> Disconnetti`. Prima chiede conferma.

### Scheda Privacy
- `Timer predefinito dei messaggi per le nuove chat`
- `Chi può vedere il mio ultimo accesso`
- `Chi può vedere quando sono online`
- `Chi può vedere la mia foto profilo`
- `Chi può vedere le mie info`
- `Conferme di lettura`: se è disattivata, non invii né ricevi conferme di lettura. Nei gruppi le conferme di lettura vengono sempre inviate.
- `Scegli chi può vedere i miei aggiornamenti di stato...`
- `Chi può aggiungermi ai gruppi`
- `Silenzia chiamate da sconosciuti`
- `Proteggi l'indirizzo IP nelle chiamate`: le chiamate passano sempre dai server di WhatsApp, così l'altra persona non può vedere il tuo indirizzo IP. È lo stesso interruttore del telefono e di WhatsApp Web.
- Blocco chat: `Blocca di nuovo le chat dopo un'inattività di`, `Blocca di nuovo le chat quando whatSnap è ridotto a icona o nascosto`, `Notifica i messaggi nelle chat bloccate mentre sono bloccate` e `Mostra sempre il pulsante Chat bloccate, anche quando le chat bloccate sono nascoste sul telefono`.
- `Disattiva le anteprime dei link`: i link che invii partono senza anteprima, su tutti i tuoi dispositivi.
- `Gestisci contatti bloccati...`: lo stesso elenco di `Contatti bloccati...` nel menu. Si apre sopra le impostazioni.

Le scelte per le impostazioni "Chi può" sono Tutti, I miei contatti, I miei contatti tranne... e Nessuno. Quando scegli I miei contatti tranne..., usa il pulsante sotto per scegliere i contatti.

### Scheda Chat
- `Invio per inviare`
- `Nascondi i numeri di telefono nei gruppi`: quando qualcuno in un gruppo non ha un nome salvato né un nome profilo di WhatsApp, whatSnap dice `Membro sconosciuto` invece di leggere il suo numero di telefono. Valgono così anche i messaggi, le risposte, l'elenco chat e le notifiche. È disattivata di base. Chi ha un nome profilo mostra sempre quel nome.
- `Scrivere una lettera nell'elenco messaggi inizia un messaggio`: i tasti a lettera dell'elenco Messaggi richiedono allora `Alt`.
- `Mantieni la mia posizione nell'elenco messaggi invece di saltare al messaggio più recente`: quando invii o elimini un messaggio, l'elenco resta dov'eri. Quando esci da una chat e la riapri, whatSnap torna al messaggio su cui eri, a meno che non fossi sul messaggio più recente o che da allora siano arrivati messaggi nuovi: in quel caso ti porta comunque al primo non letto. Le posizioni vengono ricordate finché whatSnap non si chiude.
- `Pag su e Pag giù nell'elenco chat e nell'elenco messaggi si spostano di`: una schermata (il valore predefinito), oppure 5, 10, 20 o 50 elementi.
- `Apri le chat nella casella del messaggio invece che nell'elenco dei messaggi`: disattivata di base.
- `Freccia su nella casella del messaggio vuota modifica il tuo ultimo messaggio`: attivata di base.
- `Sostituisci il testo con le emoji mentre scrivi`, e `Sostituzione testo con emoji: vedi la Guida...` per l'elenco completo.
- `Premi Ctrl+1 - Ctrl+0 su un messaggio per reagire con le tue reazioni rapide`: attivata di base.
- `Mostra un pulsante Vedi reazioni dopo i messaggi, raggiungibile con Tab`: attivata di base.
- `Annuncia le reazioni in arrivo nella chat aperta`: attivata di base.
- `Come vengono lette le reazioni nelle chat`: conteggi nei gruppi con 4 o più reazioni (il valore predefinito), sempre conteggi, oppure sempre ogni persona.
- `Personalizza le reazioni rapide (Ctrl+1 - Ctrl+0)...`: scegli l'emoji per ogni tasto.
- `Riproduci automaticamente il messaggio vocale successivo`
- `Mostra il pulsante Riproduci messaggio vocale dopo i messaggi`: attivata di base. Se disattivata, `Tab` dall'elenco Messaggi lo salta, e `Invio` su un messaggio vocale lo riproduce comunque. Solo questo pulsante viene nascosto; i pulsanti come `Scarica` restano.
- `Velocità di riproduzione predefinita`
- `Vai avanti e indietro nei messaggi vocali di`: da 2 secondi a 1 minuto. 5 secondi di base.
- `Trascrivi i messaggi vocali con un servizio di trascrizione online`, con `Indirizzo del server`, `Chiave API`, `Modello` e `Lingua parlata`. Disattivata di base. Vedi [Trascrivere i messaggi vocali](#trascrivere-i-messaggi-vocali).
- `Controlla l'ortografia nel campo del messaggio`
- `Avvisa quando una parola che scrivi è sbagliata`
- `Riproduci automaticamente l'aggiornamento di stato successivo`
- Nuova chat e contatti: `Nascondi i numeri dei contatti salvati`, `In Nuova chat, mostra le info (stato) del contatto`, `Mentre scrivi, controlla da solo su WhatsApp i numeri non salvati` e `In Nuova chat, metti prima le chat recenti`.

### Scheda Notifiche
- `Notifiche dei messaggi`
- `Mostra anteprima`: mostra il testo del messaggio nelle notifiche.
- `Notifiche delle reazioni`
- `Suoni in arrivo`
- `Tono di notifica dei messaggi`: `Predefinito`, da `Avviso 1` ad `Avviso 10`, oppure `File audio personalizzato`. Ogni tono suona quando lo scegli. Per un file personalizzato, premi Tab fino al pulsante `Scegli il file del tono dei messaggi` che viene dopo. Un tono personalizzato suona per al massimo 10 secondi e non viene condiviso con gli altri tuoi computer.
- `Suoni in uscita`
- `Notifiche dei gruppi`
- `Suoni dei gruppi`
- `Tono di notifica dei gruppi`
- `Notifiche delle chiamate`
- `Suoni delle chiamate in arrivo`: riproduce la suoneria per le chiamate in arrivo.
- `Suoneria delle chiamate` e `Suoneria delle chiamate di gruppo`: `WhatsApp`, le suonerie incluse in Windows (da `Windows Ring 1` a `10` e da `Windows Alarm 1` a `10`), oppure `File audio personalizzato`, con un pulsante `Scegli il file ...` dopo ciascuna. La suoneria si ripete finché non rispondi o la chiamata si interrompe. Quando ne scegli una, ne senti un breve pezzo.
- `Notifiche delle chiamate in attesa`: mostra una notifica quando qualcuno ti chiama mentre sei in chiamata.
- `Suono delle chiamate in attesa`: riproduci il tono di chiamata in attesa.
- `Silenzia le chiamate ripetute`: quando qualcuno di cui hai rifiutato o perso la chiamata in attesa richiama durante la stessa chiamata, non riprodurre il tono e non mostrare notifiche. Attivata di base.
- `Nessun suono dei messaggi quando sono attivi il Non disturbare di Windows, un gioco a schermo intero o una presentazione`

Come ti avvisano gli account che non sono sullo schermo si imposta per ciascun account nella finestra Account.

### Scheda Personalizzazione
- `Scegli il tema`: Predefinita di sistema, Chiaro o Scuro. Predefinita di sistema segue la modalità chiara o scura di Windows. Quando il Contrasto elevato di Windows è attivo, whatSnap usa i suoi colori. Se attivi o disattivi il Contrasto elevato mentre whatSnap è aperto, ti propone di riavviarsi perché i colori si adeguino.
- `Scegli la lingua`
- `Formato dell'ora`
- `Mostra i contatti frequenti nella scheda Chiamate`
- `Mostra un pulsante per scrivere a Meta AI in Nuova chat`
- `Modello del titolo della finestra` e `Modello dell'elenco chat`. Vedi Modelli più sotto.
- `Ripristina i modelli predefiniti`

#### Modelli
I modelli stabiliscono cosa dicono il titolo della finestra e ogni riga dell'elenco chat, e in che ordine. Usano la sintassi di [Jinja2](https://jinja.palletsprojects.com/en/stable/templates/), come quelli di Fedra.

- Modifica i campi `Modello del titolo della finestra` e `Modello dell'elenco chat`.
- Per riportarli entrambi a quelli incorporati, scegli `Ripristina i modelli predefiniti`.

whatSnap elabora il modello dell'elenco chat per ogni chat ogni volta che l'elenco cambia, e il modello del titolo della finestra ogni volta che il titolo cambia. Se un modello ha un errore di sintassi, `OK` ti dice qual è e lascia aperte le Impostazioni. Se svuoti un campo, viene usato il modello incorporato.

##### Variabili disponibili

| Variabile | Valore |
|---|---|
| `{{ name }}` | Nome della chat. Solo nel modello dell'elenco chat. |
| `{{ tags }}` | Etichette della chat, per esempio `[Fissato] [Silenziata]`, oppure vuoto. Solo nel modello dell'elenco chat. |
| `{{ unread }}` | Per esempio `2 messaggi non letti, 1 menzione`, oppure vuoto. Solo nel modello dell'elenco chat. |
| `{{ time }}` | Ora dell'ultimo messaggio, per esempio `10:02` o `Ieri`, oppure vuoto. Solo nel modello dell'elenco chat. |
| `{{ message }}` | L'ultimo messaggio, con `Tu:` o il nome del mittente in un gruppo, oppure la tua bozza come `Bozza:` seguito dal suo testo, oppure vuoto. Solo nel modello dell'elenco chat. |
| `{{ app }}` | Nome del programma, `whatSnap`. Solo nel modello del titolo della finestra. |
| `{{ chat }}` | Nome della chat aperta, oppure vuoto. Solo nel modello del titolo della finestra. |
| `{{ account }}` | Nome dell'account sullo schermo quando ne usi più di uno, oppure vuoto. Solo nel modello del titolo della finestra. |
| `{{ unread_elsewhere }}` | Per esempio `3 chat non lette in altri account`, oppure vuoto. Solo nel modello del titolo della finestra. |

##### Condizioni

Per mostrare un testo solo quando una variabile non è vuota, usa un blocco `{% if %}`:

```
{% if unread %}, {{ unread }}{% endif %}
```

##### Modelli incorporati

Elenco chat:

```
{{ name }}{% if tags %} {{ tags }}{% endif %}{% if unread %} | {{ unread }}{% endif %}{% if time %} | {{ time }}{% endif %}{% if message %} | {{ message }}{% endif %}
```

Titolo della finestra:

```
{% if chat %}{{ chat }} - {% endif %}{% if account %}{{ account }} - {% endif %}{{ app }}{% if unread_elsewhere %} - {{ unread_elsewhere }}{% endif %}
```

##### Esempi

Il nome della chat, poi l'ultimo messaggio, poi l'ora:

```
{{ name }}{% if message %}, {{ message }}{% endif %}{% if time %}, {{ time }}{% endif %}{% if unread %}, {{ unread }}{% endif %}
```

Un titolo della finestra senza la chat aperta:

```
{% if account %}{{ account }} - {% endif %}{{ app }}{% if unread_elsewhere %} - {{ unread_elsewhere }}{% endif %}
```

### Scheda Accessibilità
- `Leggi i messaggi nella chat aperta`: ogni chat può cambiarlo nelle sue impostazioni di notifica, oppure con `Alt+L`.
- `Annuncia quando qualcuno sta scrivendo`
- `Annuncia quando qualcuno sta registrando un messaggio vocale`

### Scheda Ingresso e uscita
- `Microfono (chiamate e note vocali)`
- `Pulisci i messaggi vocali`: toglie il rumore di fondo e uniforma il volume, come fa WhatsApp Web.
- `Invia i messaggi vocali in stereo`: mantiene stereo la registrazione di un microfono stereo. Disattivata di base, perché gli iPhone potrebbero non riprodurre i messaggi vocali stereo.
- `Fotocamera (videochiamate)`
- `Altoparlante per avvisi e messaggi vocali`: usato per i suoni delle notifiche, i toni dei messaggi e i messaggi vocali.
- `Altoparlante per le chiamate`, con `Prova altoparlante delle chiamate`.
- `Disattiva il microfono in partenza quando avvii o partecipi a una chiamata`
- `Disattiva tutta l'elaborazione del suono nelle chiamate`
- `Invia in stereo nelle chiamate (sperimentale)`
- `Sperimentale: tieni accesa la fotocamera mentre condividi lo schermo`: la modifica ha effetto dalla prossima chiamata.

### Scheda Spazio e media
- `Scarica automaticamente le foto`
- `Scarica automaticamente l'audio`
- `Scarica automaticamente i video`
- `Scarica automaticamente i documenti`
- I messaggi vocali si scaricano sempre. Gli altri media si scaricano automaticamente solo dai contatti e dalle chat in cui hai scritto.
- `Qualità di download per foto e video inviati in HD`: Qualità standard o Qualità HD. Si può inviare una foto o un video in HD; con Qualità HD, whatSnap scarica la copia in HD invece di quella standard.
- `Qualità di caricamento dei media`: Qualità standard o Qualità HD.
- `Apri la cartella dei media salvati...` e `Svuota i media salvati...`

## Scorciatoie da tastiera
Puoi cambiare le scorciatoie delle tabelle qui sotto con `Scorciatoie da tastiera...` nella scheda Generali delle impostazioni. La finestra ha una scheda per ogni menu, più una scheda Messaggi per i tasti dell'elenco dei messaggi. Puoi impostare una scorciatoia nuova, toglierne una o rimettere quella predefinita.

### Tasti fissi
Questi tasti non si possono cambiare:

- `Tab` e `Maiusc+Tab`: si spostano tra i controlli.
- `Freccia su`, `Freccia giù`, `Pag su`, `Pag giù`, `Inizio` e `Fine`: si muovono in un elenco.
- `Invio`: apre l'elemento selezionato.
- `Esc`: nel campo di ricerca dell'elenco delle chat, cancella la ricerca. Sull'elenco delle chat con una ricerca ancora attiva, la cancella. Nella ricerca della chat aperta, chiude la ricerca. Mentre rispondi a un messaggio, toglie la citazione. Negli altri casi chiude la chat o una finestra di dialogo.
- `Ctrl+C` e `Ctrl+V`: copiano e incollano.
- `Maiusc+F10` o il tasto Applicazioni: apre il menu delle azioni.
- `Ctrl+Maiusc+Freccia sinistra` e `Ctrl+Maiusc+Freccia destra`: spostano una sezione nell'elenco Navigazione principale.

### Scorciatoie predefinite

| Azione | Menu | Predefinita |
|---|---|---|
| Impostazioni... | Account | `Ctrl+,` |
| Account... | Account | `Ctrl+Maiusc+A` |
| Riconnetti ora | Account | `F5` |
| Chat | Vai | `Alt+1` |
| Chiamate | Vai | `Alt+2` |
| Stato | Vai | `Alt+3` |
| Messaggi importanti | Vai | `Alt+4` |
| Chat archiviate | Vai | `Alt+5` |
| Community | Vai | `Alt+6` |
| Canali | Vai | `Alt+7` |
| Nuova chat | Chat | `Ctrl+N` |
| Nuovo gruppo | Chat | `Ctrl+Maiusc+N` |
| Cerca | Chat | `Ctrl+/` |
| Info chat | Conversazione | `Alt+I` |
| Chiamata vocale | Conversazione | `Alt+Maiusc+A` |
| Videochiamata | Conversazione | `Alt+Maiusc+V` |
| Aggiungi allegato | Conversazione | `Alt+A` |
| Vai al campo messaggio | Conversazione | `Alt+E` |
| Vai all'elenco messaggi | Conversazione | `Alt+M` |
| Annuncia lo stato della chat | Conversazione | `Alt+T` |
| Leggi ad alta voce i nuovi messaggi | Conversazione | `Alt+L` |
| Emoji... | Conversazione | `Alt+Maiusc+E` |
| Sticker... | Conversazione | `Alt+Maiusc+S` |
| Errore ortografico successivo | Conversazione | `F7` |
| Cerca nella chat | Conversazione | `Ctrl+Maiusc+F` |
| Programma messaggio... | Conversazione | `Ctrl+Maiusc+T` |
| Messaggi programmati... | Conversazione | `Ctrl+Maiusc+K` |
| Silenzia chat | Conversazione | `Ctrl+Maiusc+M` |
| Archivia chat | Conversazione | `Ctrl+Maiusc+E` |
| Fissa chat | Conversazione | `Ctrl+Maiusc+P` |
| Blocca chat | Conversazione | `Ctrl+L` |
| Segna come non letta | Conversazione | `Ctrl+Maiusc+U` |
| Segna come importante | Conversazione | `Alt+8` |
| Avvia registrazione | Nessuno | `Ctrl+Maiusc+R` |
| Metti in pausa la registrazione | Nessuno | `Alt+P` |
| Riproduci/Pausa anteprima vocale | Nessuno | `Alt+Maiusc+P` |
| Scarta registrazione vocale | Nessuno | `Alt+D` |
| Invia messaggio vocale | Nessuno | `Ctrl+Invio` |
| Attiva/disattiva microfono | Chiamate | `Ctrl+M` |
| Termina chiamata | Chiamate | `Ctrl+W` |
| Rispondi alla chiamata in arrivo | Chiamate, globale | `Alt+Maiusc+Y` |
| Rifiuta la chiamata in arrivo | Chiamate, globale | `Alt+Maiusc+N` |
| Leggi solo lo stato e l'ora | Messaggi | `T` |
| Rispondi | Messaggi | `R` |
| Modifica | Messaggi | `E` |
| Segna o togli importante | Messaggi | `S` |
| Inoltra | Messaggi | `F` |
| Vota nel sondaggio | Messaggi | `V` |
| Elimina | Messaggi | `Canc` |
| Messaggio vocale: indietro | Messaggi | `J` |
| Messaggio vocale: avanti | Messaggi | `L` |
| Messaggio vocale: stop | Messaggi | `Maiusc+Spazio` |
| Messaggio vocale: più lento | Messaggi | `[` |
| Messaggio vocale: più veloce | Messaggi | `]` |
| Messaggio vocale: trascrivi | Messaggi | `X` |
| Info messaggio | Messaggi | `I` |
| Salva il file con nome | Messaggi | `Ctrl+S` |
| Scarica il file | Messaggi | `D` |
| Rispondi in privato | Messaggi | `P` |
| Riprova l'invio | Messaggi | `Ctrl+R` |
| Copia un link | Messaggi | `Ctrl+Maiusc+C` |
| Modalità selezione sì/no | Messaggi | `Ctrl+Spazio` |
| Visualizza testo del messaggio | Messaggi | `Maiusc+Invio` |
| Da Leggi il messaggio più recente a Leggi il decimo messaggio più recente | Conversazione | Da `Alt+Maiusc+1` a `Alt+Maiusc+9`, e `Alt+Maiusc+0` per il decimo |

I tasti dell'elenco dei messaggi funzionano solo quando l'elenco ha il focus. Vogliono esattamente quei modificatori. Per esempio, `R` risponde, ma `Ctrl+R` no.

## Condividere file in whatSnap
- In Esplora file, seleziona i file e usa `Invia a -> whatSnap`. whatSnap ti chiede a quali chat mandarli. Puoi selezionare fino a 5 chat e aggiungere una didascalia.
- Per usare il menu Condividi di Windows, scegli `Aggiungi whatSnap al menu Condividi di Windows...` nella scheda Generali delle impostazioni, oppure seleziona l'operazione nel programma di installazione. Un amministratore deve dare l'approvazione una volta sola.

## Collegamenti
whatSnap apre i collegamenti `whatsapp://`, come i pulsanti "Condividi su WhatsApp" delle pagine web e le pagine `wa.me`. Se anche un'altra app, come WhatsApp per Windows, apre questi collegamenti, seleziona whatSnap in `Impostazioni -> App -> App predefinite` di Windows.

## Cartella dei dati
- whatSnap tiene la sessione, i messaggi, i file multimediali e le impostazioni in `%LOCALAPPDATA%\whatSnap`.
- Le impostazioni sono in `settings.json`. Sono le stesse per tutti gli account.
- Ogni account che aggiungi dopo il primo ha una sua cartella in `accounts`, con la sua sessione, i suoi messaggi e i suoi file multimediali. Tutti gli account usano la stessa cartella `logs`. L'elenco degli account è in `accounts.json`.
- I log sono nella cartella `logs`. whatSnap tiene i log di questa sessione e di quella precedente. Se segnali un problema, manda questi log prima di avviare di nuovo whatSnap.

Quando disinstalli whatSnap, il programma di disinstallazione ti chiede se vuoi eliminare i tuoi dati. Elimina solo i file creati da whatSnap. I file che hai salvato in altre cartelle, come Download, restano.
