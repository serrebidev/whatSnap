# Gebruikershandleiding van whatSnap

[whatSnap](https://github.com/aryanchoudharypro/whatSnap) is een native WhatsApp-client voor Windows die je volledig met het toetsenbord bedient, gemaakt voor gebruikers van een schermlezer. De app koppelt met het WhatsApp-account op je telefoon, net als WhatsApp Web en WhatsApp voor Windows. Er komt geen browser aan te pas.

whatSnap is in ontwikkeling. De functies worden getest met een echt WhatsApp-account.

## Disclaimer
whatSnap is een onofficiële client. De app is niet gemaakt, ondersteund of goedgekeurd door WhatsApp of Meta en is daar niet aan verbonden.

Het gebruik van een client van derden kan in strijd zijn met de servicevoorwaarden van WhatsApp. WhatsApp kan een account dat zo'n client gebruikt op elk moment en zonder waarschuwing beperken, opschorten of blokkeren. De ontwikkelaars van whatSnap kunnen dat niet ongedaan maken.

Je gebruikt whatSnap op eigen risico. Als je het je niet kunt veroorloven je WhatsApp-account kwijt te raken, gebruik whatSnap dan niet met dat account. whatSnap wordt geleverd zoals het is, zonder enige garantie. De makers en bijdragers zijn niet verantwoordelijk voor wat er door het gebruik ervan met je account, je gegevens of je apparaat gebeurt, ook niet voor beperkingen, blokkades en verloren berichten.

## Systeemvereisten
- Windows 10 of 11, op x64 of arm64.
- WhatsApp op je telefoon. whatSnap is een gekoppeld apparaat, dus je hebt een telefoon met WhatsApp nodig om de app de eerste keer te koppelen.

## Belangrijkste functies
- Een native gebruikersinterface met besturingselementen die goed werken met schermlezers. whatSnap meldt veranderingen zodra ze zich voordoen, zoals nieuwe berichten, iemand die typt en de verbindingsstatus. De berichtenlijst is een eigen lijstelement dat gebruikmaakt van [AccessKit](https://accesskit.dev). Je schermlezer leest de volledige tekst van elk bericht voor.
- Chats, groepen, community's, kanalen, statusupdates, berichten met ster, gearchiveerde chats en de oproepgeschiedenis.
- Berichten, met:
  - Beantwoorden, doorsturen, bewerken, verwijderen, reacties en sterren.
  - Foto's, video's, audiobestanden, documenten, contacten (open een contact dat iemand je stuurt om die persoon een bericht te sturen of het contact op te slaan), stickers en het verzenden van media voor eenmalige weergave. Net als bij WhatsApp Web kun je ontvangen berichten voor eenmalige weergave alleen op je telefoon openen.
  - Spraakberichten, die je tijdens het opnemen kunt pauzeren. whatSnap kan er achtergrondgeluid uit verwijderen.
  - Transcripties van spraakberichten, via een OpenAI-compatibele dienst voor spraak-naar-tekst die je zelf instelt (standaard uitgeschakeld). Zie [Spraakberichten transcriberen](#spraakberichten-transcriberen).
  - Polls, quizzen en evenementen. Polls kunnen op een ingesteld tijdstip eindigen, verbergen wie er heeft gestemd en achteraf een andere vraag krijgen, als WhatsApp dit voor je account inschakelt.
  - Geluidsstickers, gedeelde nummers en de recente berichten die een lid met je deelt bij het toevoegen aan een groep.
  - Vermeldingen, linkvoorbeelden en verdwijnende berichten.
  - Antwoorden van Meta AI. whatSnap toont ze als platte tekst zonder markdown-tekens en meldt een antwoord zodra Meta AI klaar is met schrijven.
- Spraak- en video-oproepen, in een-op-eenchats en in groepen:
  - Beantwoord of weiger een oproep vanuit elk programma, met een globale sneltoets.
  - Scherm delen. Je kunt ook je camera aan laten terwijl je je scherm deelt.
  - Echo-onderdrukking en ruisonderdrukking. Geluid uit je luidsprekers of dat uit je koptelefoon lekt, zoals de stem van de ander of je schermlezer, wordt samen met achtergrondgeluid verwijderd uit wat je microfoon verzendt.
  - Steek je hand op, stuur reacties, voeg mensen toe en demp of verwijder mensen in groepsoproepen.
  - Oproeplinks. Maak een link, of neem via een link deel aan een oproep.
  - Neem deel aan een groepsoproep die al bezig is.
  - whatSnap maakt zelf opnieuw verbinding als je netwerk tijdens een oproep wegvalt.
- Meerdere WhatsApp-accounts in één venster. Elk account blijft verbonden en waarschuwt je, en je wisselt ertussen met `Ctrl+Shift+A`.
- Een statusviewer en een videospeler in de app.
- Emoji en stickers, met inbegrip van de stickerwinkel van WhatsApp en je favoriete stickers.
- Spellingcontrole in het berichtvak, met de spellingcontrole van Windows.
- Chatlijsten en filters, chatvergrendeling, dempen, vastzetten, archiveren, exporteren en rapporteren.
- Instellingen die synchroniseren met WhatsApp Web en WhatsApp voor Windows.
- Sneltoetsen die je kunt wijzigen.
- Een pictogram in het systeemvak, Windows-meldingen en een geluid voor elk soort gebeurtenis.
- `whatsapp://`-links en `wa.me`-pagina's worden in whatSnap geopend.
- Stuur bestanden naar whatSnap vanuit Verkenner of vanuit het Windows-menu Delen.

## Installeren
Download de ontwikkelversie (Development Build) van whatSnap van de [pagina met releases](https://github.com/aryanchoudharypro/whatSnap/releases). Die bevat elke wijziging zodra die is gemaakt.

De release bestaat uit deze bestanden:

- `whatSnap_setup.exe` installeert whatSnap. Het installatieprogramma kan een pictogram op het bureaublad zetten en whatSnap toevoegen aan het Windows-menu Delen.
- `whatSnap.zip` is de draagbare versie. Pak het bestand uit in een map en start `whatSnap.exe`. Houd de map `backend` naast `whatSnap.exe`.
- `whatSnap_setup-arm64.exe` en `whatSnap-arm64.zip` zijn hetzelfde, maar dan voor computers met Windows op ARM.

## Bijwerken
whatSnap controleert bij het starten of er een nieuwe versie is. Als die er is, toont de app wat er is veranderd en vraagt of je wilt bijwerken. Als je ja zegt, downloadt whatSnap de update, sluit af, installeert de update en start opnieuw. Je hoeft je telefoon niet opnieuw te koppelen.

Wil je zelf controleren, gebruik dan `Help -> Controleren op updates...`. Je schakelt de controle bij het starten uit op het tabblad Algemeen van de instellingen. Sinds versie 0.2.0 werkt whatSnap altijd bij naar de nieuwste ontwikkelversie; er is geen stabiel kanaal om te kiezen.

whatSnap installeert een update alleen als de digitale handtekening klopt. Een draagbare versie werkt de bestanden in de eigen map bij. Een geïnstalleerde versie voert het nieuwe installatieprogramma uit.

## Servervlaggen
WhatsApp schakelt nieuwe functies per account in, met functievlaggen die de server naar elk gekoppeld apparaat stuurt. Om ze te bekijken, gebruik je `Help -> Servervlaggen exporteren...` en kies je waar je het tekstbestand wilt opslaan. Het bestand vermeldt eerst de vlaggen die afwijken van de standaardwaarden van WhatsApp Web, zodat functies die je account vroeg heeft gekregen opvallen. Daarna komen de vlaggen die WhatsApp Web nog niet kent en dan de vlaggen die met de standaardwaarden overeenkomen.

whatSnap volgt deze vlaggen op dezelfde manier als WhatsApp Web. Als WhatsApp ze voor je account inschakelt, krijg je:

- Hoogstens 4 vastgezette berichten in een chat in plaats van 3, en de keuze `Verloopt nooit` bij het vastzetten.
- `@all` in groepen, om iedereen te vermelden. Typ `@` en kies `Iedereen (@all)`. In een grote groep kunnen alleen beheerders dit doen. In een gedempte groep zorgt `Vermeldingen met @all dempen` in het contextmenu van de chatlijst ervoor dat `@all` je niet meer waarschuwt.
- Lidtags naast de naam van de afzender in groepen, bijvoorbeeld `Ana (organisator)`.
- Eindtijden voor polls en verborgen namen van stemmers. Zie Polls hieronder.
- Geluidsstickers. Een geluidssticker wordt voorgelezen als `Geluidssticker`, en `Geluid afspelen` in het actiemenu speelt het geluid drie keer af, net als WhatsApp doet.
- Foto's en video's plannen. Zie Geplande berichten hieronder.
- Statusupdates van de kanalen die je volgt, in het onderdeel Status.
- Chatthema's. Het WhatsApp-thema van een chat kleurt je eigen berichten en de achtergrond van de chat. Schermlezers lezen de chat hetzelfde voor als eerst.

## Je telefoon koppelen
De eerste keer dat je whatSnap start, wordt je gevraagd je telefoon te koppelen. Dat kan op twee manieren:

- Met een telefoonnummer. Selecteer je land (de lijst begint bij het land waarop Windows is ingesteld), typ je telefoonnummer en druk op `Doorgaan`. whatSnap toont een koppelingscode. Open WhatsApp op je telefoon, ga naar `Gekoppelde apparaten`, kies `Apparaat koppelen`, kies vervolgens om te koppelen met een telefoonnummer en typ de code.
- Met een QR-code. Druk op `Verbinden met QR-code`. Open WhatsApp op je telefoon, ga naar `Gekoppelde apparaten`, kies `Apparaat koppelen` en scan de code. De code verandert af en toe vanzelf. Na een paar minuten stopt dat, en met de knop `QR-code opnieuw laden` krijg je een nieuwe. `Escape` gaat terug naar het telefoonnummer.

Nadat je hebt gekoppeld, haalt whatSnap je recente chats op van je telefoon. Dit kan een paar minuten duren.

Zolang dat bezig is, meldt de statusbalk dat oudere berichten worden gesynchroniseerd en hoever dat is, bijvoorbeeld `45% voltooid`, net als WhatsApp Web. Houd WhatsApp op je telefoon open tot het klaar is. Als je telefoon twee minuten niets meer verzendt, meldt de statusbalk dat het synchroniseren is gepauzeerd en dat je WhatsApp op je telefoon moet openen om door te gaan. Als whatSnap start nadat het een tijd gesloten is geweest, toont de statusbalk dat er berichten worden gedownload en hoeveel er al binnen is van wat je hebt gemist.

Om deze computer te ontkoppelen, gebruik je `Account -> Uitloggen...`. Uitloggen heeft geen sneltoets, zodat je niet per ongeluk kunt uitloggen.

## Meerdere accounts
Je kunt meer dan één WhatsApp-account koppelen, bijvoorbeeld een privénummer en een werknummer. Gebruik `Account -> Accounts...` (`Ctrl+Shift+A`). De lijst `Gekoppelde accounts` toont elk account met naam en nummer, welk account op het scherm staat en hoeveel ongelezen chats de andere hebben.

- Om een ander account te tonen, selecteer je het en druk je op `Enter`, of op `Wisselen`. De knop `Wisselen` is er alleen als het geselecteerde account niet het account op het scherm is. Het venster wordt leeggemaakt en weer gevuld met de chats van dat account. Concepten die je niet hebt verzonden, blijven bij hun account.
- Om een account toe te voegen, druk je op `Account toevoegen...`. whatSnap toont het inlogvenster, en je koppelt de nieuwe telefoon op dezelfde manier als de eerste. Als je het inlogvenster sluit, gaat whatSnap terug naar het account dat je gebruikte.
- Om een account een eigen naam te geven, zoals Werk, druk je op `Hernoemen...`. Laat de naam leeg om de WhatsApp-naam van het account te gebruiken.
- Om te kiezen hoe een account je waarschuwt terwijl er een ander op het scherm staat, druk je op `Meldingen...`. Kies voor berichten melding en geluid, alleen melding, alleen geluid of uit. Kies voor oproepen of er naar het account wordt gewisseld en de telefoon overgaat, of er alleen een melding komt, of uit. De eigen meldingsinstellingen van elke chat blijven gelden, en het account op het scherm gebruikt altijd de normale instellingen.
- Om een account te verwijderen, druk je op `Verwijderen...`. whatSnap logt het uit bij WhatsApp, zodat het ook verdwijnt uit de gekoppelde apparaten op je telefoon, en verwijdert de berichten en media ervan van deze computer. Je telefoon behoudt de chats. Je kunt het enige account niet verwijderen; gebruik daarvoor `Account -> Uitloggen...`.

Elk account blijft verbonden zolang whatSnap actief is, niet alleen het account op het scherm. Een bericht aan een ander account speelt het bijbehorende geluid af en toont een melding met de naam van het account tussen haakjes achter de naam van de chat, volgens dezelfde meldingsinstellingen. Als je de melding selecteert, wisselt whatSnap naar dat account en opent de chat. `Als gelezen markeren` in de melding markeert de chat als gelezen zonder te wisselen. Als een ander account een oproep krijgt, wisselt whatSnap ernaartoe en gaat over, zodat je gewoon kunt opnemen. Tijdens een oproep of terwijl je een spraakbericht opneemt, wisselt whatSnap niet: een melding vertelt wie welk account belt.

Bij meer dan één account begint de venstertitel met de naam van het account op het scherm. Als de andere accounts ongelezen chats hebben, melden de venstertitel en het systeemvakpictogram ook hoeveel, bijvoorbeeld `2 ongelezen chats in andere accounts`. Gedempte en gearchiveerde chats tellen niet mee, en accounts waarvan de berichtmeldingen uit staan ook niet.

## Indeling van het hoofdvenster
Het hoofdvenster bestaat uit drie delen:

- De lijst Hoofdnavigatie toont de onderdelen van whatSnap: Chats, Status, Berichten met ster, Gearchiveerde chats, Community's, Kanalen en Oproepen.
- De lijst van het huidige onderdeel, bijvoorbeeld je chats. Erboven staan het zoekveld (`Zoek of begin een nieuwe chat` in Chats), het vak `Filters` en de knop `Nieuwe chat`.
- De geopende chat, met de lijst Berichten en het berichtvak.

Gebruik `Tab` en `Shift+Tab` om tussen de besturingselementen te bewegen. Gebruik `Alt+1` tot en met `Alt+7` om vanaf elke plek naar een onderdeel te gaan. Je vindt deze sneltoetsen in het menu Ga naar.

Typ in een lijst snel de eerste letters van een naam om ernaartoe te gaan: `a`, `l`, `i` gaat naar de eerste rij die met "Ali" begint. Typ dezelfde letter nog eens om naar de volgende rij te gaan die ermee begint. Wacht een seconde om een nieuwe zoekopdracht te beginnen.

Om de volgorde van de onderdelen te wijzigen, selecteer je een onderdeel in de lijst Hoofdnavigatie en druk je op `Ctrl+Shift+Pijl-links` of `Ctrl+Shift+Pijl-rechts`. Het menu Ga naar volgt dezelfde volgorde. De `Alt`-sneltoetsen blijven bij hun onderdeel.

## Onderdelen

| Onderdeel | Sneltoets | Wat het toont |
|---|---|---|
| Chats | `Alt+1` | Je chats en groepen. |
| Oproepen | `Alt+2` | Je recente oproepen. Bovenaan staat het gedeelte `Nu bezig` met de oproep waarin je zit (druk er op `Enter` om het oproepvenster terug te halen) en groepsoproepen waaraan je nog kunt deelnemen. |
| Status | `Alt+3` | De statusupdates van je contacten en die van jezelf. |
| Berichten met ster | `Alt+4` | De berichten waaraan je een ster hebt toegevoegd, in alle chats. |
| Gearchiveerde chats | `Alt+5` | De chats die je hebt gearchiveerd. |
| Community's | `Alt+6` | Je community's en de groepen ervan. |
| Kanalen | `Alt+7` | De kanalen die je volgt. |

Een gearchiveerde chat komt uit het archief wanneer er een nieuw bericht binnenkomt, tenzij in de instellingen van WhatsApp op je telefoon is ingesteld dat chats gearchiveerd blijven. whatSnap volgt de instelling van je telefoon, net als WhatsApp Web.

## Chats

### De chatlijst
Elke chat in de lijst toont de naam, het aantal ongelezen berichten en het laatste bericht. Een groep meldt ook in hoeveel ongelezen berichten je wordt vermeld, iedereen wordt vermeld of op jou wordt geantwoord, bijvoorbeeld "3 ongelezen berichten, 1 vermelding". Als je een chat verlaat met tekst die je niet hebt verzonden, toont de chat "Concept:" en die tekst in plaats van het laatste bericht, net als in WhatsApp Web, tot je de tekst verzendt of verwijdert, of er nieuwe berichten binnenkomen. Druk op `Enter` om een chat te openen. Druk op de contextmenutoets of op `Shift+F10` om het actiemenu van een chat te openen. Het menu bevat deze items, voor zover ze op de chat van toepassing zijn:

- `Contactinfo`, of `Kanaalinfo` bij een kanaal. `Kanaalinfo` toont de gegevens van het kanaal zonder het te openen, zodat het niet als gelezen wordt gemarkeerd.
- `Chat vastzetten` of `Chat losmaken`. Bij een gearchiveerde chat ontbreekt `Chat vastzetten`; als je een chat vastzet, komt hij uit het archief, en als je een chat archiveert, wordt hij losgemaakt, net als in WhatsApp Web.
- `Chat archiveren` of `Chat uit archief halen`
- `Chat vergrendelen` of `Chat ontgrendelen`
- `Als gelezen markeren` of `Als ongelezen markeren`
- `Toevoegen aan favorieten` of `Verwijderen uit favorieten`
- `Toevoegen aan lijst...`
- `Chat exporteren...` en `Alleen tekst exporteren (Markdown)...`
- `Groep verlaten...`
- `Chat leegmaken...`
- `Rapporteren...`
- `Contact blokkeren...` of `Contact deblokkeren`
- `Chat verwijderen...`
- `Meldingen dempen` of `Dempen van meldingen opheffen`
- `Meldingsinstellingen...`

### Zoeken en filters
Typ in het veld `Zoek of begin een nieuwe chat` om chats, contacten en berichten te vinden. Druk op `Ctrl+/` om vanaf elke plek naar het veld te gaan. Net als in WhatsApp Web:

- Een chat wordt gevonden op de naam of groepsnaam, de WhatsApp-naam of bedrijfsnaam van de persoon, het telefoonnummer, of "Me" voor je eigen chat. Hoofdletters en accenten maken niet uit, en als je meer dan één woord typt, moet elk woord in dezelfde naam voorkomen, in willekeurige volgorde. Op de tekst van de berichten, het laatste bericht en concepten wordt een chat niet gevonden.
- Met het filter `Alle chats` hebben de resultaten hoogstens drie delen, elk met een kop: `Chats`, inclusief gearchiveerde chats, dan `Contacten` met wie je nog geen chat hebt, en dan `Berichten` waarin voorkomt wat je hebt getypt, de nieuwste eerst. Er wordt in berichten gezocht zodra je stopt met typen, als je minstens twee letters of één emoji hebt getypt. Als je bij het laatst gevonden bericht komt, laadt whatSnap er meer. Druk op `Enter` op een bericht om de chat bij dat bericht te openen.
- Met een ander filter wordt alleen in de chats van dat filter gezocht, en het veld heet er dan naar, bijvoorbeeld `Ongelezen chats doorzoeken`.
- In het veld opent `Enter` het eerste resultaat, en gaat `Pijl-omlaag` aan het einde van de tekst naar het eerste resultaat. `Pijl-omhoog` op het eerste resultaat gaat terug naar het veld. `Escape` wist de zoekopdracht, behoudt het filter en gaat naar de chatlijst. Nadat je een chat hebt gesloten die je vanuit een zoekopdracht had geopend, wist `Escape` in de chatlijst de zoekopdracht en wordt de volledige lijst getoond.

Als je een telefoonnummer typt dat niet bij een van je chats of contacten hoort, vraagt whatSnap het na bij WhatsApp zodra je stopt met typen, net als WA Web. Als het nummer WhatsApp heeft, verschijnt het onder `Niet in je contacten`, met de WhatsApp-naam van de persoon als whatSnap die kent. Druk erop op `Enter` om een chat te openen. Anders meldt de lijst dat het nummer niet op WhatsApp zit.

Als er niets wordt gevonden, meldt de lijst "Geen chats, contacten of berichten gevonden". Als een filter geen chats bevat, meldt de lijst dat ook, bijvoorbeeld "Geen ongelezen chats".

Het vak `Filters` toont alleen bepaalde chats: Alle chats, Ongelezen, Favorieten, Groepen en je eigen chatlijsten. Om chatlijsten te maken, te hernoemen of te verwijderen, gebruik je `Chats -> Lijsten beheren...`. Je chatlijsten worden gesynchroniseerd met je telefoon.

### Nieuwe chats en groepen
- `Ctrl+N` begint een nieuwe chat. Je kunt een contact selecteren of een telefoonnummer typen. Als WhatsApp gebruikersnamen voor je account heeft ingeschakeld, kun je ook `@gebruikersnaam` typen, of `@gebruikersnaam:sleutel` voor iemand die een gebruikersnaamsleutel gebruikt. Als er een sleutel nodig is die je niet hebt getypt, druk je op `Enter` op de rij en typ je hem.
- `Ctrl+Shift+N` maakt een nieuwe groep.
- `Chats -> Nieuwe community...` maakt een nieuwe community.

### App-vergrendeling
App-vergrendeling vergrendelt heel whatSnap met een wachtwoord, net als de app-vergrendeling in WhatsApp Web. Schakel het in via `Instellingen -> Privacy -> App-vergrendeling` door `App-vergrendeling inschakelen` aan te vinken. Een dialoogvenster vraagt twee keer om het wachtwoord, bij `Wachtwoord` en `Wachtwoord bevestigen` (6 tot 128 letters, cijfers en gangbare leestekens); druk op `OK`. Met `Automatisch vergrendelen` kies je wanneer de app zichzelf vergrendelt (na 1 minuut, 15 minuten, 1 uur of 8 uur zonder gebruik). De tijd zonder gebruik telt vanaf je laatste toetsaanslag of muisbeweging terwijl whatSnap het actieve venster is, of vanaf het moment dat je naar een ander venster ging.

`Account -> App vergrendelen` (`Ctrl+Shift+L`) vergrendelt meteen. Als app-vergrendeling uit staat, worden in plaats daarvan de instellingen geopend bij `App-vergrendeling inschakelen`. Zolang whatSnap vergrendeld is, is de verbinding met WhatsApp verbroken: er komen geen berichten, oproepen of meldingen binnen, en het venster toont alleen het vergrendelscherm. Typ je wachtwoord en druk op `Ontgrendelen`. whatSnap start ook vergrendeld.

whatSnap bewaart de chats van elk account in een versleutelde database. De sleutel daarvan wordt door Windows beschermd voor jouw gebruikersaccount, en als app-vergrendeling aan staat ook door je wachtwoord. Zolang whatSnap vergrendeld is, wordt de database niet eens geopend. Zonder het wachtwoord kun je er dus alleen weer in door uit te loggen: druk op `Wachtwoord vergeten?` op het vergrendelscherm. Dat verwijdert je chats op deze computer en schakelt app-vergrendeling uit; koppel whatSnap daarna opnieuw vanaf je telefoon. Na 10 verkeerde wachtwoorden logt whatSnap op dezelfde manier uit, net als WhatsApp Web. Om te wijzigen wanneer er wordt vergrendeld, kies je een andere tijd bij `Automatisch vergrendelen`; dat geldt meteen. Om app-vergrendeling uit te schakelen, haal je het vinkje weg bij `App-vergrendeling inschakelen` en typ je je huidige wachtwoord.

### Vergrendelde chats
Een vergrendelde chat staat niet in de chatlijst. Als je vergrendelde chats hebt, staat er een knop `Vergrendelde chats` onder `Nieuwe chat`. Druk erop en typ je geheime code om ze te tonen.

Zolang de vergrendelde chats worden getoond, staat er `Vergrendelde chats` in de kop en doorzoekt het zoekveld alleen die chats. `Escape` in een geopende vergrendelde chat gaat terug naar de vergrendelde chats, en `Escape` daar vergrendelt ze weer. Als je de laatste vergrendelde chat ontgrendelt, ga je terug naar de chatlijst. Vergrendelde chats tellen niet mee in het aantal ongelezen berichten van het systeemvakpictogram zolang ze vergrendeld zijn.

Als je in WhatsApp op je telefoon hebt ingesteld dat vergrendelde chats worden verborgen, blijft de knop `Vergrendelde chats` verborgen. Typ je geheime code in het zoekveld van de chatlijst: whatSnap zegt `Vergrendelde chats beschikbaar.` en de knop verschijnt. Druk op `Enter` in het zoekveld of druk op de knop om ze te openen.

Om de knop toch te blijven tonen, schakel je `De knop Vergrendelde chats altijd tonen, ook als vergrendelde chats op de telefoon verborgen zijn` in via Instellingen, Chatvergrendeling. Dit staat in het begin uit, net als in WhatsApp Web. Als je op de knop drukt, wordt nog steeds om je geheime code gevraagd.

Als je een bericht doorstuurt of bestanden of tekst verzendt naar een contact van wie de chat vergrendeld is, vraagt whatSnap eerst om je geheime code en verzendt pas als die klopt, net als WhatsApp op de telefoon.

Om op deze computer chats te vergrendelen of te openen, moet er op je telefoon een geheime code zijn ingesteld. Stel die in WhatsApp op je telefoon in, via `Instellingen > Privacy > Chatvergrendeling > Geheime code`.

Bij Instellingen, Chatvergrendeling vergrendelt `Chats opnieuw vergrendelen na inactiviteit van` de getoonde vergrendelde chats weer als er zo lang geen toets is ingedrukt. In het begin staat dit op `Nooit`.

`Chats opnieuw vergrendelen wanneer whatSnap wordt geminimaliseerd of verborgen` vergrendelt ze zodra je whatSnap minimaliseert of in het systeemvak verbergt. Dit staat in het begin uit.

`Meldingen geven over berichten in vergrendelde chats terwijl ze vergrendeld zijn` staat in het begin aan; een bericht uit een vergrendelde chat toont dan alleen "1 nieuw bericht", zonder naam of tekst. Schakel dit uit als je helemaal geen geluid en geen melding wilt van vergrendelde chats zolang ze vergrendeld zijn.

### Chatmeldingen
`Meldingsinstellingen...` in het actiemenu van een chat opent een dialoogvenster met deze instellingen:

- `Wanneer er een bericht binnenkomt`: `Zoals ingesteld in Instellingen`, `Melding en geluid`, `Alleen melding, geen geluid`, `Alleen geluid, geen melding` of `Uit op deze computer`. Dit geldt alleen voor deze computer, niet voor je telefoon.
- `Meldingstoon`: het geluid voor deze chat. `Standaard` gebruikt de bericht- of groepstoon uit de instellingen. Je kunt ook `Waarschuwing 1` tot en met `Waarschuwing 10`, `Eigen geluidsbestand` of `Geen` (geen geluid) kiezen. Elke toon wordt afgespeeld als je hem kiest. De toon wordt gedeeld met WhatsApp voor Windows en WhatsApp Web op je andere computers, op dezelfde manier als WhatsApp dat doet. Een eigen geluidsbestand blijft op deze computer.
- `Beltoon`: het geluid waarmee oproepen van deze chat overgaan. `Standaard` gebruikt de beltoon voor oproepen of groepsoproepen uit de instellingen. Je kunt ook `WhatsApp`, een Windows-beltoon, `Eigen geluidsbestand` of `Geen` (geluidloos overgaan) kiezen. Dit blijft op deze computer.
- Nadat je `Eigen geluidsbestand` hebt gekozen, druk je op Tab om bij de knop voor het kiezen van een bestand te komen en kies je een geluidsbestand, zoals een MP3- of WAV-bestand. De knop toont de naam van het bestand zodra je er een hebt gekozen.
- `Berichtinhoud verbergen`: meldingen van deze chat tonen niet wat er in het bericht staat.

Bij een gearchiveerde chat stel je met `Waarschuwingen bij archief` in hoe de chat je op nieuwe berichten wijst.

## De geopende chat
De geopende chat heeft deze besturingselementen, in deze volgorde:

- De knoppen bovenaan: `Gespreksgegevens`, `Zoeken in gesprek`, `Oproep` en `Video-oproep`. Als er een groepsoproep bezig is, is er ook een knop `Deelnemen aan oproep`.
- De lijst Berichten.
- De knoppen voor het geselecteerde bericht, zoals `Spraakbericht afspelen`, `Openen`, `Opslaan als` en `Downloaden`.
- De links in het geselecteerde bericht, hoogstens vijf, na elkaar. Bij een link met een voorbeeld worden eerst de titel en de beschrijving van het voorbeeld voorgelezen en dan de link, bijvoorbeeld `Titel van de video. Beschrijving van de video. https://youtu.be/... link`. Links in het bericht waarop wordt geantwoord, worden weggelaten. Enter opent een link: WhatsApp-links in whatSnap en andere in je browser. Met Enter op een bericht met meerdere links kun je er nog steeds een kiezen, en de keuzes worden op dezelfde manier voorgelezen. Als een van deze besturingselementen de focus heeft wanneer het verdwijnt, bijvoorbeeld als een spraakbericht eindigt of het bericht wordt verwijderd, gaat de focus terug naar de lijst Berichten.
- De knop `Emoji en stickers`.
- Het berichtvak, dat `Typ een bericht aan` heet, gevolgd door de naam van de chat (`Typ een bericht aan groep` en de naam bij een groep), zodat je weet aan wie je schrijft.
- De knoppen `Bijlage toevoegen`, `Bericht verzenden` en `Spraakbericht opnemen`.

Knoppen met een sneltoets noemen die na hun naam en rol, net als menu-items, bijvoorbeeld `Spraakbericht opnemen knop Ctrl+Shift+R`, en tonen hem in hun knopinfo. De venstertitel begint met de naam van de geopende chat.

Als je een chat opent, sta je in de lijst Berichten. Wil je in het berichtvak beginnen, net als in WA Web, schakel dan `Chats openen in het berichtvak in plaats van in de berichtenlijst` in op het tabblad Chats van de instellingen. Een chat die je vanuit een zoekresultaat of een link opent, gaat nog steeds naar dat bericht.

Druk op `Alt+Shift+A` om de geopende chat te bellen, of op `Alt+Shift+V` voor een video-oproep. In een groep waarin een oproep bezig is, neem je met beide deel aan die oproep. Druk op `Alt+M` om naar de lijst Berichten te gaan. Druk op `Alt+E` om naar het berichtvak te gaan. Druk nogmaals op `Alt+E` om terug te gaan naar waar je was. Druk op `Alt+T` om de status van de chat te horen, bijvoorbeeld online of aan het typen. Druk op `Alt+L` om het voorlezen van nieuwe berichten in of uit te schakelen voor de geopende chat. Druk op `Alt+I` om de informatie over de chat te openen. Druk op `Escape` om de chat te sluiten.

### De lijst Berichten
Het nieuwste bericht staat onderaan. Als je omhoog gaat, laadt whatSnap oudere berichten. Datumregels tussen de berichten vertellen je wanneer elke dag begint. Met de muis zie je tijdens het lezen van oudere berichten de dag boven aan de lijst staan, en een ronde knop rechtsonder gaat naar het nieuwste bericht, met het aantal nieuwe berichten dat intussen is binnengekomen. Op het toetsenbord doet `End` hetzelfde.

| Toets | Actie |
|---|---|
| `Pijl-omhoog` en `Pijl-omlaag` | Eén bericht verplaatsen. |
| `Page Up` en `Page Down` | Eén pagina verplaatsen, of het aantal berichten dat is gekozen bij `Page Up en Page Down in de chatlijst en berichtenlijst verplaatsen met` op het tabblad Chats van de instellingen. |
| `Home` | Naar het oudste bericht van de chat gaan. |
| `End` | Naar het nieuwste bericht gaan. |
| `Enter` | Een spraakbericht afspelen. Bij een oproep: terugbellen of deelnemen aan de oproep. Bij een contactkaart: de kaart openen. Bij een locatie: openen in Google Maps. |
| `Spatie` | Een spraakbericht afspelen of pauzeren. |
| `Shift+Spatie` | Het spraakbericht stoppen dat wordt afgespeeld of gepauzeerd is. |
| `Shift+Enter` | De volledige tekst van het bericht in een dialoogvenster tonen. |
| `Pijl-links` | Bij een antwoord: het bericht voorlezen waarop het een antwoord is. |
| `Pijl-links` twee keer | Bij een antwoord: naar het bericht gaan waarop het een antwoord is. Als het antwoord een bericht uit een andere chat citeert, bijvoorbeeld een privéantwoord op een groepsbericht, opent whatSnap die chat bij het geciteerde bericht, net als WhatsApp Web. |
| `Pijl-rechts` | Bij een bericht met antwoorden: het volgende antwoord erop voorlezen. |
| `Pijl-rechts` twee keer | Naar het volgende antwoord op het geselecteerde bericht gaan. Nadat je met twee keer `Pijl-links` naar een beantwoord bericht bent gegaan, breng je jezelf hiermee terug naar het antwoord. |
| `T` | Alleen de status en de tijd van het bericht uitspreken, bijvoorbeeld "Gelezen, verzonden vandaag om 10:42". |
| `R` | Beantwoorden. |
| `E` | Je bericht bewerken. |
| `S` | Ster toevoegen of verwijderen. |
| `F` | Doorsturen. |
| `V` | Stemmen in een poll of een evenement beantwoorden. |
| `I` | Berichtinfo: wie je bericht heeft ontvangen en gelezen, of de stemmen van een poll. |
| `P` | Een groepsbericht privé beantwoorden. |
| `D` | Het bestand van het bericht downloaden. |
| `Ctrl+S` | Het bestand of het spraakbericht opslaan als een bestand naar keuze. Als het nog niet is gedownload, wordt het gedownload. |
| `Ctrl+R` | Je bericht dat in behandeling of mislukt is opnieuw proberen te verzenden. |
| `Ctrl+Shift+C` | Een link in het bericht kopiëren. Bij meerdere links kies je er een. |
| `X` | Een spraakbericht transcriberen. |
| `Delete` | Verwijderen. |
| `Alt+Shift+R` | Reageren, of bekijken wie er heeft gereageerd. |
| `Ctrl+1` tot en met `Ctrl+0` | Reageren met een van je 10 snelle reacties. Druk nogmaals om de reactie terug te nemen. |
| `Ctrl+C` | De tekst of het bestand van het bericht kopiëren. |
| `Ctrl+V` | De bestanden verzenden die je hebt gekopieerd, of een schermafbeelding of afbeelding die je hebt gekopieerd. |
| `Ctrl+Spatie` | De selectiemodus in- of uitschakelen. |
| `Contextmenutoets` of `Shift+F10` | Het actiemenu van het bericht openen. |

Waar je ook bent in een geopende chat, `Alt+Shift+1` leest het nieuwste bericht voor, `Alt+Shift+2` het bericht daarvoor, enzovoort tot en met `Alt+Shift+0` voor het 10e nieuwste, zonder de cursor in de berichtenlijst te verplaatsen. Druk twee keer snel op dezelfde toets om dat bericht te openen in het dialoogvenster `Berichttekst bekijken`. Als de nieuwste berichten niet zijn geladen omdat je terug bent gesprongen in de chat, druk dan eerst op `End` in de berichtenlijst.

Als `Een letter typen in de berichtenlijst begint een bericht` in de instellingen aan staat, brengt het typen van een letter, cijfer of leesteken in de lijst je met dat teken naar het berichtvak. De lettertoetsen van de lijst vereisen dan `Alt`: `Alt+R` beantwoordt, `Alt+F` stuurt door, `Alt+S` voegt een ster toe, `Alt+V` stemt, `Alt+X` transcribeert en `Alt+J` spoelt terug. `Alt+E`, `Alt+I`, `Alt+L` en `Alt+T` blijven `Naar het berichtveld`, `Chatinfo`, `Nieuwe berichten voorlezen` en `Chatstatus melden`. Om vanuit de lijst te bewerken, berichtinfo te bekijken, vooruit te spoelen of de status te horen, geef je die acties dus andere toetsen via `Sneltoetsen...`.

Terwijl een spraakbericht wordt afgespeeld, spoelen `Pijl-links` en `J` 5 seconden terug, en `Pijl-rechts` en `L` 5 seconden vooruit. Om met een andere stap te spoelen, van 2 seconden tot 1 minuut, gebruik je `Terug- en vooruitspoelen in spraakberichten met` op het tabblad Chats van de instellingen. Als het bericht gepauzeerd is, doen deze toetsen er niets mee en blijft het gepauzeerd. Om de snelheid te wijzigen, druk je op `[` voor langzamer of `]` voor sneller, of gebruik je de snelheidsknop. De naam daarvan is de huidige snelheid, bijvoorbeeld `1.0x`. Net als in WA Web blijft de snelheid die je kiest gelden voor elk spraakbericht.

Als je een ander spraakbericht afspeelt terwijl er een wordt afgespeeld of gepauzeerd is, onthoudt whatSnap waar je in het eerste was: als je het opnieuw afspeelt, gaat het daar verder, tot je whatSnap sluit. Een bericht dat je tot het einde hebt afgespeeld, begint weer vooraan. Om een spraakbericht te stoppen, druk je op `Shift+Spatie`. De volgende keer dat je het afspeelt, begint het vooraan. Als je de chat sluit of een andere chat opent, stopt het spraakbericht ook.

### Spraakberichten transcriberen

whatSnap kan een spraakbericht omzetten in tekst, zodat je het met je schermlezer of brailleleesregel kunt lezen in plaats van ernaar te luisteren. Daarvoor wordt een dienst voor spraak-naar-tekst gebruikt die je zelf kiest: OpenAI, Groq of een eigen server, zoals een zelf gehoste faster-whisper-server. Elke dienst met een OpenAI-compatibel `/audio/transcriptions`-eindpunt werkt. Er wordt niets extra's gedownload of geïnstalleerd.

Transcriptie staat uit tot je het inschakelt. De spraakberichten die je transcribeert, worden naar die dienst gestuurd, en er wordt niets verzonden tot je om een transcriptie vraagt. Om het in te stellen, open je het tabblad Chats van de instellingen, schakel je `Spraakberichten transcriberen met een onlinedienst voor spraak-naar-tekst` in en vul je het volgende in:

- `Serveradres`: het adres van de API van de dienst, bijvoorbeeld `https://api.openai.com/v1` voor OpenAI of `https://api.groq.com/openai/v1` voor Groq. Gebruik voor een eigen server het adres daarvan, zoals `http://localhost:8000/v1`.
- `API-sleutel`: de sleutel van je account bij de dienst. Laat dit leeg als je server geen sleutel nodig heeft. whatSnap bewaart de sleutel in Referentiebeheer van Windows, zodat hij nooit in het instellingenbestand of in een back-up van de instellingen staat.
- `Model`: standaard `whisper-1`, het model van OpenAI. Bij Groq heet het bijvoorbeeld `whisper-large-v3-turbo`, en een eigen server noemt de modellen in de documentatie.
- `Gesproken taal`: een code van twee letters, zoals `nl` of `en`, als je spraakberichten altijd in één taal zijn. Als je dit leeg laat, herkent de dienst de taal.

Om een spraakbericht te transcriberen, selecteer je het en druk je op `X`, of kies je `Transcriberen` in het actiemenu. whatSnap zegt "Spraakbericht transcriberen..." en leest daarna de transcriptie voor. De transcriptie wordt in de lijst aan het bericht toegevoegd, na de duur, bijvoorbeeld `Spraakbericht Duur: 0:12. Transcriptie: Tot acht uur.` Om de tekst woord voor woord te lezen of te kopiëren, druk je op `Shift+Enter`. whatSnap bewaart de transcriptie, dus als je bij dat bericht nog eens op `X` drukt, wordt ze voorgelezen zonder de dienst opnieuw te raadplegen. Om de dienst opnieuw te vragen, bijvoorbeeld nadat je het model of de taal hebt gewijzigd, kies je `Opnieuw transcriberen` in het actiemenu. Als een bericht wordt verwijderd, wordt de transcriptie ook verwijderd. Spraakberichten voor eenmalige weergave kunnen niet worden getranscribeerd.

Het actiemenu van een bericht bevat deze items, voor zover ze op het bericht van toepassing zijn: `Kopiëren`, `Link kopiëren`, `Beantwoorden`, `Privé beantwoorden`, `Doorsturen...`, `Bewerken`, `Verwijderen`, `Reageren...` (of `Reageren / Reacties...`, of `Reacties...` als je niet kunt reageren), `Ster toevoegen` of `Ster verwijderen`, `Opnieuw verzenden`, `Opnieuw opvragen`, `Spraakbericht opslaan...`, `Berichtinfo`, `Alle foto's kopiëren`, `Transcriberen` of `Opnieuw transcriberen`, `Nummer kopiëren`, `Bericht sturen aan nummer`, `Bericht sturen aan contact`, `Contact bekijken...`, `Contact downloaden...`, `Openen in kaarten`, `Geluid afspelen`, `Pollvraag bewerken...` en `Rapporteren...`. `Link kopiëren` kopieert een link in het bericht en vraagt welke als er meerdere zijn. Als je reageert, zegt whatSnap "Gereageerd met" en de emoji, of "Reactie verwijderd". In een groep kun je via een submenu de afzender een bericht sturen of bellen. In een kanaal kun je via een submenu een bericht vastzetten of bekijken wie er heeft gereageerd of gestemd.

### Reacties
Bij een bericht met reacties worden die na de tekst voorgelezen. In een groep met 4 of meer reacties hoor je hoeveel mensen met elke emoji hebben gereageerd, bijvoorbeeld "reacties: 👍 3 inclusief jijzelf, ❤️ 2". Anders hoor je elke persoon, bijvoorbeeld "Amir reageerde met 👍". In beide gevallen worden er hoogstens 5 voorgelezen, en dan "en nog 3 reacties". Met `Hoe reacties in chats worden voorgelezen` op het tabblad Chats van de instellingen kun je altijd aantallen of altijd namen laten gebruiken.

Als het geselecteerde bericht reacties heeft, volgt er in de Tab-volgorde een knop `Reacties bekijken` op de berichtenlijst. Die opent de lijst met wie er heeft gereageerd.

Als een chat vastgezette berichten heeft, staat er vlak vóór de berichtenlijst een lijst `Vastgezette berichten`, vergelijkbaar met de balk met het vastgezette bericht boven aan een chat in WA Web. Druk op `Shift+Tab` in de berichtenlijst om er te komen. Met de pijlen omhoog en omlaag ga je door de vastgezette berichten, het oudste eerst, en `Enter` gaat naar dat bericht in de chat. Het contextmenu heeft ook `Losmaken`. De lijst is er niet als er niets is vastgezet.

`Alt+Shift+R`, of `Reageren...` in het actiemenu, opent het dialoogvenster Reacties. Als er nog niemand heeft gereageerd, bevat het een veld `Emoji zoeken` en een lijst `Reacties` met eerst je snelle reacties en dan de emoji die je onlangs hebt gebruikt. In de lijst reageert `Enter` met de geselecteerde emoji, reageren de cijfers `1` tot en met `0` met je snelle reacties en neemt `Delete` je reactie terug. Als je de emoji kiest waarmee je al had gereageerd, neem je de reactie ook terug. Als er mensen hebben gereageerd, heeft het dialoogvenster twee tabbladen, `Reageren` en `Wie heeft gereageerd`; met `Ctrl+Tab` wissel je ertussen. `Wie heeft gereageerd` vermeldt elke persoon met de emoji en het moment van de reactie, en `Filteren op reactie` toont maar één emoji. Op je eigen rij neemt `Delete` je reactie terug.

`Ctrl+1` tot en met `Ctrl+0` in de berichtenlijst reageren met je snelle reacties zonder het dialoogvenster te openen. Om ze te kiezen, gebruik je `Snelle reacties aanpassen (Ctrl+1 tot en met Ctrl+0)...` op het tabblad Chats van de instellingen.

### Locaties
Een locatie toont de plaatsnaam en het adres als die bekend zijn. Druk erop op `Enter`, of gebruik `Openen in kaarten` in het actiemenu, om de locatie in Google Maps te openen, net als in WhatsApp Web. Net als bij WhatsApp Web kun je een livelocatie alleen op je telefoon volgen; whatSnap opent de plek waar het delen begon.

### Contactkaarten
Als iemand je een contact stuurt, wordt het bericht voorgelezen als `Contact:` en de naam. Druk erop op `Enter` om het dialoogvenster `Contact bekijken` te openen. Een bericht met meerdere contacten opent een lijst met al die contacten, waarbij na elke naam de plaats in de lijst volgt, bijvoorbeeld `(2 van 3)`.

Een contact met alleen een naam en één nummer is één regel. Anders toont de lijst de naam en functie, elk WhatsApp-nummer, en daarna e-mailadressen, privé- en werkadressen, andere telefoonnummers, de verjaardag, de bijnaam en andere accounts, zoals WhatsApp Web ze toont. De knoppen werken op het item dat je selecteert:

- `Bericht sturen` opent een chat met de persoon. Op de naam wordt het WhatsApp-nummer gebruikt. Als het contact er meer dan één heeft, wordt gevraagd welk nummer.
- `E-mail sturen` opent je e-mailapp met een e-mailadres. `Openen in Kaarten` opent een adres in Google Maps.
- `Kopiëren` kopieert het geselecteerde nummer, adres of de naam.
- `Contact opslaan` opent het contactformulier met de naam en het nummer al ingevuld, zodat je de persoon in je contacten kunt opslaan. Als de persoon al is opgeslagen, heet de knop `Contact bewerken`. Hiervoor moet het contact een WhatsApp-nummer hebben.
- `Bedrijf bekijken` is er bij een zakelijk contact. Het opent de chat en de bedrijfsinfo.
- `Toevoegen aan groep` is er in een groep waarvan jij beheerder bent en de persoon nog geen lid is. Er wordt eerst om bevestiging gevraagd. Als WhatsApp dit voor je account inschakelt, wordt daarna gevraagd of je de persoon ook de recente berichten van de groep wilt sturen.

Alleen nummers die de telefoon van de afzender als WhatsApp-nummer heeft gemarkeerd, kun je een bericht sturen, net als in WhatsApp Web. Andere nummers worden alleen vermeld.

Het actiemenu van een contactkaart bevat `Bericht sturen aan contact`, `Contact bekijken...` en `Contact downloaden...`, dat het contact opslaat als `.vcf`-bestand. Als whatSnap een contact niet kan lezen, biedt de app aan het te downloaden zodat je het met een andere app kunt openen.

### Selectiemodus
In de selectiemodus selecteert `Spatie` een bericht of heft de selectie op. whatSnap zegt "Selectiemodus" als je de modus ingaat, en "1 bericht geselecteerd", "2 berichten geselecteerd" enzovoort telkens als je een bericht selecteert of de selectie opheft. Een balk toont hoeveel berichten je hebt geselecteerd, met de knoppen `Verwijderen` en `Annuleren`. Om de selectiemodus te verlaten, druk je op `Ctrl+Spatie` of `Escape`. `Escape` werkt ook op de knoppen van de balk.

Foto's en video's die als album zijn verzonden, worden als één item getoond, net als vier of meer foto's of video's zonder bijschrift die één persoon binnen tien minuten na elkaar heeft verzonden, zoals in WhatsApp Web. Een album ziet eruit als `Album: 4 foto's`, met de reacties op alle foto's erin. Druk erop op Enter, of gebruik `Album openen`, om de items te tonen als `Foto 2 van 4`. In die lijst ga je met de pijlen omhoog en omlaag door de items, opent Enter het item (of downloadt het), slaat `Opslaan als...` het op en gaat Escape terug naar de berichtenlijst.

### Berichten schrijven
Typ je bericht in het berichtvak. Als `Enter is verzenden` in de instellingen aan staat, verzendt `Enter` het bericht en begint `Shift+Enter` een nieuwe regel. Als het uit staat, gebruik je de knop `Bericht verzenden`. whatSnap leest je eigen berichten niet aan je voor als je ze verzendt.

Nieuwe berichten in de geopende chat worden voorgelezen. Om dit voor alle chats te stoppen, wijzig je `Berichten in de geopende chat voorlezen` op het tabblad Toegankelijkheid van de instellingen. Om het voor één chat te wijzigen, gebruik je de meldingsinstellingen van die chat of druk je er op `Alt+L`. Berichten die je zelf verzendt, worden niet voorgelezen, tenzij je daar `Verzonden en ontvangen berichten` kiest; ze worden dan voorgelezen zodra het bericht is verzonden.

- Om te beantwoorden, druk je op `R` op een bericht. Het citaat verschijnt boven het berichtvak. Om het te verwijderen, gebruik je `Citaat verwijderen` of druk je op `Escape`.
- Om een groepsbericht te beantwoorden in een privéchat met de afzender, kies je `Privé beantwoorden` in het actiemenu van het bericht. whatSnap opent je chat met die persoon en begint een antwoord dat het groepsbericht citeert, net als WhatsApp Web. De ander ziet het citaat en uit welke groep het komt. `Privé beantwoorden` wordt niet aangeboden bij je eigen berichten. In de aankondigingsgroep van een community wordt het alleen aangeboden voor mensen in je contacten, tenzij je communitybeheerder bent.
- Om te bewerken, druk je op `E` op je bericht. In het berichtvak bewerkt `Pijl-omhoog` je laatste bericht als het vak leeg is, net als WhatsApp op telefoons en Windows. Alleen je allerlaatste bericht kan zo worden bewerkt, en alleen zolang WhatsApp het bewerken nog toestaat. Om dit uit te schakelen, gebruik je `Pijl-omhoog in een leeg berichtvak bewerkt je laatste bericht` op het tabblad Chats van de instellingen. Om te stoppen met bewerken, druk je op `Escape` of gebruik je `Bewerken annuleren`.
- Om iemand in een groep te vermelden, typ je `@` en de eerste letters van de naam.
- Als je een link typt, toont whatSnap het voorbeeld ervan boven het berichtvak zodra je stopt met typen, net als WA Web. Druk op `Shift+Tab` in het berichtvak om erbij te komen: je hoort "Linkvoorbeeld:", de titel en beschrijving en dan "Verwijderen". Druk erop om het bericht zonder het voorbeeld te verzenden. Het berichtvak groeit mee terwijl je typt, tot zes regels.
- `Alt+Shift+E` opent het emojipaneel. `Alt+Shift+S` opent de stickers. In het emojipaneel gaat `Pijl-omlaag` in het zoekveld naar de resultaten.
- Om tijdens het typen een emoji te zoeken, net als in WA Web, typ je `:` en minstens twee letters van de naam, bijvoorbeeld `:smi`. Je kunt meer dan één woord typen, met één spatie ertussen, bijvoorbeeld `:white cane`. Onder het berichtvak verschijnt een lijst met hoogstens 10 emoji. Kies met `Pijl-omhoog` en `Pijl-omlaag`, en voeg de emoji in met `Enter` of `Tab`. `Escape` sluit de lijst.
- Om tekst op te maken zoals in WA Web, selecteer je de tekst en druk je op `Ctrl+B` voor vet, `Ctrl+I` voor cursief, `Ctrl+Shift+X` voor doorhalen of `Ctrl+Shift+I` voor code in de regel. Druk nogmaals op dezelfde toetsen om de opmaak te verwijderen. Als er niets is geselecteerd, plaatsen de toetsen de twee tekens met de cursor ertussen. whatSnap schrijft de opmaaktekens van WhatsApp zelf, zoals `*vet*` en `_cursief_`, die iedereen opgemaakt te zien krijgt.

### Spellingcontrole
whatSnap gebruikt de spellingcontrole van Windows. Druk op `F7` om het volgende verkeerd gespelde woord te selecteren en de suggesties te horen. Druk op een verkeerd gespeld woord op de contextmenutoets om de suggesties, het toevoegen aan het woordenboek en het negeren te zien. Om te horen wanneer je een verkeerd gespeld woord typt, schakel je `Melden wanneer een woord dat je typt verkeerd gespeld is` in bij de instellingen.

### Tekst vervangen door emoji
Als deze instelling aan staat, verandert whatSnap sommige tekst tijdens het typen in emoji, bijvoorbeeld `:-)` of `(y)`. Druk er direct daarna op `Backspace` om de tekst terug te krijgen. Voor de volledige lijst gebruik je `Tekst vervangen door emoji: uitleg bekijken...` op het tabblad Chats van de instellingen.

### Bestanden verzenden
Druk op `Bijlage toevoegen`, of op `Alt+A` zoals in WA Web, om een menu te openen:

- `Document`: elk soort bestand als document verzenden. Foto's behouden hun volledige kwaliteit.
- `Foto's en video's`
- `Audio`: audiobestanden verzenden die in de chat worden afgespeeld.
- `Contact`
- `Poll`: een poll of quiz maken.
- `Evenement`
- `Sticker`

Voordat je verzendt, kun je een bijschrift en meer bestanden toevoegen. Om een foto of video te verzenden die maar één keer kan worden geopend, selecteer je `Eenmalige weergave`. Bij één foto of video verzend je die met `Plannen...` op een later moment, als WhatsApp het plannen van foto's en video's voor je account toestaat.

### Polls
`Bijlage toevoegen -> Poll` opent het dialoogvenster `Poll maken`. Typ de vraag en de opties, één per regel. `Meerdere antwoorden toestaan` staat standaard aan. `Quiz` maakt een quiz met één goed antwoord. Als WhatsApp ze voor je account inschakelt, verschijnen er nog twee keuzes, behalve in kanalen en bij quizzen:

- `Namen van stemmers verbergen`: mensen zien het aantal stemmen, maar niet wie er heeft gestemd.
- `Eindigt:` zorgt dat er na 1 uur, 8 uur, 24 uur, 3 dagen of 7 dagen niet meer in de poll kan worden gestemd. In een chat met verdwijnende berichten moet de poll eindigen voordat hij verdwijnt.

Als een poll is afgelopen, zegt `V` "Deze poll is afgelopen." Polls van anderen vermelden wanneer ze eindigen, en opties die anderen aan een poll toevoegen, worden vermeld met wie ze heeft toegevoegd. In de eerste 15 minuten nadat je een poll hebt verzonden, wijzigt `Pollvraag bewerken...` in het actiemenu de vraag voor iedereen, als WhatsApp het bewerken van polls voor je account toestaat.

Je kunt ook bestanden vanuit Verkenner naar de geopende chat slepen, of ze met `Ctrl+V` plakken in het berichtvak of de lijst Berichten. Een schermafbeelding (`Print Screen` of `Windows+Shift+S`) of een afbeelding die je met "Afbeelding kopiëren" hebt gekopieerd, plak je op dezelfde manier, als een PNG met de datum en tijd als naam. Als je tekst kopieert waar ook een afbeelding van die tekst bij zit, zoals Word doet, plakt `Ctrl+V` de tekst.

### Spraakberichten

| Toets | Actie |
|---|---|
| `Ctrl+Shift+R` | De opname starten. |
| `Alt+P` | De opname pauzeren of hervatten. |
| `Alt+Shift+P` | Terwijl de opname gepauzeerd is: afspelen of pauzeren wat je tot nu toe hebt opgenomen. |
| `Alt+D` of `Escape` | De opname weggooien. |
| `Ctrl+Enter` | Het spraakbericht verzenden. |

Je kunt ook de knoppen `Spraakbericht opnemen`, `Opname pauzeren`, `Voorbeeld afspelen`, `Spraakbericht verzenden` en `Spraakbericht weggooien` gebruiken. Als je tijdens het opnemen een andere chat opent, wordt de opname weggegooid. Selecteer `Eenmalige weergave` voordat je verzendt om het als spraakbericht voor eenmalige weergave te verzenden.

### Andere chatacties
Het menu Gesprek heeft meer acties voor de geopende chat. Het toont alleen de acties die bij die chat passen. Als de chatlijst de focus heeft, werken de sneltoetsen voor `Chat dempen`, `Chat archiveren`, `Chat vastzetten`, `Chat vergrendelen` en `Als ongelezen markeren` op de chat waar je in de lijst op staat, net als in WhatsApp Web:

- `Zoeken in chat` (`Ctrl+Shift+F`). `Escape` sluit het zoeken en gaat terug naar de lijst Berichten.
- `Naar datum...`: vraagt om een datum als jaar-maand-dag, zoals `2026-03-27`, en gaat naar het eerste bericht op of na die dag. Een datum na het laatste bericht gaat naar het nieuwste bericht.
- `Vastgezette berichten...`, niet in verzendlijsten.
- `Bedrijfscatalogus...`, alleen in een chat met een bedrijf.
- `Bericht plannen...` (`Ctrl+Shift+T`) en `Geplande berichten...` (`Ctrl+Shift+K`), in een chat met één persoon of een groep. Zie Geplande berichten hieronder.
- `Chat dempen` (`Ctrl+Shift+M`)
- `Chat archiveren` (`Ctrl+Shift+E`)
- `Chat vastzetten` (`Ctrl+Shift+P`)
- `Chat vergrendelen` (`Ctrl+L`)
- `Als ongelezen markeren` (`Ctrl+Shift+U`)
- `Verdwijnende berichten...`, niet in kanalen.
- `Geavanceerde chatprivacy...`, niet in kanalen of verzendlijsten.
- `Rapporteren...`, niet in kanalen of verzendlijsten.
- `Contact blokkeren of deblokkeren`, alleen in een chat met één persoon.
- `Ster toevoegen aan bericht` (`Alt+8`)

### Geplande berichten
Net als in WhatsApp Web kun je nu een bericht schrijven en het later door WhatsApp laten verzenden. De servers van WhatsApp verzenden het op het gekozen tijdstip, ook als whatSnap of je computer uit staat. Dit werkt in chats met één persoon en in groepen.

- `Gesprek -> Bericht plannen...` (`Ctrl+Shift+T`) opent het dialoogvenster `Bericht plannen`. Het veld `Bericht` begint met wat je in het berichtvak hebt getypt. Kies de `Datum`, het `Uur` en de `Minuut`. De tijd waarmee wordt begonnen, is de tijd die WhatsApp Web voorstelt. Het tijdstip moet minstens 10 minuten vanaf nu en hoogstens 14 dagen vooruit liggen, tenzij WhatsApp voor je account andere grenzen instelt. Druk op `Bericht plannen`. Het berichtvak wordt leeggemaakt, net als na het verzenden, en de chat toont "Je hebt een bericht gepland".
- `Gesprek -> Geplande berichten...` (`Ctrl+Shift+K`) toont de geplande berichten van de chat, met het moment waarop elk bericht wordt verzonden. Selecteer er een en gebruik `Nu verzenden`, `Verwijderen` (of de toets `Delete`) om de planning te annuleren, of `Tekst kopiëren`. Een bericht dat niet kon worden verzonden, vermeldt `Niet verzonden`.
- In een chat kunnen hoogstens 30 geplande berichten in de wacht staan. In groepen krijgen mensen die toetreden nadat je een bericht hebt gepland, het bericht niet.
- Berichten die anderen plannen, verschijnen in de chat wanneer WhatsApp ze verzendt.
- Als WhatsApp het plannen van foto's en video's voor je account toestaat, voeg je één foto of video als bijlage toe en druk je op `Plannen...` in het bijlagevenster. Het bijschrift is optioneel.
- Als WhatsApp het plannen niet voor je account heeft ingeschakeld, meldt whatSnap dat, en de menu-items worden verborgen als WhatsApp aangeeft dat de functie uit staat.

### Tabblad Overzicht
Contactinfo (`Alt+I` in een een-op-eenchat) en Groepsinfo openen allebei op het tabblad `Overzicht`, het eerste tabblad, vergelijkbaar met de infopagina van WhatsApp Web. In een groep begint het met de velden `Groepsnaam` en `Groepsbeschrijving`, een knop `Naam en beschrijving opslaan` en de knoppen `Groepsfoto wijzigen...` en `Groepsfoto verwijderen...`. Als alleen beheerders de groepsinfo kunnen bewerken en jij geen beheerder bent, zijn de twee velden alleen-lezen en de knoppen verborgen. Daarna volgt een korte samenvatting van de chat en alleen de items die bij deze chat passen:

- `Contactgegevens...` (alleen bij één persoon): opent een venster met de naam, het telefoonnummer, de infotekst en de knoppen `Spraakoproep`, `Video-oproep`, `Contact bewerken` en `Contact verwijderen`.
- `Deze chat vergrendelen`: een schakelaar om de chat te vergrendelen.
- `Beperkte chat (gewijzigd op je telefoon)`: wordt alleen getoond als de chat beperkt is. Net als in WhatsApp Web is dit altijd grijs, omdat alleen je telefoon het kan wijzigen. Zolang een chat beperkt is, blijven nieuwe berichten op je telefoon, net als in WhatsApp Web: whatSnap toont ze niet en verzendt niets naar de chat, en het berichtvak is vervangen door een knop `Gebruik je primaire telefoon om nieuwe berichten in deze chat te verzenden en ontvangen. Meer informatie`, die de helppagina van WhatsApp opent.
- `Meldingsinstellingen...`, `Verdwijnende berichten...` (niet in kanalen) en `Geavanceerde chatprivacy...` (niet in kanalen of verzendlijsten).
- `Berichten met ster`: gaat naar de lijst Berichten met ster.
- `Chat exporteren...`, `Chat leegmaken...`, `Contact blokkeren...` of `Contact deblokkeren` (alleen bij één persoon), `Rapporteren...` en `Chat verwijderen...`.

Chatthema's kun je in whatSnap nog niet instellen.

### Groepsinfo
Druk op `Alt+I` in een groep om de informatie erover te openen. Het tabblad Leden heeft een zoekveld, de ledenlijst en, als je beheerder bent, de knoppen `Lid toevoegen`, `Uitnodigingslink...` en `Deelnameverzoeken...`, en daarna voor iedereen `Ledenwijzigingen bekijken`. Die knop toont, de nieuwste eerst, wie is toegetreden, vertrokken, toegevoegd of verwijderd. Druk op een lid op `Enter`, de contextmenutoets of `Shift+F10` om het bijbehorende menu te openen. Net als in WhatsApp Web toont het menu alleen de items die bij dat lid passen:

- `Bericht sturen aan` en de naam van het lid, om je chat met die persoon te openen.
- `Contactinfo`, om de info te bekijken, de persoon te bellen of op te slaan.
- `Toevoegen aan contacten`, als de persoon niet in je contacten staat.
- `Groepsbeheerder maken`, als jij beheerder bent en de ander niet. whatSnap vraagt eerst om bevestiging.
- `Verwijderen`, als jij beheerder bent. Wie de groep heeft gemaakt, kan niet worden verwijderd. whatSnap vraagt eerst om bevestiging.
- `Beheerdersrol intrekken`, als jij beheerder bent en de ander ook, maar niet bij degene die de groep heeft gemaakt.
- `Beveiligingscode controleren`, voor iedereen behalve jezelf. Dit toont de 60 cijfers om te vergelijken met de cijfers op de telefoon van de ander, en een QR-code die de telefoon van de ander kan scannen. `Code kopiëren` kopieert de cijfers.
- `Berichtgeschiedenis verzenden`, voor iemand die de afgelopen 30 dagen is toegetreden en de geschiedenis nog niet heeft gekregen, als jij beheerder bent of de groep alle leden de geschiedenis laat delen. De persoon krijgt hoogstens 100 berichten uit de 30 dagen voor de toetreding. whatSnap vraagt eerst om bevestiging en vertelt hoeveel berichten de persoon krijgt.
- `Lidtag bewerken`, bij je eigen naam. Dit gaat naar het vak `Je lidtag in deze groep`.

## Oproepen
Om te bellen, open je een chat en gebruik je `Oproep` of `Video-oproep`. Je kunt ook bellen vanuit het onderdeel Oproepen, of op `Enter` drukken op een oproep in de lijst Berichten.

Als je iemand belt, toont het oproepvenster de naam van de persoon die je belt en het telefoonnummer, als whatSnap dat kent. Daaronder staat hoe het met de oproep gaat, net als in WhatsApp: `Bellen...` tot de telefoon van de ander de oproep ontvangt, dan `Gaat over...`, en `Verbinden...` als er wordt opgenomen.

Als er een oproep binnenkomt, wordt het oproepvenster geopend en speelt whatSnap de beltoon af. Druk op `Alt+Shift+Y` om op te nemen, of op `Alt+Shift+N` om te weigeren. Deze twee sneltoetsen werken vanuit alle programma's, maar alleen terwijl er een oproep overgaat. Als een ander programma er een van gebruikt, meldt whatSnap dat. `Sluiten` (of `Escape`) sluit het oproepvenster en zet de beltoon stil, maar de oproep blijft overgaan: een balk boven aan het hoofdvenster biedt dan `Oproepvenster openen`, `Opnemen` en `Weigeren`. Als een oproep eindigt, blijft het oproepvenster staan met `Terugbellen` en `Sluiten`.

Als iemand belt terwijl je al in een oproep bent, wordt die oproep niet geweigerd: whatSnap zegt wie er belt en speelt de wisselgesprektoon af (twee korte piepjes). De focus blijft waar hij was. Het vak met oproepinfo vermeldt de wachtende oproep onder je huidige, met de naam en het nummer van de beller. Het oproepvenster toont dan `Oproep beëindigen en opnemen`, `Wachtende oproep weigeren`, `Wachtende oproep stilzetten` (stopt de toon, maar bij de beller blijft het overgaan) en `(naam) stilzetten tot deze oproep eindigt` (houdt ook verdere oproepen van die persoon stil tot je huidige oproep eindigt). `Alt+Shift+Y` en `Alt+Shift+N` beantwoorden of weigeren de wachtende oproep. Als je huidige oproep eerst eindigt, gaat de wachtende oproep over als een gewone oproep. Als de beller het opgeeft, vertelt whatSnap dat je de oproep hebt gemist. Stilgezette, geweigerde en gemiste wachtende oproepen blijven op het tabblad Oproepen staan. Een stilgezette oproep wordt nog steeds gemeld, maar zachter, en de knoppen ervan worden nog steeds getoond. Er kan maar één oproep wachten; een derde beller hoort dat je in gesprek bent. De instellingen voor Wisselgesprek staan op het tabblad Meldingen.

Het oproepvenster heeft deze knoppen:

- `Microfoon dempen`
- `Camera inschakelen`
- `Scherm delen`
- `Apparaatinstellingen`
- `Deelnemer toevoegen`
- `Hand opsteken`
- `Reageren...`
- `Oproep beëindigen`

In het oproepvenster schakelt `Ctrl+Shift+V` de camera in of uit, start of stopt `Ctrl+Shift+S` het delen van je scherm, dempt `Ctrl+Shift+M` je microfoon of heft het dempen op, en opent of sluit `Ctrl+Shift+D` de apparaatinstellingen. In een oproep met een bedrijf dat een keuzemenu heeft, druk je op die toets van het menu door in het oproepvenster een cijfer, `*` of `#` te typen. Bij Instellingen, Invoer en uitvoer begint met `Microfoon standaard dempen bij het starten van of deelnemen aan oproepen` elke oproep gedempt. `Alle geluidsbewerking in oproepen uitschakelen` verzendt je microfoon precies zoals hij is en speelt de ander zonder verbetering af (dit werkt meteen, ook tijdens een oproep, en Annuleren of Escape maakt het ongedaan). `Stereo verzenden in oproepen (experimenteel)` verzendt links en rechts apart terwijl je het geluid van je scherm deelt, of vanaf een stereomicrofoon terwijl alle geluidsbewerking uit staat (alleen andere whatSnap-gebruikers horen het in stereo; de eigen apps van WhatsApp spelen het in mono af). `Veelgebelde contacten tonen op het tabblad Oproepen` verbergt of toont die lijst. Als je je scherm met geluid deelt, wordt het geluid zachter gezet terwijl je praat, zoals WhatsApp dat doet, zodat je er bovenuit te horen bent. In het hoofdvenster en in het oproepvenster dempt `Ctrl+M` je microfoon of heft het dempen op, en beëindigt `Ctrl+W` de oproep.

In een groepsoproep toont de lijst Personen wie er in de oproep zit en vermeldt die wanneer iemand gedempt is. Net als in WhatsApp kan iedereen in een groepsoproep met `Dempen` de geselecteerde persoon dempen; de knop is grijs als die al gedempt is. `Verwijderen` is er alleen in een oproep via een oproeplink die jij hebt gemaakt of waarvan je beheerder bent. Als je iemand selecteert die niet in de oproep zit, bijvoorbeeld omdat die de oproep heeft gemist of geweigerd, belt `Laten overgaan` die persoon opnieuw. Zolang het bij iemand nog overgaat, stop je dat met dezelfde knop. In een oproep via een oproeplink die jij hebt gemaakt, laat `Nieuwe deelnemers goedkeuren` mensen wachten tot je ze toelaat. Gebruik voor elke persoon `Toelaten` of `Niet toelaten`. Je kunt in het oproepvenster ook je microfoon, luidspreker en camera kiezen.

### Oproepen verwijderen
Selecteer in het onderdeel Oproepen een oproep onder Recente oproepen en druk op `Delete`, of open het contextmenu ervan en kies `Oproep verwijderen`. Om al je oproepen te verwijderen, kies je `Oproepgeschiedenis wissen...` in hetzelfde menu. whatSnap verwijdert een oproep op dezelfde manier als WhatsApp Web, dus de oproep wordt ook op je andere gekoppelde apparaten verwijderd.

### Oproeplinks
- `Oproepen -> Oproeplink maken...` maakt een link waarmee iedereen aan een oproep kan deelnemen. In het venster Oproeplink laat `Nieuwe deelnemers goedkeuren` mensen wachten tot je ze toelaat, net als in WhatsApp Web.
- `Oproepen -> Deelnemen via oproeplink...` neemt via een link deel aan een oproep.
- Net als bij WhatsApp Web krijg je een melding als iemand via jouw link deelneemt aan een oproep, of wacht tot je die persoon toelaat.

## Status
Het onderdeel Status toont de statusupdates van je contacten, één rij per persoon, net als WhatsApp Web. Je eigen updates staan vooraan, als `Mijn status`. Dan volgen de koppen `Recent` (mensen met updates die je nog niet hebt gezien), `Bekeken` en `Gedempt`. Een rij vermeldt hoeveel updates de persoon heeft geplaatst, hoeveel er nieuw zijn en de tijd van de nieuwste. Bij iemand met één update wordt die update getoond, zoals eerder.

Druk op `Enter` op een rij om de statusviewer te openen. De viewer begint bij de eerste update van die persoon die je nog niet hebt gezien en speelt de updates na elkaar af. Na de laatste update van een persoon gaat hij verder met de volgende persoon in hetzelfde deel van de lijst. `Mijn status` speelt alleen je eigen updates af.

| Toets | Actie |
|---|---|
| `Pijl-links` | Naar de vorige update gaan. |
| `Pijl-rechts` | Naar de volgende update gaan. |
| `Spatie` | Pauzeren of doorgaan. |
| `H` | De update leuk vinden met een hartje, of dat ongedaan maken. `Alt+L` doet hetzelfde. |
| `Escape` | De viewer sluiten. |

In de viewer kun je een update leuk vinden, beantwoorden en erop reageren, de chat openen en de persoon dempen. `Leuk vinden` stuurt een groen hartje dat alleen degene ziet die de update heeft geplaatst, net als de knop in WhatsApp Web. De andere emoji sturen een antwoord naar de chat met die persoon. Bij je eigen updates kun je zien wie ze heeft bekeken en kun je ze verwijderen. Het contextmenu van een rij heeft dezelfde acties. Als je meer dan één update hebt, vragen `Bekeken door...` en `Verwijderen...` bij `Mijn status` welke update je bedoelt.

Als WhatsApp kanaalstatussen voor je account inschakelt, komen de statusupdates van de kanalen die je volgt na de personen, één rij per kanaal, met `(channel)` achter de naam. Ze tonen hun tekst en bijschriften.

Om een status te plaatsen, gebruik je `Statusupdate plaatsen...` en kies je tekst, foto of video, of spraak, of gebruik je `Foto/video als status plaatsen...`. Een spraakstatus neem je op in een eigen venster: druk op `Opnemen`, spreek hoogstens 30 seconden, druk op `Stoppen`, kies eventueel een achtergrondkleur en dan `Status plaatsen` (of `Ctrl+Enter`). WhatsApp Web kan geen spraakstatussen plaatsen, dus whatSnap verzendt ze zoals de telefoon dat doet.

## Kanalen en community's
- Het onderdeel Kanalen toont de kanalen die je volgt. Gebruik `Kanalen zoeken...` om kanalen te zoeken en `Kanaal maken...` om er zelf een te maken.
- Het onderdeel Community's toont je community's. Open de informatie over een community om de groepen ervan te zien en er lid van te worden.

## Videospeler
Video's en de statusviewer gebruiken de videospeler van whatSnap. Deze toetsen werken in de speler:

| Toets | Actie |
|---|---|
| `K` of `Spatie` | Afspelen of pauzeren. |
| `J` | 10 seconden terugspoelen. |
| `L` | 10 seconden vooruitspoelen. |
| `M` | Dempen of het dempen opheffen. |
| `T` | De huidige tijd melden. |

Op de schuifregelaar Positie verplaatsen de pijltoetsen 5 seconden en `Page Up` en `Page Down` 30 seconden, en gaan `Home` en `End` naar het begin of het einde. Op de schuifregelaar Volume wijzigen de pijltoetsen het volume met 10%.

## Verbinding
whatSnap meldt wanneer de verbinding met WhatsApp wegvalt en wanneer er weer verbinding is. Om het meteen opnieuw te proberen, druk je op `F5` (`Account -> Nu opnieuw verbinden`).

## Zichtbaarheid van het venster en het systeemvak
- Als `Een pictogram in het systeemvak tonen` aan staat, verbergt het sluiten van het venster whatSnap in het systeemvak. whatSnap blijft berichten en oproepen ontvangen.
- Het systeemvakpictogram vertelt je het aantal ongelezen berichten. Het menu ervan heeft twee items:
  - `whatSnap openen`
  - `Afsluiten`
- Er draait maar één exemplaar van whatSnap. Als je de app nog eens start, komt het geopende exemplaar naar voren.

## Instellingen
Om de instellingen te openen, druk je op `Ctrl+,` (`Account -> Instellingen...`). Sommige instellingen worden gesynchroniseerd met WhatsApp op je telefoon en je andere gekoppelde apparaten. Die kun je pas wijzigen als whatSnap ze van WhatsApp heeft ontvangen.

De instellingen hebben negen tabbladen: Algemeen, Account en profiel, Privacy, Chats, Meldingen, Persoonlijke voorkeuren, Toegankelijkheid, Invoer en uitvoer, en Opslag en media. Elk tabblad groepeert de instellingen onder korte koppen.

### Tabblad Algemeen
- `whatSnap starten wanneer Windows start`: whatSnap start dan op de achtergrond zonder het venster te openen. De app maakt verbinding, synchroniseert en geeft meldingen zoals gewoonlijk; open hem via het pictogram in het systeemvak of door whatSnap nog eens te starten.
- `Een pictogram in het systeemvak tonen; sluiten minimaliseert daarnaartoe`
- `Gemaximaliseerd starten`
- `Op updates controleren wanneer whatSnap start`
- `Uitgebreide backendlogboeken, om verbindingsproblemen op te lossen`: de wijziging geldt vanaf de volgende keer dat whatSnap start.
- `Sneltoetsen...`
- `whatSnap toevoegen aan het Windows-menu Delen...`
- `Back-up van instellingen maken...`, `Instellingen herstellen...` en `Alle standaardinstellingen herstellen...`

### Tabblad Account en profiel
- `Profielfoto wijzigen...` en `Profielfoto verwijderen...`
- `Weergavenaam`
- `Info`, met `Info wissen na`.
- `Telefoonnummer`
- `Gebruikersnaam`: wordt getoond zodra WhatsApp gebruikersnamen voor je account inschakelt. `Gebruikersnaam maken...` of `Gebruikersnaam wijzigen...` controleert elke naam terwijl je typt en meldt of hij vrij is. `Gebruikersnaam verwijderen...` verwijdert hem. Met `Gebruikersnaamsleutel toevoegen...`, `Gebruikersnaamsleutel wijzigen...` en `Gebruikersnaamsleutel verwijderen...` beheer je de sleutel die mensen zonder je nummer nodig hebben om je via je gebruikersnaam een bericht te sturen. Een gereserveerde gebruikersnaam, of een die aan een gekoppeld account vastzit, kan alleen op je telefoon worden gewijzigd. Mensen die je nummer niet hebben opgeslagen, zien je gebruikersnaam in plaats daarvan, en de gebruikersnamen van contacten worden op dezelfde manier getoond in chats, contactinfo en ledenlijsten van groepen.
- `Beveiligingsmeldingen tonen`: in een chat vermelden wanneer de beveiligingscode van een contact verandert.
- `Gekoppelde accounts`: je accounts, met `Wisselen`, `Account toevoegen...`, `Hernoemen...`, `Meldingen...` en `Verwijderen...`. Zie [Meerdere accounts](#meerdere-accounts).
- `Actief account uitloggen...`: logt het account op het scherm uit bij WhatsApp op deze computer, net als `Account -> Uitloggen...`. Er wordt eerst om bevestiging gevraagd.

### Tabblad Privacy
- `Standaardtimer voor berichten in nieuwe chats`
- `Wie kan zien wanneer ik voor het laatst gezien ben`
- `Wie kan zien wanneer ik online ben`
- `Wie kan mijn profielfoto zien`
- `Wie kan mijn info zien`
- `Leesbevestigingen`: als dit uit staat, verzend en ontvang je geen leesbevestigingen. In groepen worden leesbevestigingen altijd verzonden.
- `Kiezen wie mijn statusupdates kan zien...`
- `Wie kan mij aan groepen toevoegen`
- `Onbekende bellers stilzetten`
- `IP-adres beschermen in oproepen`: oproepen gaan altijd via de servers van WhatsApp, zodat de ander je IP-adres niet kan zien. Dit is dezelfde schakelaar als op je telefoon en in WhatsApp Web.
- Chatvergrendeling: `Chats opnieuw vergrendelen na inactiviteit van`, `Chats opnieuw vergrendelen wanneer whatSnap wordt geminimaliseerd of verborgen`, `Meldingen geven over berichten in vergrendelde chats terwijl ze vergrendeld zijn` en `De knop Vergrendelde chats altijd tonen, ook als vergrendelde chats op de telefoon verborgen zijn`.
- `Linkvoorbeelden uitschakelen`: links die je verzendt hebben geen voorbeeld, op al je apparaten.
- `Geblokkeerde contacten beheren...`: dezelfde lijst als `Geblokkeerde contacten...` in het menu. Hij wordt boven op de instellingen geopend.

De keuzes voor de instellingen die met "Wie kan" beginnen zijn Iedereen, Mijn contacten, Mijn contacten behalve... en Niemand. Als je Mijn contacten behalve... selecteert, kies je de contacten met de knop eronder.

### Tabblad Chats
- `Enter is verzenden`
- `Telefoonnummers in groepen verbergen`: als iemand in een groep geen opgeslagen naam en geen WhatsApp-profielnaam heeft, zegt whatSnap `Onbekend lid` in plaats van het telefoonnummer voor te lezen. Dit geldt voor berichten, antwoorden, de chatlijst en meldingen. Het staat standaard uit. Bij mensen met een profielnaam wordt altijd die naam getoond.
- `Een letter typen in de berichtenlijst begint een bericht`: de lettertoetsen van de lijst Berichten vereisen dan `Alt`.
- `Mijn plek in de berichtenlijst behouden in plaats van naar het nieuwste bericht te springen`: als je een bericht verzendt of verwijdert, blijft de lijst waar je was. Als je een chat verlaat en weer opent, gaat whatSnap terug naar het bericht waar je was, tenzij je op het nieuwste bericht stond of er sindsdien nieuwe berichten zijn binnengekomen; dan ga je nog steeds naar het eerste ongelezen bericht. De plekken worden onthouden tot whatSnap sluit.
- `Page Up en Page Down in de chatlijst en berichtenlijst verplaatsen met`: één scherm (de standaard), of 5, 10, 20 of 50 items.
- `Chats openen in het berichtvak in plaats van in de berichtenlijst`: standaard uit.
- `Pijl-omhoog in een leeg berichtvak bewerkt je laatste bericht`: standaard aan.
- `Tekst tijdens het typen vervangen door emoji`, en `Tekst vervangen door emoji: uitleg bekijken...` voor de volledige lijst.
- `Druk op Ctrl+1 tot en met Ctrl+0 bij een bericht om met je snelle reacties te reageren`: standaard aan.
- `Een knop Reacties bekijken na berichten tonen in de Tab-volgorde`: standaard aan.
- `Binnenkomende reacties in de geopende chat melden`: standaard aan.
- `Hoe reacties in chats worden voorgelezen`: aantallen in groepen met 4 of meer reacties (de standaard), altijd aantallen, of altijd elke persoon.
- `Snelle reacties aanpassen (Ctrl+1 tot en met Ctrl+0)...`: kies de emoji voor elke toets.
- `Het volgende spraakbericht automatisch afspelen`
- `De knop Spraakbericht afspelen na de berichten tonen`: standaard aan. Als dit uit staat, slaat `Tab` vanuit de lijst Berichten de knop over, en `Enter` op een spraakbericht speelt het nog steeds af. Alleen deze knop wordt verborgen; knoppen zoals `Downloaden` blijven.
- `Standaardafspeelsnelheid`
- `Terug- en vooruitspoelen in spraakberichten met`: van 2 seconden tot 1 minuut. Standaard 5 seconden.
- `Spraakberichten transcriberen met een onlinedienst voor spraak-naar-tekst`, met `Serveradres`, `API-sleutel`, `Model` en `Gesproken taal`. Standaard uit. Zie [Spraakberichten transcriberen](#spraakberichten-transcriberen).
- `Spelling controleren in het berichtvak`
- `Melden wanneer een woord dat je typt verkeerd gespeld is`
- `Volgende statusupdate automatisch afspelen`
- Nieuwe chat en contacten: `Telefoonnummers van opgeslagen contacten verbergen`, `De info (status) van contacten tonen in Nieuwe chat`, `Tijdens het typen automatisch controleren of niet-opgeslagen telefoonnummers op WhatsApp zitten` en `Recente chats bovenaan zetten in Nieuwe chat`.

### Tabblad Meldingen
- `Berichtmeldingen`
- `Voorbeelden tonen`: de berichttekst in meldingen tonen.
- `Reactiemeldingen`
- `Geluiden bij ontvangst`
- `Meldingstoon voor berichten`: `Standaard`, `Waarschuwing 1` tot en met `Waarschuwing 10`, of `Eigen geluidsbestand`. Elke toon wordt afgespeeld als je hem kiest. Voor een eigen bestand druk je op Tab om bij de knop `Bestand voor berichttoon kiezen...` erna te komen. Een eigen toon wordt hoogstens 10 seconden afgespeeld en wordt niet gedeeld met je andere computers.
- `Geluiden bij verzenden`
- `Groepsmeldingen`
- `Groepsgeluiden`
- `Meldingstoon voor groepen`
- `Oproepmeldingen`
- `Geluid bij inkomende oproepen`: de beltoon afspelen bij inkomende oproepen.
- `Beltoon voor oproepen` en `Beltoon voor groepsoproepen`: `WhatsApp`, de beltonen die bij Windows horen (`Windows Ring 1` tot en met `10` en `Windows Alarm 1` tot en met `10`), of `Eigen geluidsbestand`, met na elk een knop om een bestand te kiezen. De beltoon wordt herhaald tot je opneemt of de oproep stopt. Als je er een kiest, wordt er een kort stukje afgespeeld.
- `Meldingen voor wisselgesprekken`: een melding tonen wanneer iemand belt terwijl je in een oproep bent.
- `Geluid voor wisselgesprekken`: de wisselgesprektoon afspelen.
- `Herhaalde oproepen stilzetten`: als iemand van wie je de wachtende oproep hebt geweigerd of gemist tijdens dezelfde oproep opnieuw belt, geen toon afspelen en geen melding tonen. Standaard aan.
- `Geen berichtgeluid terwijl Niet storen van Windows, een spel op volledig scherm of een presentatie actief is`

Hoe accounts die niet op het scherm staan je waarschuwen, stel je per account in via het dialoogvenster Accounts.

### Tabblad Persoonlijke voorkeuren
- `Thema kiezen`: Systeemstandaard, Licht of Donker. Systeemstandaard volgt de lichte of donkere modus van Windows. Als hoog contrast in Windows aan staat, gebruikt whatSnap in plaats daarvan die kleuren. Als je hoog contrast in- of uitschakelt terwijl whatSnap geopend is, biedt de app aan opnieuw te starten zodat de kleuren meeveranderen.
- `Taal kiezen`
- `Tijdnotatie`
- `Veelgebelde contacten tonen op het tabblad Oproepen`
- `Een knop tonen in Nieuwe chat om Meta AI een bericht te sturen`
- `Sjabloon voor venstertitel` en `Sjabloon voor chatlijst`. Zie Sjablonen hieronder.
- `Standaardsjablonen herstellen`

#### Sjablonen
Sjablonen bepalen wat de venstertitel en elke rij van de chatlijst zeggen, en in welke volgorde. Ze gebruiken de syntaxis van [Jinja2](https://jinja.palletsprojects.com/en/stable/templates/), net als die van Fedra.

- Bewerk de velden `Sjabloon voor venstertitel` en `Sjabloon voor chatlijst`.
- Om beide terug te zetten naar de ingebouwde sjablonen, selecteer je `Standaardsjablonen herstellen`.

whatSnap past het sjabloon voor de chatlijst op elke chat toe telkens als de lijst verandert, en het sjabloon voor de venstertitel telkens als de titel verandert. Als een sjabloon een syntaxisfout bevat, vertelt `OK` wat er mis is en blijven de instellingen open. Als je een veld leegmaakt, wordt het ingebouwde sjabloon gebruikt.

##### Beschikbare variabelen

| Variabele | Waarde |
|---|---|
| `{{ name }}` | Naam van de chat. Alleen in het sjabloon voor de chatlijst. |
| `{{ tags }}` | Labels van de chat, bijvoorbeeld dat hij is vastgezet of gedempt, of leeg. Alleen in het sjabloon voor de chatlijst. |
| `{{ unread }}` | Bijvoorbeeld `2 ongelezen berichten, 1 vermelding`, of leeg. Alleen in het sjabloon voor de chatlijst. |
| `{{ time }}` | Tijd van het laatste bericht, bijvoorbeeld `10:02` of `Gisteren`, of leeg. Alleen in het sjabloon voor de chatlijst. |
| `{{ message }}` | Het laatste bericht, met `Jij:` of in een groep de naam van de afzender, of je concept als `Concept:` met de tekst ervan, of leeg. Alleen in het sjabloon voor de chatlijst. |
| `{{ app }}` | Naam van de app, `whatSnap`. Alleen in het sjabloon voor de venstertitel. |
| `{{ chat }}` | Naam van de geopende chat, of leeg. Alleen in het sjabloon voor de venstertitel. |
| `{{ account }}` | Naam van het account op het scherm als je er meer dan één gebruikt, of leeg. Alleen in het sjabloon voor de venstertitel. |
| `{{ unread_elsewhere }}` | Bijvoorbeeld `3 ongelezen chats in andere accounts`, of leeg. Alleen in het sjabloon voor de venstertitel. |

##### Voorwaarden

Om tekst alleen te tonen als een variabele niet leeg is, gebruik je een `{% if %}`-blok:

```
{% if unread %}, {{ unread }}{% endif %}
```

##### Ingebouwde sjablonen

Chatlijst:

```
{{ name }}{% if tags %} {{ tags }}{% endif %}{% if unread %} | {{ unread }}{% endif %}{% if time %} | {{ time }}{% endif %}{% if message %} | {{ message }}{% endif %}
```

Venstertitel:

```
{% if chat %}{{ chat }} - {% endif %}{% if account %}{{ account }} - {% endif %}{{ app }}{% if unread_elsewhere %} - {{ unread_elsewhere }}{% endif %}
```

##### Voorbeelden

De naam van de chat, dan het laatste bericht en dan de tijd:

```
{{ name }}{% if message %}, {{ message }}{% endif %}{% if time %}, {{ time }}{% endif %}{% if unread %}, {{ unread }}{% endif %}
```

Een venstertitel zonder de geopende chat:

```
{% if account %}{{ account }} - {% endif %}{{ app }}{% if unread_elsewhere %} - {{ unread_elsewhere }}{% endif %}
```

### Tabblad Toegankelijkheid
- `Berichten in de geopende chat voorlezen`: elke chat kan hiervan afwijken via de eigen meldingsinstellingen of met `Alt+L`.
- `Melden wanneer iemand aan het typen is`
- `Melden wanneer iemand een spraakbericht opneemt`

### Tabblad Invoer en uitvoer
- `Microfoon (oproepen en spraakberichten)`
- `Spraakberichten opschonen`: achtergrondgeluid verwijderen en het volume gelijkmatig maken, zoals WhatsApp Web dat doet.
- `Spraakberichten in stereo verzenden`: de opname van een stereomicrofoon in stereo houden. Standaard uit, omdat iPhones spraakberichten in stereo mogelijk niet afspelen.
- `Camera (video-oproepen)`
- `Luidspreker voor waarschuwingen en spraakberichten`: wordt gebruikt voor meldingsgeluiden, berichttonen en spraakberichten.
- `Luidspreker voor oproepen`, met `Luidspreker voor oproepen testen`.
- `Microfoon standaard dempen bij het starten van of deelnemen aan oproepen`
- `Alle geluidsbewerking in oproepen uitschakelen`
- `Stereo verzenden in oproepen (experimenteel)`
- `Experimenteel: de camera aan laten tijdens het delen van het scherm`: de wijziging geldt vanaf de volgende oproep.

### Tabblad Opslag en media
- `Foto's automatisch downloaden`
- `Audio automatisch downloaden`
- `Video's automatisch downloaden`
- `Documenten automatisch downloaden`
- Spraakberichten worden altijd gedownload. Andere media worden alleen automatisch gedownload van contacten en uit chats waarin je hebt geschreven.
- `Downloadkwaliteit voor foto's en video's die in HD zijn verzonden`: Standaardkwaliteit of HD-kwaliteit. Mensen kunnen een foto of video in HD verzenden; met HD-kwaliteit downloadt whatSnap de HD-versie in plaats van de standaardversie.
- `Uploadkwaliteit van media`: Standaardkwaliteit of HD-kwaliteit.
- `Map met mediacache openen...` en `Mediacache wissen...`

## Sneltoetsen
Je kunt de sneltoetsen in de onderstaande tabellen wijzigen met `Sneltoetsen...` op het tabblad Algemeen van de instellingen. Het dialoogvenster heeft een tabblad voor elk menu en een tabblad Berichten voor de toetsen van de lijst Berichten. Je kunt een nieuwe sneltoets instellen, een sneltoets verwijderen of de standaard weer instellen.

### Vaste toetsen
Deze toetsen kun je niet wijzigen:

- `Tab` en `Shift+Tab`: tussen de besturingselementen bewegen.
- `Pijl-omhoog`, `Pijl-omlaag`, `Page Up`, `Page Down`, `Home` en `End`: door een lijst bewegen.
- `Enter`: het geselecteerde item openen.
- `Escape`: in het zoekveld van de chatlijst de zoekopdracht wissen. In de chatlijst met een nog actieve zoekopdracht: die wissen. Bij het zoeken in de geopende chat: het zoeken sluiten. Terwijl je een bericht beantwoordt: het citaat verwijderen. Anders de chat of een dialoogvenster sluiten.
- `Ctrl+C` en `Ctrl+V`: kopiëren en plakken.
- `Shift+F10` of de contextmenutoets: het actiemenu openen.
- `Ctrl+Shift+Pijl-links` en `Ctrl+Shift+Pijl-rechts`: een onderdeel in de lijst Hoofdnavigatie verplaatsen.

### Standaardsneltoetsen

| Actie | Menu | Standaard |
|---|---|---|
| Instellingen... | Account | `Ctrl+,` |
| Accounts... | Account | `Ctrl+Shift+A` |
| Nu opnieuw verbinden | Account | `F5` |
| Chats | Ga naar | `Alt+1` |
| Oproepen | Ga naar | `Alt+2` |
| Status | Ga naar | `Alt+3` |
| Berichten met ster | Ga naar | `Alt+4` |
| Gearchiveerde chats | Ga naar | `Alt+5` |
| Community's | Ga naar | `Alt+6` |
| Kanalen | Ga naar | `Alt+7` |
| Nieuwe chat | Chats | `Ctrl+N` |
| Nieuwe groep | Chats | `Ctrl+Shift+N` |
| Zoeken | Chats | `Ctrl+/` |
| Chatinfo | Gesprek | `Alt+I` |
| Spraakoproep | Gesprek | `Alt+Shift+A` |
| Video-oproep | Gesprek | `Alt+Shift+V` |
| Bijlage toevoegen | Gesprek | `Alt+A` |
| Naar het berichtveld | Gesprek | `Alt+E` |
| Naar de berichtenlijst | Gesprek | `Alt+M` |
| Chatstatus melden | Gesprek | `Alt+T` |
| Nieuwe berichten voorlezen | Gesprek | `Alt+L` |
| Emoji... | Gesprek | `Alt+Shift+E` |
| Stickers... | Gesprek | `Alt+Shift+S` |
| Volgende spelfout | Gesprek | `F7` |
| Zoeken in chat | Gesprek | `Ctrl+Shift+F` |
| Bericht plannen... | Gesprek | `Ctrl+Shift+T` |
| Geplande berichten... | Gesprek | `Ctrl+Shift+K` |
| Chat dempen | Gesprek | `Ctrl+Shift+M` |
| Chat archiveren | Gesprek | `Ctrl+Shift+E` |
| Chat vastzetten | Gesprek | `Ctrl+Shift+P` |
| Chat vergrendelen | Gesprek | `Ctrl+L` |
| Als ongelezen markeren | Gesprek | `Ctrl+Shift+U` |
| Ster toevoegen aan bericht | Gesprek | `Alt+8` |
| Opname starten | Geen | `Ctrl+Shift+R` |
| Opname pauzeren | Geen | `Alt+P` |
| Voorbeeld van spraakbericht afspelen/pauzeren | Geen | `Alt+Shift+P` |
| Spraakopname weggooien | Geen | `Alt+D` |
| Spraakbericht verzenden | Geen | `Ctrl+Enter` |
| Dempen aan of uit | Oproepen | `Ctrl+M` |
| Oproep beëindigen | Oproepen | `Ctrl+W` |
| Inkomende oproep beantwoorden | Oproepen, globaal | `Alt+Shift+Y` |
| Inkomende oproep weigeren | Oproepen, globaal | `Alt+Shift+N` |
| Alleen de status en tijd uitspreken | Berichten | `T` |
| Beantwoorden | Berichten | `R` |
| Bewerken | Berichten | `E` |
| Ster toevoegen of verwijderen | Berichten | `S` |
| Doorsturen | Berichten | `F` |
| Stemmen in poll | Berichten | `V` |
| Verwijderen | Berichten | `Delete` |
| Spraakbericht: terugspoelen | Berichten | `J` |
| Spraakbericht: vooruitspoelen | Berichten | `L` |
| Spraakbericht: stoppen | Berichten | `Shift+Spatie` |
| Spraakbericht: langzamer | Berichten | `[` |
| Spraakbericht: sneller | Berichten | `]` |
| Spraakbericht: transcriberen | Berichten | `X` |
| Berichtinfo | Berichten | `I` |
| Het bestand opslaan als | Berichten | `Ctrl+S` |
| Het bestand downloaden | Berichten | `D` |
| Privé beantwoorden | Berichten | `P` |
| Opnieuw verzenden | Berichten | `Ctrl+R` |
| Een link kopiëren | Berichten | `Ctrl+Shift+C` |
| Selectiemodus aan of uit | Berichten | `Ctrl+Spatie` |
| Berichttekst bekijken | Berichten | `Shift+Enter` |
| Nieuwste bericht voorlezen tot en met 10e nieuwste bericht voorlezen | Gesprek | `Alt+Shift+1` tot en met `Alt+Shift+9`, en `Alt+Shift+0` voor het 10e |

De toetsen van de lijst Berichten werken alleen als de lijst de focus heeft. Ze vereisen precies de juiste combinatie. Zo beantwoordt `R` een bericht, maar `Ctrl+R` niet.

## Bestanden delen met whatSnap
- Selecteer bestanden in Verkenner en gebruik `Kopiëren naar -> whatSnap`. whatSnap vraagt naar welke chats je ze wilt verzenden. Je kunt hoogstens 5 chats selecteren en een bijschrift toevoegen.
- Om het Windows-menu Delen te gebruiken, selecteer je `whatSnap toevoegen aan het Windows-menu Delen...` op het tabblad Algemeen van de instellingen, of selecteer je de taak in het installatieprogramma. Een administrator moet dit één keer goedkeuren.

## Links
whatSnap opent `whatsapp://`-links, zoals de knoppen "Delen via WhatsApp" op webpagina's en `wa.me`-pagina's. Als een andere app, zoals WhatsApp voor Windows, deze links ook opent, selecteer je whatSnap in `Instellingen -> Apps -> Standaard-apps` van Windows.

## Gegevensmap
- whatSnap bewaart je sessie, berichten, media en instellingen in `%LOCALAPPDATA%\whatSnap`.
- De instellingen staan in `settings.json`. Ze zijn voor elk account hetzelfde.
- Elk account dat je na het eerste toevoegt, heeft een eigen map in `accounts`, met een eigen sessie, berichten en media. Alle accounts delen de map `logs`. De lijst met accounts staat in `accounts.json`.
- De logboeken staan in de map `logs`. whatSnap bewaart de logboeken van deze sessie en van de vorige sessie. Als je een probleem meldt, stuur deze logboeken dan mee voordat je whatSnap opnieuw start.

Als je whatSnap verwijdert, vraagt het verwijderprogramma of je je gegevens wilt verwijderen. Alleen de bestanden die whatSnap heeft gemaakt, worden verwijderd. Bestanden die je in andere mappen hebt opgeslagen, zoals Downloads, blijven staan.
