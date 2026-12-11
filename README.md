<div align="center">

<img src="assets/brand/subnet-mark.png" width="120" alt="SUBNET Logo">

# SUBNET

**Die Chat-App für deine Leute. Läuft auf deinem PC, braucht keinen zentralen Server und kann trotzdem alles.**

![Version](https://img.shields.io/badge/version-v0.1.008-7c4dff?style=flat-square)
![Phase](https://img.shields.io/badge/phase-alpha-ff5fa2?style=flat-square)
![v1.0](https://img.shields.io/badge/v1.0-Q2%202027-ffb547?style=flat-square)
![Plattform](https://img.shields.io/badge/plattform-Windows-2ec4d6?style=flat-square)
![Lizenz](https://img.shields.io/badge/lizenz-propriet%C3%A4r-8a849e?style=flat-square)
![Seit](https://img.shields.io/badge/seit-9.12.2026-2ec4d6?style=flat-square)
![Code](https://img.shields.io/badge/code-~20.000%20Zeilen-ff7fd6?style=flat-square)
![Solo](https://img.shields.io/badge/solo-projekt-7c4dff?style=flat-square)

[Die Idee](#die-idee) · [Pippa](#das-ist-pippa) · [Über das Projekt](#über-das-projekt) · [Funktionen](#funktionen) · [Bilder](#bilder) · [Changelog](#changelog) · [Woran ich arbeite](#woran-ich-gerade-arbeite) · [Roadmap](#roadmap) · [Entwickeln](#entwickeln)

</div>

![SUBNET](docs/promo/hero.png)

> **Stand:** v0.1.008, Alpha. Es gibt noch keinen öffentlichen Download. Die Version 1.0 ist für das **2. Quartal 2027** geplant.

## Die Idee

Bei SUBNET gehört dein Chat dir. Konto, Server und Nachrichten liegen auf deinem Gerät, niemand in der
Mitte liest mit, und nichts geht verloren, weil irgendwo ein Rechenzentrum ausfällt. Später sprechen die
Geräte direkt miteinander.

| | |
|---|---|
| **Lokal zuerst** | Alles läuft auf deinem PC, auch ohne Internet. Deine Daten liegen in deinem eigenen Ordner. |
| **Das Wichtige ist gratis** | Nachrichten, Anrufe, eigene Server, GIF-Profilbilder und dein selbst gezeichneter Status kosten nie etwas. |
| **Eine echte App** | Keine Webseite im Fenster, sondern ein eigenes Programm, das sofort startet und wenig Speicher braucht. |
| **Sicher von Anfang an** | Links werden lokal geprüft, Abzeichen und Geschenkcodes sind signiert, Passwörter mit Argon2id gehasht. |
| **Mehr Persönlichkeit** | Ein fünfter Status, den du selbst zeichnest, 12 Farbthemen, Abzeichen mit Stufen und ein eigenes Maskottchen: Pippa. |

![So bleibt dein Chat bei dir](docs/promo/local.png)

![SUBNET in Zahlen](docs/promo/numbers.png)

## Das ist Pippa

<table>
<tr>
<td width="200"><img src="docs/promo/pippa.gif" width="200" alt="Pippa winkt"></td>
<td>

**Pippa** ist das Maskottchen von SUBNET: ein kleiner runder Planet mit Ring, Antenne und viel guter Laune.
Pippa wohnt im kostenlosen Stickerpaket, freut sich auf der Abo-Seite über Unterstützung und hüpft durch die Wallet.

12 Sticker gibt es schon: Hallo, Verliebt, LOL, Wow, Traurig, Müde, Party, Daumen hoch, Wütend, Cool, Danke und Hmm.

</td>
</tr>
</table>

## Über das Projekt

SUBNET ist ein Solo-Projekt. Ich baue es allein und zu etwa 90 % von Hand: Ideen, Design, Aufbau,
Texte, Sounds und Tests. KI nutze ich dabei nur als Hilfsmittel, so wie andere ein Nachschlagewerk oder
einen zweiten Blick nutzen, und nicht als Automat, der das Projekt für mich baut.

Die Alpha-Versionen sind Zwischenstände. Was hier steht, läuft schon in der App. Was noch fehlt, steht
unter [Woran ich gerade arbeite](#woran-ich-gerade-arbeite).

## Funktionen

### Freunde und Direktchats

![Freunde und Direktchats](docs/promo/social.png)

- **Freunde finden** über die SUBNET-ID (zum Beispiel `1A2B-3C4D-5E6F-7A8B`) oder den Benutzernamen, der einmalig ist.
- **Freundesliste** mit Online, Alle, Ausstehend und Blockiert. Anfragen annehmen, ablehnen oder zurückziehen.
- **Nachrichtenanfragen** mit Spamfilter: empfangen, gesendet und gefiltert.
- **Direktchats** mit dem Profil daneben: Status, Aktivität, "Befreundet seit", Guthaben senden und Fiber schenken.
- **Gerade aktiv:** rechts auf der Startseite siehst du, wer was spielt oder hört. Ist niemand aktiv, steht dort "Hier ist es ruhig".
- **Testfreund:** ein eingebauter Freund, der antwortet, damit du alles ausprobieren kannst.
- **Mitgliederliste** nach Online, Beschäftigt, Nicht stören und Offline, mit den Zahlen oben nebeneinander.

### Aktivität: Spiele und Spotify

- SUBNET erkennt über 40 bekannte Spiele, wenn sie auf deinem PC laufen, und zeigt "Spielt" mit der Spielzeit.
- Dein **Spotify-Song** erscheint mit Cover, Titel, Künstler und einer Zeitleiste wie `1:01 ━━━ 2:21`, die mitläuft.
- Alles wird nur auf deinem PC gelesen, aus der Windows-Medienanzeige. Nichts geht dafür ins Internet.
- Spiele und Musik lassen sich einzeln ausschalten. Unter **Verbindungen** stehen deine Konten wie Spotify, Steam, Xbox, PlayStation, Twitch und YouTube.

### Server, Rollen und Rechte

![Server, Rollen und Rechte](docs/promo/server.png)

- **Server erstellen** leer oder mit einer Vorlage: Gaming, Freunde, Lerngruppe, Schulklub, Creator und Community, Musik. Jede Vorlage bringt passende Kanäle mit.
- **Serverbild** als PNG, JPG, WEBP oder animiertes GIF, das in der Serverleiste beim Drüberfahren abspielt.
- **Text- und Sprachkanäle**, Rechtsklick-Menüs auf Kanälen und Mitgliedern, ungelesene Nachrichten und Strg+K zum Springen.
- **Kategorien** zum Einklappen, auch privat. Rechtsklick ins Leere der Kanalliste: Kanal erstellen, Kategorie erstellen, zum Server einladen und stummgeschaltete Kanäle ausblenden.
- **Einladen** mit Freundessuche und einem Einladungslink zum Kopieren.
- **Kanal-Menü** mit Favoriten, Anpinnen, Stummschalten auf Zeit, Benachrichtigungen pro Kanal, Verschieben und Duplizieren.
- **Servereinstellungen** mit Übersicht, Rollen, Mitgliedern, Banns und Audit-Log, links eine Navigation mit Servercard, Gruppen, Zählern und allen Kanälen.
- **Rollen** mit Farbe und Rang, sortierbar. @everyone ist die Grundrolle, Administrator darf alles.
- **Rechte in fünf Gruppen:** Allgemein, Mitglieder, Textkanäle, Sprachkanäle und Erweitert. Jedes Recht ist in einem ganzen Satz erklärt.
- **Rechte erklärt:** eine eigene Seite zeigt, wie Rollen, Kanalregeln, private Kanäle, Rang und Eigentümer zusammenspielen.
- **Kanaleinstellungen:** Name, Thema, Slow Mode, Sichtbarkeit (Standard, Spoiler, 18+), privat schalten, und für Sprachkanäle Bitrate (8 bis 96 kbps), Videoqualität, Personenlimit und Region.
- **Kanalrechte pro Rolle:** erlauben, sperren oder übernehmen.
- **Die Rechte greifen wirklich:** versteckte Kanäle bleiben unsichtbar, ohne Schreibrecht ist die Leiste gesperrt, GIFs und Sticker brauchen "Dateien anhängen", @everyone braucht ein eigenes Recht, Slow Mode lässt dich warten, Sprachkanäle brauchen "Beitreten".
- **Moderation:** Kick und Bann nur mit Bestätigung und Begründung, alles landet im Audit-Log. Banns lassen sich aufheben. Der Eigentümer kann den Server weitergeben.
- **Einladungen** (`subnet://join/…`) und **Entdecken** für öffentliche Communitys sind vorbereitet und gehen mit dem Netzwerk-Update live.

![Rechte, die man versteht](docs/promo/rights.png)

### Chat, GIFs, Sticker und Geschenke

![Chat, Sticker und Geschenke](docs/promo/chat.png)

- **Nachrichten** mit Tagestrennern, gruppiert nach Absender, bearbeiten mit Pfeil hoch, löschen, Nachrichtenton nur, wenn du nicht schon im Chat bist.
- **Formatierung:** `**fett**`, `*kursiv*`, `~~durchgestrichen~~` und `` `Code` ``.
- **Leises Tippen:** andere sehen nicht, dass du gerade schreibst.
- **Ein Fenster für alles:** GIFs mit Favoriten (Herz) und Suche, das kostenlose **Pippa-Stickerpaket** mit 12 Stickern und über 500 Emojis mit deutscher Suche, Favoriten und "Häufig verwendet". Nachrichten nur aus Emojis erscheinen groß.
- **GIFs im Chat** spielen direkt in der Nachricht ab.
- **Geschenke:** Fiber oder Fiber Classic für einen Monat oder ein Jahr verschenken, mit eigener Nachricht und Konfetti oder Sternenregen. Bis jemand es einlöst, kannst du es zurücknehmen und bekommst das Guthaben zurück.
- **Link-Schutz:** gefälschte Marken-Domains, Kurz-Links und Lockwörter bekommen eine Warnung, bevor sie sich öffnen.

### Profil, Status und Abzeichen

![Profil, Status und Abzeichen](docs/promo/profile.png)

- **Profilbild und Banner** als PNG, JPG, WEBP oder GIF, kostenlos für alle. Beim Drüberfahren: "Ändern" und ein Mülleimer.
- **Profilfarbe** aus festen Farben oder einem freien Farbfeld, **Pronomen** hinter dem Namen, **Biografie** mit bis zu 1000 Zeichen und "Mehr anzeigen".
- **Status in einer Sprechblase** neben dem Profilbild.
- **Fünf Status:** Online, Beschäftigt, Nicht stören, Offline, jeweils für 15 Minuten bis "für immer", und ein fünfter, den du selbst zeichnest.
- **Status-Studio:** ein runder 16×16-Punkt mit Stift, Radierer, Füllen und Pipette, bis zu 60 Bilder mit Zwiebelhaut, Vorlagen, eigener Name und eine Hover-Bubble im eigenen Stil.
- **46 Abzeichen**, alle neu gezeichnet: 16 für das Konto-Alter, Fiber und Fiber Classic bis 4 Jahre, Uplinks von schlicht bis wild, dazu Alpha-Tester (animiert), Founder, Moderator, Early Supporter, Bug Hunter in drei Stufen und ein Abzeichen für verifizierte Server.
- **Fälschungssicher:** Team-Abzeichen sind mit Ed25519 signiert und gelten nur für eine SUBNET-ID. Founder und Moderatoren bekommen eine eigene Moderations-Ansicht.
- **Ungespeicherte Änderungen:** eine Leiste klebt unten, und wer trotzdem gehen will, sieht sie wackeln und rot leuchten.

### Wallet, Fiber und Zweitkonto

![Wallet und Zweitkonto](docs/promo/wallet.png)

- **Wallet** als animierte Karte mit deiner SUBNET-ID als Kontonummer.
- **SUBNET Guthaben** per Geschenkcode im Format `XXXX-XXXX-XXXX-XXXX`. Jeder Code ist signiert und funktioniert nur einmal.
- **Guthaben an Freunde senden:** erst nach drei Monaten Freundschaft und wenn beide Konten ab 18 verifiziert sind. Guthaben wird nie ausgezahlt.
- **Fiber:** Dateien bis 5 GB, 4 Uplinks, Profil-Themes, animierte Profilkante, eigene Emojis und das Zweitkonto. Kaufen geht schon mit Guthaben über einen Checkout.
- **Fiber Classic:** Dateien bis 500 MB, eigene Emojis und ein Classic-Rahmen.
- **Uplinks:** Fiber-Mitglieder geben Servern Uplinks. Ab 2, 7 und 14 Uplinks steigt ein Server eine Stufe: bis 250 Emojis, 384 kbps, Bildschirm teilen in 4K, 500 MB Uploads für alle, Banner, Rollen-Icons und eine eigene Einladung.
- **Shop:** Profilrahmen, Effekte, Namensfarben und Pakete, mit 20 % Rabatt für Fiber. Gekauftes liegt im Inventar.
- **Aufgaben:** kleine Ziele mit Guthaben oder Abzeichen als Belohnung.
- **Zweitkonto:** mit Fiber bekommst du ein zweites Konto, das Guthaben und Aufgaben mit dem Hauptkonto teilt. Ohne Fiber wird es gesperrt und lässt sich mit dem Hauptkonto zusammenlegen. Gewechselt wird unten links bei "Konten".
- **Zahlungsarten:** Kreditkarte, Visa, Mastercard, PayPal, Stripe und Sofort sind vorbereitet. Echte Zahlungen starten mit dem offiziellen Start.

### Aussehen, Sprache und Ton

![Aussehen und Ton](docs/promo/look.png)

- **12 Farbthemen:** Mitternacht, Sakura, Tiefsee, Wald, Code Dunkel, Code Gedimmt, Zuckerwatte, Erdbeermilch, Lavendel, Minze, Pfirsich und Code Hell. Gespeichert pro Konto.
- **Darstellung:** Textgröße im Chat, kompakter Modus, Abstände zwischen Nachrichten, "Bewegung reduzieren".
- **Einstellungen mit Unterkategorien:** anklicken springt hin, beim Scrollen wandert die Markierung mit.
- **Titelleiste:** in der Mitte steht immer, wo du gerade bist. Rechts Posteingang, Hilfe und im Entwicklermodus die Entwickler-Werkzeuge.
- **Rauschunterdrückung:** ein neuronales Netz läuft komplett auf deinem PC und filtert Lüfter, Tastatur und Straßenlärm. "Stark" nutzt zwei Durchgänge und ein Sprach-Gate.
- **Mikrofontest** mit rohem und gefiltertem Signal und Mithören, automatische Eingabeempfindlichkeit, Lautsprecher-Test, Geräte frei wählbar.
- **Eigene Sounds:** tief, ruhig und gedämpft für Stumm, Ton aus, Nachrichten und den Start, jeweils mit eigener Lautstärke.
- **Animierte Knöpfe** für Mikrofon und Ton, Tastenkürzel Strg+Shift+M und Strg+Shift+D.
- **Sprache und Zeit:** Deutsch, Englisch kommt als Nächstes. 12- oder 24-Stunden-Uhr und Datumsformat.

### Konto, Start und Installation

- **Lokale Konten** mit Benutzername, E-Mail und Passwort, "Angemeldet bleiben" und mehrere Konten auf einem PC.
- **Start-Animation:** Sterne, das SUBNET-Zeichen und ein Satellit, der einmal seine Bahn zieht und in Funken zerfällt. Ein Klick überspringt sie.
- **Im Hintergrund:** Schließen lässt SUBNET unten rechts im Tray weiterlaufen, mit eigenem Menü und "Nach Updates suchen".
- **Installer:** installiert in deinen Programme-Ordner, mit Verknüpfungen und einem Eintrag zum Deinstallieren. Deine Daten bleiben dabei erhalten.
- **Rechtliches:** Nutzungsbedingungen, Datenschutz, Wallet-, Geschenkcode-, Abo-, Shop- und Aufgabenbedingungen, Community-Regeln, Impressum und Lizenzen, alles in der App lesbar.

## Bilder

| | |
|---|---|
| ![Spotify-Karte mit Cover und Zeitleiste](docs/screenshots/87-nativ-spotify-karte.png) | ![Direktchat mit Profil](docs/screenshots/74-nativ-direktnachricht.png) |
| **Aktivität:** Cover, Song und wie weit er ist | **Direktchat:** Profil, Aktivität und Guthaben senden |
| ![Rollen und Rechte](docs/screenshots/78-nativ-rollen.png) | ![Rechte erklärt](docs/screenshots/85-nativ-rechte-erklaert.png) |
| **Rollen:** Rechte in Gruppen, jedes erklärt | **Rechte erklärt:** wie alles zusammenspielt |
| ![Kanalrechte](docs/screenshots/86-nativ-kanalrechte-gruppen.png) | ![Audit-Log](docs/screenshots/79-nativ-audit-log.png) |
| **Kanalrechte:** erlauben, sperren, übernehmen | **Audit-Log:** wer hat was wann gemacht |
| ![Rechtsklick in die Kanalliste](docs/screenshots/89-nativ-rechtsklick-kanalliste.png) | ![Kanal erstellen](docs/screenshots/90-nativ-kanal-erstellen.png) |
| **Kanalliste:** Rechtsklick ins Leere | **Kanal erstellen:** Text oder Sprache, gleich privat |
| ![Kategorie erstellen](docs/screenshots/91-nativ-kategorie-erstellen.png) | ![Einladen](docs/screenshots/92-nativ-einladen.png) |
| **Kategorien:** auch privat | **Einladen:** Freunde suchen, Link kopieren |
| ![Kanal-Menü](docs/screenshots/93-nativ-kanal-menue.png) | |
| **Kanal-Menü:** stummschalten auf Zeit | |
| ![Servereinstellungen](docs/screenshots/84-nativ-servereinstellungen.png) | ![Rechtsklick auf einen Kanal](docs/screenshots/76-nativ-rechtsklick-kanal.png) |
| **Servereinstellungen:** alles an einem Ort | **Rechtsklick:** schnell an jede Einstellung |
| ![Wallet-Karte](docs/screenshots/81-nativ-wallet-karte.png) | ![Konten](docs/screenshots/80-nativ-konten.png) |
| **Wallet:** animierte Karte, Geschenkcodes | **Konten:** Haupt- und Zweitkonto |
| ![Pippa-Sticker](docs/screenshots/88-nativ-pippa-sticker.png) | ![Emojis](docs/screenshots/68-nativ-emojis.png) |
| **Sticker:** das Pippa-Paket, für alle gratis | **Emojis:** Suche, Kategorien, Favoriten |
| ![Fiber verschenken](docs/screenshots/72-nativ-fiber-verschenken.png) | ![Status-Studio](docs/screenshots/51-nativ-status-studio.png) |
| **Geschenke:** Fiber mit Nachricht verschenken | **Status-Studio:** dein eigener Status-Punkt |
| ![Abzeichen](docs/screenshots/82-nativ-abzeichen-neu.png) | ![Verbindungen](docs/screenshots/83-nativ-verbindungen.png) |
| **Abzeichen:** Stufen und Sonderabzeichen | **Verbindungen:** Spotify, Steam und mehr |
| ![Farbthemen](docs/screenshots/59-nativ-farbthemen.png) | ![Mikrofon](docs/screenshots/64-nativ-mikrofon.png) |
| **Farbthemen:** 12 Stück, pro Konto | **Mikrofon:** Test und Rauschunterdrückung |
| ![Shop](docs/screenshots/60-nativ-shop.png) | ![Abonnements](docs/screenshots/62-nativ-abonnements.png) |
| **Shop:** Rahmen, Effekte, Namensfarben | **Abonnements:** alle Pläne mit Pippa |
| ![Start-Animation](docs/screenshots/53-nativ-start-animation.png) | ![Tray-Menü](docs/screenshots/56-nativ-tray-menue.png) |
| **Start:** der Satellit zieht seine Bahn | **Tray:** SUBNET läuft im Hintergrund weiter |

Ältere Bilder liegen in [docs/screenshots](docs/screenshots).

## Changelog

Jede Version hat ihre eigene Seite, locker erklärt, mit Pfeilen zum Durchklicken. Oben das Neueste, unten das Älteste. **GROSS** markiert die großen Updates. Die Meilensteine mit Bildern und den ganzen Zeitstrahl gibt es im [Changelog](CHANGELOG.md).

| Version | Datum | Worum es geht |
|---|---|---|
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

- **Netzwerk-Update:** Geräte verbinden sich direkt, ohne zentralen Server. Dann kommen Anfragen, Nachrichten, Einladungen, Geschenke und Guthaben auch auf anderen PCs an. Zwischen Konten auf einem PC klappt das schon.
- **Sprach- und Videokanäle:** Bitrate, Videoqualität, Personenlimit und Region sind schon einstellbar, die Anrufe kommen mit dem Netzwerk-Update.
- **Weitere Sprachen:** zuerst Englisch, danach Japanisch, Russisch, Spanisch und mehr.
- **Altersprüfung:** für Guthaben an Freunde und für Kanäle ab 18.
- **Echte Zahlungen:** Kreditkarte, PayPal und Co. kommen mit dem offiziellen Start. Bis dahin gibt es Guthaben über Geschenkcodes.
- **Moderation fürs Team:** Meldungen und Nutzer-Prüfung.

## Roadmap

| Phase | Inhalt | Stand |
|---|---|---|
| v0.0.x | Fundament, Anmeldung, Start-Animation, Updater | fertig |
| v0.1.x | Haupt-App: Server, Rollen und Rechte, Chat, Freunde, Profile, Abzeichen, Wallet, Fiber | läuft |
| v0.2.x | Netzwerk: Geräte direkt verbinden | geplant |
| v0.3.x | Sprach- und Videokanäle, Anrufe | geplant |
| **v1.0.000** | **offizielle Veröffentlichung** | **geplant für Q2 2027** |

## Entwickeln

SUBNET ist in Rust geschrieben und zeichnet seine Oberfläche selbst über die GPU, ohne Browser und ohne Web-View.

```
assets/                  Logo, App-Icon und UI-Sounds
crates/subnet-core/      Kern ohne Oberfläche: Konten, Daten, Rechte, Medien
crates/subnet-native/    die App (Oberfläche in ui/, Logik in src/)
crates/subnet-installer/ der Installer
docs/                    Designsystem, Bilder, rechtliche Texte
scripts/                 Build-Helfer, Sounds, Geschenkcodes
```

Voraussetzung ist Rust (stable), für die Sounds Node 20+.

```powershell
cargo run -p subnet-native
cargo test -p subnet-core -p subnet-native
.\scripts\build-native.ps1
```

Das Build-Skript legt `SUBNET.exe` und `SUBNET_Installer.exe` in den Projektordner. Der Installer
installiert nach `%LOCALAPPDATA%\Programs\SUBNET`. Deine Daten liegen in `%APPDATA%\net.subnet.desktop`
und bleiben beim Deinstallieren erhalten.

Versionen laufen intern als SemVer (`0.1.8`) und werden als `v0.1.008` angezeigt.

---

<div align="center">

<img src="assets/brand/subnet-mark.png" width="64" alt="SUBNET">

### Gemacht von Sandro

**SUBNET ist mein Solo-Projekt.**

| Angefangen | Versionen | Code (grob) | Sprache |
|:---:|:---:|:---:|:---:|
| 9.12.2026 | 15 | ~20.000 Zeilen | Rust |

<sub>Gezählt ist nur Programmcode, ohne Texte, Bilder und Sounds.</sub>

<br>

SUBNET ist proprietäre Software, siehe [LICENSE](LICENSE). © SUBNET

</div>
