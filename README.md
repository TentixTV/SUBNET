<div align="center">

<img src="assets/brand/subnet-mark.png" width="120" alt="SUBNET Logo">

# SUBNET

**Die Chat-App für deine Leute: Nachrichten, Server, Anrufe und ganz viel Persönlichkeit. Deine Chats gehen mit dir mit, auf jeden PC.**

![Version](https://img.shields.io/badge/version-v0.4.061-7c4dff?style=flat-square)
![Phase](https://img.shields.io/badge/phase-alpha-ff5fa2?style=flat-square)
![v1.0](https://img.shields.io/badge/v1.0-Q2%202027-ffb547?style=flat-square)
![Plattform](https://img.shields.io/badge/plattform-Windows%20%7C%20macOS-2ec4d6?style=flat-square)
![Lizenz](https://img.shields.io/badge/lizenz-propriet%C3%A4r-8a849e?style=flat-square)
![Seit](https://img.shields.io/badge/seit-9.12.2026-2ec4d6?style=flat-square)
![Code](https://img.shields.io/badge/code-~50.000%20Zeilen-ff7fd6?style=flat-square)
![Solo](https://img.shields.io/badge/solo-projekt-7c4dff?style=flat-square)

[Die Idee](#die-idee) · [Pippa](#das-ist-pippa) · [Über das Projekt](#über-das-projekt) · [Funktionen](#funktionen) · [Changelog](#changelog) · [Woran ich arbeite](#woran-ich-gerade-arbeite) · [Roadmap](#roadmap) · [Entwickeln](#entwickeln)

</div>

![SUBNET](docs/readme/hero.webp)

> **Stand:** v0.4.061, Alpha. Die [Mac-Version](#macos-alpha-herunterladen) macht vorerst Pause. Die Version 1.0 ist für das **2. Quartal 2027** geplant.

## Die Idee

Ein Chat soll sich anfühlen wie ein Ort, an dem man gern ist, und trotzdem dir gehören. SUBNET ist deshalb
ein richtiges Programm mit eigenem Aussehen, eigenen Sounds und eigenem Maskottchen. Und deine
Chats sind auf jedem PC da, an dem du dich anmeldest.

| | |
|---|---|
| **Das Wichtige ist gratis** | Nachrichten, Anrufe, eigene Server, GIF-Profilbilder, Sticker und dein selbst gezeichneter Status kosten nie etwas. |
| **Unterwegs verschlüsselt** | Nachrichten verlassen deinen PC nur verschlüsselt. Kein anderer Nutzer kann mitlesen. |
| **Deine Chats gehören zu deinem Konto** | Anmelden, und alles ist wieder da: Chats, Bilder, Gruppen und Lesezeichen, auf jedem PC. |
| **Eine echte App** | Keine Webseite im Fenster, sondern ein eigenes Programm in Rust, das seine Oberfläche selbst über die Grafikkarte zeichnet. |
| **Viel Persönlichkeit** | 51 Abzeichen, 12 Farbthemen, ein Status zum Selberzeichnen und Pippa. |
| **Neun Sprachen** | Deutsch, Englisch, Niederländisch, Spanisch, Französisch, Polnisch, Türkisch, Russisch und Japanisch. Die Sprache wechselst du in den Einstellungen, ohne Neustart. |
| **Immer aktuell** | Updates kommen von selbst und sind signiert, damit niemand etwas unterschieben kann. |

![So kommt dein Chat an](docs/readme/schutz.webp)

**Ganz genau:**

- **Nachrichten** an Freunde und auf privaten Servern werden auf deinem PC verschlüsselt. Sie warten auf dem SUBNET-Server, bis sie beim anderen gespeichert sind.
- **Deine Chats** liegen als verschlüsselte Kopie bei deinem Konto auf dem SUBNET-Server, zusammen mit dem Schlüssel dazu. So sind sie auf jedem PC sofort da, auch nach einem neuen Passwort. Das heißt auch: Der Betreiber des Servers könnte diese Kopie technisch öffnen.
- **Dein Konto** liegt auf dem SUBNET-Server: Name, E-Mail-Adresse, Telefonnummer, Profil, Freundesliste und Guthaben. Sonst könntest du dich nicht auf einem zweiten PC anmelden. Das Passwort steht dort nur als Argon2id-Hash.
- **Öffentliche Server** sind öffentlich. Damit jeder mit einem Klick beitreten kann, hinterlegt der Inhaber den Schlüssel dafür beim SUBNET-Server.
- **Anrufe** gehen über eine verschlüsselte Verbindung durch den SUBNET-Server und werden nicht gespeichert. Ende-zu-Ende verschlüsselt sind sie noch nicht, genauso wie der Textchat bei "Finde deinen Teampartner".

![SUBNET in Zahlen](docs/readme/zahlen.webp)

## Das ist Pippa

<table>
<tr>
<td width="260" align="center"><img src="docs/readme/pippa.webp" width="240" alt="Pippa winkt"></td>
<td>

**Pippa** ist die Sprechblase aus dem SUBNET-Logo, nur lebendig: mit Ring, Locke, einem Stern und sehr viel guter Laune.

Pippa winkt, blinzelt, hüpft, schwitzt beim Lachen und wird auch mal rot vor Wut. Jede Stimmung hat eine
eigene Bewegung, und die App zeichnet sie live. Deshalb bleibt Pippa in jeder Größe scharf und läuft flüssig.

Du triffst Pippa im Stickerpaket, auf der Fiber-Seite, bei deinen Abos und in jedem Geschenk.

</td>
</tr>
</table>

![Alle 12 Pippa-Sticker](docs/readme/pippa-sticker.webp)

<div align="center"><sub>Hallo · Verliebt · LOL · Wow · Traurig · Müde<br>Party · Daumen hoch · Wütend · Cool · Danke · Hmm</sub></div>

## Über das Projekt

SUBNET ist ein Solo-Projekt. Ich baue es allein und zu etwa 90 % von Hand: Ideen, Design, Aufbau,
Texte, Sounds und Tests. KI nutze ich dabei nur als Hilfsmittel, so wie andere ein Nachschlagewerk oder
einen zweiten Blick nutzen, und nicht als Automat, der das Projekt für mich baut.

Die Alpha-Versionen sind Zwischenstände. Was hier steht, läuft schon in der App. Was noch fehlt, steht
unter [Woran ich gerade arbeite](#woran-ich-gerade-arbeite).

## Funktionen

[Freunde und Anrufe](#freunde-direktchats-und-anrufe) · [Server](#server-rollen-und-rechte) · [Chat](#chat-sticker-und-gifs) · [Profil und Abzeichen](#profil-status-und-abzeichen) · [Teampartner](#finde-deinen-teampartner) · [Fiber](#fiber-und-uplinks) · [Geschenke und Wallet](#geschenke-und-wallet) · [Aussehen und Ton](#aussehen-und-ton) · [Konto](#konto-start-und-updates) · [Sicherheit](#sicherheit-und-moderation)

### Freunde, Direktchats und Anrufe

![Freunde und Direktchats](docs/readme/freunde.webp)

**Freunde**

- Finden über die SUBNET-ID (zum Beispiel `1A2B-3C4D-5E6F-7A8B`) oder den Benutzernamen.
- Freundesliste mit Online, Alle, Ausstehend und Blockiert, dazu Nachrichtenanfragen mit Spamfilter.
- Jeder Freund hat eine **eigene große Karte** mit Banner, Bild und dem, was gerade läuft. Darüber zeigt **Gerade aktiv**, wer was spielt oder hört, mit Cover und laufender Zeitleiste.
- Nickname und Notiz pro Person, die nur du siehst.

**Direktchats und Gruppen**

- Das Profil steht gleich daneben: Status, Aktivität, Abzeichen und "Befreundet seit".
- Gruppen mit mehreren Freunden, weitere holst du mit dem Plus dazu.
- Rechtsklick auf einen Chat: anpinnen, stummschalten, anrufen, Notiz, IDs kopieren und mehr.

**Anrufe**

- Sprach- und Videoanrufe zwischen zwei PCs, mit eigenem Klingelton und einem ruhigeren Ton, wenn du selbst anrufst.
- Ist die Person offline, klingelt es, sobald sie online kommt. Verpasste Anrufe und die Dauer stehen im Chat.
- Schaust du woanders hin, bleibt oben eine kleine Leiste mit Zeit und Auflegen.

**Aktivität**

- Über 40 Spiele und alles aus **Steam** werden erkannt, wenn sie laufen, mit echtem Bild und Spielzeit. Bei **Minecraft** siehst du auch den Server mit seinem Bild. Spiel und Musik gleichzeitig geht auch.
- Dein Spotify-Song läuft als Blase im Dock, mit Cover und Zeitleiste. Du steuerst ihn direkt aus SUBNET.
- Deine Freunde sehen, was du gerade machst. Spiele und Musik lassen sich einzeln ausschalten, den Verlauf kannst du ausblenden oder löschen.

### Server, Rollen und Rechte

![Server, Rollen und Rechte](docs/readme/server.webp)

**Server im SUBNET Netzwerk**

- Leer anfangen oder mit einer Vorlage: Gaming, Freunde, Lerngruppe, Schulklub, Creator und Community, Musik.
- Alle Mitglieder sehen dieselben Kanäle, Rollen und Nachrichten, auf jedem PC.
- Einladen per Link oder direkt aus der Freundesliste.
- Unter **Entdecken** stehen öffentliche Server mit Banner, Beschreibung und Mitgliederzahl.
- Server können **verifiziert** oder **Partner** werden und tragen dann ihr Zeichen vor dem Namen.

**Kanäle**

- Text- und Sprachkanäle in Kategorien, mit der Maus verschiebbar. Kanäle und Kategorien gibt es auch privat.
- In Sprachkanälen redet ihr zu mehreren, mit grünem Rand beim Sprechen, Rauschfilter und Soundboard.
- Kanal-Menü mit Favoriten, Anpinnen, Stummschalten auf Zeit, eigenen Benachrichtigungen, Verschieben und Duplizieren.
- Einstellungen pro Kanal: Thema, Slow Mode, Sichtbarkeit (Standard, Spoiler, 18+) und Personenlimit.

**Rollen**

- Frei wählbare Farbe, eigene Gruppe in der Mitgliederliste, auf Wunsch für alle erwähnbar.
- **Server als Rolle ansehen** zeigt dir deinen Server so, wie ihn diese Rolle sieht.
- Die Mitgliederliste ist nach Rollen sortiert, mit den Abzeichen direkt hinter dem Namen.

![Rechte, die man versteht](docs/readme/rechte.webp)

**Moderation auf deinem Server**

- **AutoMod:** Links und fremde Einladungen sperren, Großbuchstaben, Wiederholungen, zu viele Erwähnungen, zu junge Konten und eigene Sperrwörter.
- Kick und Bann nur mit Begründung. Alles steht im Audit-Log, Banns lassen sich aufheben.
- Wer den Server erstellt hat, behält immer alle Rechte und kann ihn an jemand anderen weitergeben.

### Chat, Sticker und GIFs

![Chat, Sticker und GIFs](docs/readme/chat.webp)

- **Ein Fenster für alles:** GIFs mit Suche und Favoriten, das kostenlose Pippa-Paket und über 500 Emojis mit deutscher Suche.
- **Eigene Emojis** hochladen oder von emoji.gg holen.
- **Nachrichten** beantworten, weiterleiten, bearbeiten, mit Emojis darauf reagieren, vorlesen lassen, als ungelesen markieren, mit Lesezeichen oder Erinnerung versehen.
- **Bilder in Direktnachrichten:** Mit Strg+V landen sie zuerst als Vorschau im Textfeld. Dort kannst du sie als Spoiler verdecken, umbenennen oder entfernen, bevor sie rausgehen.
- **Formatierung:** `**fett**`, `*kursiv*`, `~~durchgestrichen~~` und `` `Code` ``.
- **Leises Tippen:** andere sehen nicht, dass du gerade schreibst.
- **Besondere Schriften** und Symbole kommen richtig an.
- **Link-Schutz:** gefälschte Marken-Adressen, Kurz-Links und Lockwörter bekommen eine Warnung, bevor sie sich öffnen. Geprüft wird auf deinem PC.

### Profil, Status und Abzeichen

![Profil, Status und Abzeichen](docs/readme/profil.webp)

**Profil**

- Profilbild und Banner als PNG, JPG, WEBP oder GIF, kostenlos für alle. Deine letzten sechs Bilder bleiben griffbereit.
- Großes Profil mit Über mich, gemeinsamen Freunden und Servern, Aktivität und einem **Board** für Lieblingsspiele.
- Verknüpfungen mit X, Spotify, Steam, Xbox, Twitch, YouTube, GitHub, Battle.net, Epic Games und Reddit.

**Status**

- Online, Beschäftigt, Nicht stören und Offline, jeweils für 15 Minuten bis "für immer".
- Der fünfte gehört dir: Im **Status-Studio** zeichnest du ihn selbst, Punkt für Punkt, mit bis zu 60 Bildern als Animation.
- Dazu ein Satz mit Emoji in einer Gedankenblase neben deinem Bild.

**Abzeichen**

<table>
<tr>
<td align="center"><img src="crates/subnet-native/ui/badges/alpha.png" width="72" alt="Alpha-Tester"><br><sub>Alpha-Tester</sub></td>
<td align="center"><img src="crates/subnet-native/ui/badges/supporter.png" width="72" alt="Early Supporter"><br><sub>Early Supporter</sub></td>
<td align="center"><img src="crates/subnet-native/ui/badges/tiers/fiber-4.png" width="72" alt="Fiber Gold"><br><sub>Fiber Gold</sub></td>
<td align="center"><img src="crates/subnet-native/ui/badges/tiers/fiber-9.png" width="72" alt="Fiber Opal"><br><sub>Fiber Opal</sub></td>
<td align="center"><img src="crates/subnet-native/ui/badges/tiers/age-5.png" width="72" alt="5. Jahr"><br><sub>Aetherblüte</sub></td>
<td align="center"><img src="crates/subnet-native/ui/badges/tiers/age-10.png" width="72" alt="10. Jahr"><br><sub>Gezeitenbaum</sub></td>
<td align="center"><img src="crates/subnet-native/ui/badges/verified.png" width="72" alt="Verifizierter Server"><br><sub>Verifiziert</sub></td>
<td align="center"><img src="crates/subnet-native/ui/badges/schwimmer.png" width="72" alt="Kleiner Schwimmer"><br><sub>Kleiner Schwimmer</sub></td>
</tr>
</table>

- **51 Abzeichen:** zehn Bäume für dein Konto-Alter, neun Fiber-Stufen von Grau bis Opal, 13 Uplink-Stufen, Bug Hunter in drei Stufen und die Abzeichen vom Team.
- Viele bewegen sich. Fährst du darüber, öffnet sich eine Karte mit Seltenheit, Fortschritt, dem Tag der nächsten Stufe und wie viele Leute es haben.
- Reihenfolge per Ziehen ändern, einzelne ausblenden.
- Team-Abzeichen vergibt nur der SUBNET-Server oder ein signierter Code. Fälschen geht nicht.

### Finde deinen Teampartner

Für eine Runde fehlt genau eine Person? Stell eine **Quest** ein: Spiel, Plattform, Sprache, Stil und wie du reden willst.

- Genau ein Mate pro Quest, und du entscheidest, wen du annimmst.
- Suche und Filter: nach Spiel, nur Text, erst Text, Voice oder mit Bounty.
- Ein ruhiger **1-on-1-Raum** und auf Wunsch ein eigener Sprachkanal nur für euch zwei.
- **Ruhe-Status:** Nur Text, kein Smalltalk, kurze Pause. Dein Mate sieht es, ohne dass du etwas erklären musst.
- Belohnungen in **Shards** liegen sicher in der Treuhand, bis ihr fertig seid. Danach kannst du deinen Mate loben.

### Fiber und Uplinks

![Fiber](docs/readme/fiber.webp)

Fiber ist Unterstützung. Nichts Wichtiges steckt dahinter, aber ein paar schöne Extras.

| | Fiber Classic | Fiber | Fiber Lifetime |
|---|:---:|:---:|:---:|
| Preis | 2,99 € im Monat | 7,99 € im Monat | 295,95 € einmalig |
| Eigene Emojis überall | ja | ja | ja |
| Abzeichen | eigenes | neun Stufen | eigenes |
| Eigene Emojis, Anzahl | 50 | 150 | 250 |
| Uplinks | | bald | 4, die für immer bleiben |
| Zweitkonto | ja | ja | ja |

- **Uplinks:** Damit linkst du einen Server. Ab 2, 7 und 14 Uplinks steigt er eine Stufe und trägt einen Kristall vor seinem Namen. Weitere Vorteile pro Stufe kommen noch.
- **Zweitkonto:** ein zweites echtes Konto, das sich Guthaben mit dem Hauptkonto teilt.

Echte Zahlungen starten erst mit dem offiziellen Start. Bis dahin gibt es Guthaben über Codes.

### Geschenke und Wallet

![Geschenke und Wallet](docs/readme/wallet.webp)

<table>
<tr>
<td width="220" align="center"><img src="docs/readme/pippa-geschenk.webp" width="200" alt="Pippa springt aus der Geschenkbox"></td>
<td>

- **Fiber verschenken**, für einen Monat oder ein Jahr, mit eigener Nachricht und Konfetti oder Sternenregen. Pippa springt direkt im Chat aus der Box.
- **Noch nicht eingelöst?** Dann kannst du das Geschenk zurücknehmen und bekommst dein Guthaben wieder.
- **Wallet-Karte** mit deinem Guthaben und deiner SUBNET-ID.
- **Codes** im Format `XXXX-XXXX-XXXX-XXXX` für Guthaben, Fiber, Uplinks oder Abzeichen.
- **Guthaben an Freunde senden:** erst nach drei Monaten Freundschaft und wenn beide ab 18 sind. Ausgezahlt wird nie.

</td>
</tr>
</table>

### Aussehen und Ton

![Aussehen und Ton](docs/readme/look.webp)

- **12 Farbthemen:** Mitternacht, Sakura, Tiefsee, Wald, Code Dunkel, Code Gedimmt, Zuckerwatte, Erdbeermilch, Lavendel, Minze, Pfirsich und Code Hell.
- **So, wie du es magst:** Textgröße, kompakter Modus, Abstände, hoher Kontrast und "Bewegung reduzieren".
- **Rauschunterdrückung:** Ein neuronales Netz filtert Lüfter, Tastatur und Straßenlärm, komplett auf deinem PC. Im Mikrofontest siehst du vorher und nachher.
- **Eigene Sounds** für Start, Nachrichten, Anrufe, Mikro und Ton, dazu ein Soundboard. Alles passt zusammen und klingt wie in einem echten Raum.

### Konto, Start und Updates

- **Überall anmelden:** Dein Konto geht auf jedem PC, und deine Chats kommen mit. Mehrere Konten bleiben gespeichert, du wechselst mit einem Klick.
- **Das Kino-Intro:** Beim ersten Start zeigt ein kurzer Film in 3D und mit eigener Musik, was SUBNET kann.
- **Der Start:** Der Stern aus dem Logo fliegt einmal um den Planeten und zeichnet dabei den Ring. Ein Klick überspringt es.
- **Sprache:** neun Sprachen, umgestellt wird sofort.
- **Updates** lädt SUBNET beim Start von selbst.
- **Im Hintergrund:** Nach dem Schließen läuft SUBNET unten rechts weiter, wenn du willst.
- **Installer** mit Verknüpfungen und sauberem Deinstallieren. Deine Daten bleiben dabei erhalten.

### Sicherheit und Moderation

- **Kontostatus in fünf Stufen:** Du siehst jede Verwarnung mit Grund und Datum, statt plötzlich vor einer Sperre zu stehen.
- **Melden** geht direkt in der App, das Team prüft.
- **Feedback & Bugs:** Fehler melden oder Ideen teilen, auf Wunsch mit Video. Für gute Funde gibt es das Bug-Hunter-Abzeichen.
- **Regeln und Datenschutz** stehen lesbar in der App.

## Changelog

Jede Version hat ihre eigene Seite, locker erklärt, mit Pfeilen zum Durchklicken. Oben das Neueste, unten das Älteste. **GROSS** markiert die großen Updates. Die Meilensteine mit Bildern und den ganzen Zeitstrahl gibt es im [Changelog](CHANGELOG.md).

| Version | Datum | Worum es geht |
|---|---|---|
| [**v0.4.061**](docs/changelog/v0.4.061.md) | 30.12.2026 | Der Kopieren-Hinweis ist überall ganz zu sehen |
| [**v0.4.060**](docs/changelog/v0.4.060.md) **GROSS** | 30.12.2026 | Chatten mit Stil, Profile zum Anklicken |
| [**v0.4.055**](docs/changelog/v0.4.055.md) | 29.12.2026 | SUBNET bekommt sein eigenes Gesicht |
| [**v0.4.054**](docs/changelog/v0.4.054.md) | 29.12.2026 | Account-Nummer unter Mein Konto |
| [**v0.4.053**](docs/changelog/v0.4.053.md) | 29.12.2026 | Neues Fiber-Logo, deine Account-Nummer |
| [**v0.4.052**](docs/changelog/v0.4.052.md) | 29.12.2026 | Ins Team bewerben, neuer Start |
| [**v0.4.051**](docs/changelog/v0.4.051.md) | 28.12.2026 | Intro ohne Halt, Staubring, Abzeichen festhalten |
| [**v0.4.050**](docs/changelog/v0.4.050.md) **GROSS** | 28.12.2026 | Neun Sprachen, neues Intro, neue Kristalle |
| [**v0.4.046**](docs/changelog/v0.4.046.md) | 28.12.2026 | Chats gehören zum Konto |
| [**v0.4.045**](docs/changelog/v0.4.045.md) | 25.12.2026 | SUBNET spricht Englisch |
| [**v0.4.044**](docs/changelog/v0.4.044.md) | 25.12.2026 | Das Kino-Intro |
| [**v0.4.043**](docs/changelog/v0.4.043.md) | 25.12.2026 | Flüssiges Licht und ein neuer Shop |
| [**v0.4.042**](docs/changelog/v0.4.042.md) | 25.12.2026 | Willkommen bei SUBNET |
| [**v0.4.041**](docs/changelog/v0.4.041.md) | 25.12.2026 | Klarere Anrufe |
| [**v0.4.040**](docs/changelog/v0.4.040.md) | 25.12.2026 | Banner und Licht in Bewegung |
| [**v0.4.039**](docs/changelog/v0.4.039.md) | 25.12.2026 | Aufgeräumt und abgesichert |
| [**v0.4.038**](docs/changelog/v0.4.038.md) | 22.12.2026 | Licht, Ränge und Codes für alle |
| [**v0.4.037**](docs/changelog/v0.4.037.md) | 22.12.2026 | Namen mit Stil und Erleuchtete Ideen |
| [**v0.4.016**](docs/changelog/v0.4.016.md) | 21.12.2026 | Geschenke, Streams und echte Funken |
| [**v0.4.015**](docs/changelog/v0.4.015.md) | 21.12.2026 | Ideen, Bilder und ein Visionär |
| [**v0.4.014**](docs/changelog/v0.4.014.md) | 21.12.2026 | Updates von selbst |
| [**v0.4.013**](docs/changelog/v0.4.013.md) | 21.12.2026 | Rubbeln wie echt |
| [**v0.4.012**](docs/changelog/v0.4.012.md) | 21.12.2026 | Fiber, Shop und Wunschliste |
| [**v0.4.011**](docs/changelog/v0.4.011.md) | 21.12.2026 | Große Momente |
| [**v0.4.010**](docs/changelog/v0.4.010.md) | 21.12.2026 | Dein Profil, wie du es willst |
| [**v0.4.009**](docs/changelog/v0.4.009.md) | 20.12.2026 | 18 neue Abzeichen, und jedes lebt auf seine Art |
| [**v0.4.008**](docs/changelog/v0.4.008.md) | 20.12.2026 | Anrufe gehen wieder, und Emojis haben Farbe |
| [**v0.4.007**](docs/changelog/v0.4.007.md) | 19.12.2026 | Eine neue Pippa, Fiber-Abzeichen und viel flüssiger |
| [**v0.4.006**](docs/changelog/v0.4.006.md) | 19.12.2026 | Updates kommen von selbst |
| [**v0.4.005**](docs/changelog/v0.4.005.md) | 19.12.2026 | Der Ring zeichnet sich selbst |
| [**v0.4.004**](docs/changelog/v0.4.004.md) | 19.12.2026 | Bäume, Hintergründe und ein neuer Start |
| [**v0.4.003**](docs/changelog/v0.4.003.md) | 18.12.2026 | Abzeichen ohne Ruckeln |
| [**v0.4.002**](docs/changelog/v0.4.002.md) | 18.12.2026 | Vier Team-Abzeichen, die leben |
| [**v0.4.001**](docs/changelog/v0.4.001.md) | 17.12.2026 | Kescher, AutoMod und ein echter Sternenhimmel |
| [**v0.4.000**](docs/changelog/v0.4.000.md) **GROSS** | 17.12.2026 | Server, die allen gehören |
| [**v0.3.001**](docs/changelog/v0.3.001.md) | 15.12.2026 | Anrufe kommen durch |
| [**v0.3.000**](docs/changelog/v0.3.000.md) **GROSS** | 14.12.2026 | Shards, ein Shop und Mates mit eigenem Sprachkanal |
| [**v0.2.008**](docs/changelog/v0.2.008.md) | 14.12.2026 | Finde deinen Teampartner und Shards |
| [**v0.2.007**](docs/changelog/v0.2.007.md) | 14.12.2026 | Abzeichen vergeben und zählen |
| [**v0.2.006**](docs/changelog/v0.2.006.md) | 14.12.2026 | Neue Seltenheiten und Freundschaften auf dem Server |
| [**v0.2.005**](docs/changelog/v0.2.005.md) | 14.12.2026 | Konten wechseln, kurze Codes und Fiber Lifetime |
| [**v0.2.004**](docs/changelog/v0.2.004.md) | 14.12.2026 | Anrufe, große Profile und Rechtsklick überall |
| [**v0.2.003**](docs/changelog/v0.2.003.md) | 14.12.2026 | Kontostatus, Moderation und ein neuer Admin-Bereich |
| [**v0.2.002**](docs/changelog/v0.2.002.md) | 13.12.2026 | Online mit Konto, Uplinks zum Linken und Abzeichen, die leben |
| [**v0.2.000**](docs/changelog/v0.2.000.md) **GROSS** | 11.12.2026 | Sprachkanäle, Musik und Abzeichen, die mitwachsen |
| [**v0.1.008**](docs/changelog/v0.1.008.md) **GROSS** | 11.12.2026 | Freunde, Rollen, Rechte und dein Zweitkonto |
| [**v0.1.007**](docs/changelog/v0.1.007.md) **GROSS** | 11.12.2026 | Farben, GIFs, Geschenke und eine Wallet |
| [**v0.1.006**](docs/changelog/v0.1.006.md) | 10.12.2026 | Die Start-Animation ist zurück |
| [**v0.1.005**](docs/changelog/v0.1.005.md) | 10.12.2026 | Die neue App kann jetzt alles |
| [**v0.1.004**](docs/changelog/v0.1.004.md) **GROSS** | 10.12.2026 | SUBNET wird eine eigene App |

<details>
<summary><b>Ältere Versionen anzeigen</b></summary>

| Version | Datum | Worum es geht |
|---|---|---|
| [**v0.1.003**](docs/changelog/v0.1.003.md) | 10.12.2026 | Knöpfe, die sich bewegen |
| [**v0.1.002**](docs/changelog/v0.1.002.md) | 10.12.2026 | Status, Abzeichen und Server-Vorlagen |
| [**v0.1.001**](docs/changelog/v0.1.001.md) | 10.12.2026 | Ein bisschen Glanz |
| [**v0.1.000**](docs/changelog/v0.1.000.md) **GROSS** | 10.12.2026 | Die Hauptanwendung ist da |
| [**v0.0.006**](docs/changelog/v0.0.006.md) | 10.12.2026 | Aufgeräumt |
| [**v0.0.005**](docs/changelog/v0.0.005.md) | 10.12.2026 | Der Orbit wird flüssig |
| [**v0.0.004**](docs/changelog/v0.0.004.md) | 10.12.2026 | Ein Sound wie Luft |
| [**v0.0.003**](docs/changelog/v0.0.003.md) | 10.12.2026 | Bloom |
| [**v0.0.002**](docs/changelog/v0.0.002.md) | 10.12.2026 | SUBNET macht Geräusche |
| [**v0.0.001**](docs/changelog/v0.0.001.md) **GROSS** | 10.12.2026 | Project Genesis |

</details>

Alles auf einer Seite: [CHANGELOG.md](CHANGELOG.md)

## Woran ich gerade arbeite

- **Dateien im Chat:** nach den Bildern auch andere Dateien, dazu Bilder in Gruppen und auf Servern.
- **Bildschirm teilen** und Kamera in Sprachkanälen.
- **Anrufe** Ende-zu-Ende verschlüsseln.
- **Profil-Themes** und die animierte Kante für Fiber, dazu 4 Uplinks im Monat und mehr Vorteile pro Server-Stufe.
- **Shop und Shards:** Profil-Designs, Dankeschöns und Bounties. Der Shop öffnet mit SUBNET 1.0.
- **Altersprüfung** und **echte Zahlungen** zum offiziellen Start.

## Roadmap

| Phase | Inhalt | Stand |
|---|---|---|
| v0.0.x | Fundament, Anmeldung, Start-Animation, Updater | fertig |
| v0.1.x | Haupt-App: Server, Rollen und Rechte, Chat, Freunde, Profile, Wallet, Fiber | fertig |
| v0.2.x | Online-Konten, verschlüsselte Nachrichten, Anrufe, Moderation, Teampartner | fertig |
| v0.3.x | Shards, eigener Sprachkanal für Mates, Anrufe, die durchkommen | fertig |
| v0.4.x | Server im Netzwerk, AutoMod, Kino-Intro, neun Sprachen, Chats im Konto, Bilder im Chat | läuft |
| v0.5 und weiter | Beta, Dateien im Chat, Bildschirm teilen | geplant |
| **v1.0.000** | **offizielle Veröffentlichung** | **geplant für Q2 2027** |

## Entwickeln

SUBNET ist in Rust geschrieben. Die Oberfläche ist mit Slint gebaut und wird direkt über die Grafikkarte gezeichnet, ohne Browser.

```
assets/                  Logo, App-Icon und UI-Sounds
crates/subnet-core/      Kern ohne Oberfläche: Konten, Daten, Rechte, Medien
crates/subnet-native/    die App (Oberfläche in ui/, Logik in src/)
crates/subnet-installer/ der Installer
crates/subnet-server/    der SUBNET-Server: Konten, Freunde, Server, Codes, Anrufe
docs/                    Changelog, Bilder, rechtliche Texte
scripts/                 Build-Helfer, Sounds, Codes und die Bilder für diese Seite
```

Voraussetzung ist Rust (stable), für die Sounds Node 20+, für die Bilder Python mit Pillow und Chrome.

```powershell
cargo run -p subnet-native
cargo test -p subnet-core -p subnet-native
.\scripts\build-native.ps1
py scripts\promo\gen.py
```

Das Build-Skript legt `SUBNET.exe` und `SUBNET_Installer.exe` in den Projektordner. Der Installer
installiert nach `%LOCALAPPDATA%\Programs\SUBNET`. Deine Daten liegen in `%APPDATA%\net.subnet.desktop`
und bleiben beim Deinstallieren erhalten.

Versionen laufen intern als SemVer (`0.4.61`) und werden als `v0.4.061` angezeigt.

---

<div align="center">

<img src="assets/brand/subnet-mark.png" width="64" alt="SUBNET">

### Gemacht von Sandro

**SUBNET ist mein Solo-Projekt.**

| Angefangen | Versionen | Code (grob) | Sprache |
|:---:|:---:|:---:|:---:|
| 9.12.2026 | 58 | ~50.000 Zeilen | Rust und Slint |

<sub>Gezählt ist nur Programmcode, ohne Texte, Bilder und Sounds.</sub>

<br>

SUBNET ist proprietäre Software, siehe [LICENSE](LICENSE) (deutsch: [LIZENZ](LIZENZ.md)). Mitmachen: [CONTRIBUTING](.github/CONTRIBUTING.md) · Sicherheit: [SECURITY](.github/SECURITY.md) · Regeln: [Verhaltensregeln](.github/CODE_OF_CONDUCT.md). © SUBNET

<br>

### macOS-Alpha herunterladen

[![SUBNET für macOS herunterladen](https://img.shields.io/badge/macOS-SUBNET%20v0.4.050-000000?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/TentixTV/SUBNET/releases/download/macos-v0.4.050/SUBNET.dmg)

<sub>**Die Mac-Version macht vorerst Pause.** v0.4.050 ist die letzte Version und bekommt gerade keine Updates.<br>Für Apple Silicon (arm64). Der Button lädt die `.dmg` direkt herunter. Danach die DMG öffnen und `SUBNET.app` nach „Programme“ ziehen. Beim ersten Start kann macOS wegen fehlender Apple-Notarisierung eine Sicherheitsbestätigung verlangen.</sub>

</div>
