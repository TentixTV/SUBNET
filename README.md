<div align="center">

<img src="assets/brand/subnet-mark.png" width="120" alt="SUBNET Logo">

# SUBNET

**Die Chat-App für deine Leute. Lokal, ohne zentralen Server, mit allem, was man braucht.**

![Version](https://img.shields.io/badge/version-v0.1.008-7c4dff?style=flat-square)
![Phase](https://img.shields.io/badge/phase-alpha-ff5fa2?style=flat-square)
![Plattform](https://img.shields.io/badge/plattform-Windows-2ec4d6?style=flat-square)
![Lizenz](https://img.shields.io/badge/lizenz-propriet%C3%A4r-8a849e?style=flat-square)

[Was ist SUBNET?](#was-ist-subnet) · [Funktionen](#funktionen-im-%C3%BCberblick) · [Screenshots](#so-sieht-subnet-aus-v01007) · [Woran wir arbeiten](#woran-wir-gerade-arbeiten) · [Roadmap](#roadmap) · [Für Entwickler](#f%C3%BCr-entwickler)

</div>

> **Status:** v0.1.008, Alpha. Es gibt noch keinen öffentlichen Download.
>
> **Neu in v0.1.008:** Freunde per SUBNET-ID oder Benutzername, Direktchats mit Profil daneben, Servereinstellungen mit Rollen und Rechten, Kanalrechte pro Rolle, Kick und Bann mit Begründung, Audit-Log, Rechtsklick-Menüs, Spiel- und Spotify-Erkennung, eine animierte Wallet-Karte, neu gezeichnete Abzeichen und ein Zweitkonto mit Fiber.

![SUBNET v0.1.008](docs/promo/hero.png)

## Was ist SUBNET?

SUBNET ist eine Chat-App für Communitys, Freunde und Gruppen, die ohne zentralen Server auskommt.
Dein Konto, deine Server und deine Nachrichten liegen auf deinem Gerät. Niemand in der Mitte liest
mit, und nichts geht verloren, wenn irgendwo ein Rechenzentrum ausfällt. Später verbinden sich die
Geräte direkt miteinander.

**Die Ideen dahinter:**

- **Local first:** alles funktioniert auf deinem PC, auch ohne Internet.
- **Kostenlos, was wichtig ist:** Nachrichten, Anrufe, eigene Server, GIF-Profilbilder und dein selbst gezeichneter Status kosten nie etwas.
- **Mehr Persönlichkeit:** ein fünfter Status, den du Pixel für Pixel selbst zeichnest, mit eigener Hover-Bubble.
- **Eine echte eigene App:** keine Webseite in einem Fenster, sondern ein eigenes Programm, das schnell startet und wenig Speicher braucht.
- **Sicher von Anfang an:** Links werden auf deinem Gerät geprüft, Abzeichen sind fälschungssicher signiert, Passwörter werden mit Argon2 gehasht.

## Funktionen im Überblick

### Konto und Profil
- Lokale Konten mit Benutzername und Passwort, "Angemeldet bleiben" und mehrere Konten auf einem PC.
- Profilbild und Banner als PNG, JPG, WEBP oder animiertes GIF, Profilfarbe, Statustext und "Über mich".
- Pronomen hinter dem Namen, eine Biografie mit bis zu 1000 Zeichen und Formatierung, lange Texte klappen mit "Mehr anzeigen" auf.
- Beim Drüberfahren über das Profilbild: "Ändern" und ein Mülleimer zum Entfernen.
- Deine SUBNET-ID (zum Beispiel `1A2B-3C4D-5E6F-7A8B`), mit der dich Freunde finden.

### Status
- **Online**, **Beschäftigt**, **Nicht stören** und **Offline**, jeweils für 15 Minuten bis "für immer".
- Das Status-Menü öffnet sich beim Drüberfahren, die Dauer gleich daneben.
- **Eigener Status:** im Status-Studio zeichnest du einen runden 16×16-Punkt, auf Wunsch animiert. Es sind genau so viele Bilder, wie du zeichnest. Du gibst ihm einen Namen und gestaltest die Bubble, die beim Drüberfahren erscheint.

### Server und Chat
- Server selbst erstellen oder mit einer Vorlage starten: Gaming, Freunde, Lerngruppe, Schulklub, Creator & Community und Musik, jeweils mit passenden Kanälen.
- Einem Server per Einladung beitreten (`subnet://join/…`) oder öffentliche Communitys unter **Entdecken** finden. Beides geht mit dem Netzwerk-Update live.
- Text- und Sprachkanäle, Rechtsklick-Menüs, ungelesene Nachrichten und Server-Wechsel mit Strg+K.
- Nachrichten bearbeiten (Pfeil hoch) und löschen, Tagestrenner, eigener Nachrichten-Sound.
- **GIFs, Sticker und Emojis** in einem Fenster neben der Nachrichtenleiste: GIFs mit Favoriten und Suche, das Orbi-Stickerpaket mit 12 Stickern, über 500 Emojis mit deutscher Suche, Favoriten (Rechtsklick) und "Häufig verwendet". Nachrichten nur aus Emojis erscheinen groß.
- **Geschenke:** Fiber oder Fiber Classic für einen Monat oder ein Jahr verschenken, mit eigener Nachricht und Konfetti oder Sternenregen. Das Geschenk erscheint als Karte im Kanal und lässt sich zurücknehmen, solange es niemand eingelöst hat.
- **Leise tippen:** andere sehen nicht, dass du gerade schreibst.
- **Formatierung:** `**fett**`, `*kursiv*`, `~~durchgestrichen~~` und `` `Code` ``.
- **Link-Schutz:** gefälschte Marken-Domains, Kurz-Links und Lockwörter bekommen eine Warnung, bevor sie sich öffnen.

### Freunde
- Freunde-Seite mit Online, Alle, Ausstehend und Blockiert, dazu Nachrichtenanfragen mit Spam-Filter.
- **Gerade aktiv:** rechts siehst du, was deine Freunde gerade spielen, hören oder in welchem Sprachkanal sie sind. Ist niemand aktiv, steht dort einfach "Hier ist es ruhig".

### Abzeichen
- Abzeichen erscheinen als Icons auf dem Profil, der Name beim Drüberfahren. Ab einer gewissen Anzahl zeigt "+N" alle.
- **Stufen-Abzeichen:** 16 für das Konto-Alter, 8 für die Fiber-Laufzeit, 2 für Fiber Classic und 13 für Uplinks bis 48 Monate. Oben steht immer groß das aktuelle Abzeichen mit dem Weg zur nächsten Stufe.
- Alpha-Tester, Founder, Moderator, Early Supporter und Bug Hunter in drei Stufen.
- Team-Abzeichen sind mit einem Ed25519-Schlüssel signiert und gelten nur für eine SUBNET-ID. Eine bearbeitete Datei schaltet nichts frei.
- Founder und Moderatoren bekommen eine eigene Moderations-Ansicht.

### Fiber (freiwillige Unterstützung)
- **Fiber:** Dateien bis 5 GB, 4 Uplinks, Profil-Themes, animierte Profilkante, eigene Emojis.
- **Fiber Classic:** Dateien bis 500 MB, eigene Emojis, Classic-Rahmen.
- **Uplinks:** Fiber-Mitglieder geben Servern Uplinks. Ab 2, 7 und 14 Uplinks steigt ein Server eine Stufe: bis 250 Emojis, 384 kbps, 4K-Bildschirm teilen, 500 MB Uploads für alle, Banner, Rollen-Icons und eine eigene Einladung.
- Wer in der Startphase unterstützt, bekommt "Early Supporter".

### Wallet, Shop und Aufgaben
- **SUBNET Guthaben:** aufladen per Geschenkcode, damit Fiber, Uplinks und Shop-Artikel holen. Jeder Code ist signiert und funktioniert nur einmal.
- **Zahlungsarten:** Kreditkarte, Visa, Mastercard, PayPal, Stripe und Sofort. Echte Zahlungen starten mit dem offiziellen Start.
- **Shop:** Profilrahmen, Effekte, Namensfarben und Pakete, mit 20 % Rabatt für Fiber-Mitglieder. Gekauftes liegt im Inventar und lässt sich anlegen.
- **Aufgaben:** kleine Ziele, die Guthaben oder Abzeichen bringen.
- **Abonnements:** alle Pläne als Karten auf einer Seite, mit unserem Maskottchen Orbi.
- **Rechtliches:** Nutzungsbedingungen, Datenschutz, Wallet- und Guthabenbedingungen, Geschenkcodes, Abos, Shop und Aufgaben, Community-Regeln, Impressum und Lizenzen, alles in der App lesbar.

### Aussehen
- **12 Farbthemen:** sechs dunkle (Mitternacht, Sakura, Tiefsee, Wald, Code Dunkel, Code Gedimmt) und sechs helle (Zuckerwatte, Erdbeermilch, Lavendel, Minze, Pfirsich, Code Hell). Wird pro Konto gespeichert.
- Textgröße im Chat, kompakter Modus, Abstände zwischen Nachrichten.
- Einstellungen mit Unterkategorien: anklicken springt hin, beim Scrollen wandert die Markierung mit.
- Oben in der Mitte steht immer, wo du gerade bist. Rechts: Posteingang, Hilfe und mit dem Entwicklermodus die Entwickler-Werkzeuge.

### Sprache und Töne
- Animierte Knöpfe für Mikrofon und Ton, mit eigenen Schalter-Sounds.
- Mikrofon und Ausgabegerät wählen, Lautsprecher-Test und ein Mikrofontest, der dein Mikrofon roh und nach der Rauschunterdrückung zeigt, auf Wunsch mit Mithören.
- **Rauschunterdrückung:** ein neuronales Netz läuft komplett auf deinem PC und filtert Lüfter, Tastatur und Straßenlärm. "Stark" nutzt zwei Durchgänge und ein Sprach-Gate.
- Eigene UI-Sounds für Stumm, Ton aus, Nachrichten und den Start, tief und gedämpft, alles mit eigener Lautstärke.

## So sieht SUBNET aus (v0.1.008)

![Freunde und Direktchats](docs/promo/social.png)

![Server, Rollen und Rechte](docs/promo/server.png)

![Wallet und Zweitkonto](docs/promo/wallet.png)

| | |
|---|---|
| ![Direktchat](docs/screenshots/74-nativ-direktnachricht.png) | ![Profil mit Aktivität](docs/screenshots/73-nativ-profil-aktivitaet.png) |
| ![Rollen](docs/screenshots/78-nativ-rollen.png) | ![Kanalrechte](docs/screenshots/77-nativ-kanal-rechte.png) |
| ![Rechtsklick auf einen Kanal](docs/screenshots/76-nativ-rechtsklick-kanal.png) | ![Audit-Log](docs/screenshots/79-nativ-audit-log.png) |
| ![Wallet-Karte](docs/screenshots/81-nativ-wallet-karte.png) | ![Konten](docs/screenshots/80-nativ-konten.png) |
| ![Abzeichen](docs/screenshots/82-nativ-abzeichen-neu.png) | ![Verbindungen](docs/screenshots/83-nativ-verbindungen.png) |
| ![Servereinstellungen](docs/screenshots/84-nativ-servereinstellungen.png) | ![Rechte erklärt](docs/screenshots/85-nativ-rechte-erklaert.png) |

### Aus v0.1.007

| | |
|---|---|
| ![Emojis](docs/screenshots/68-nativ-emojis.png) | ![Sticker](docs/screenshots/69-nativ-sticker.png) |
| **Emojis:** Suche, Kategorien, Favoriten | **Sticker:** das Orbi-Paket, für alle kostenlos |
| ![Geschenk senden](docs/screenshots/70-nativ-geschenk-senden.png) | ![Fiber verschenken](docs/screenshots/72-nativ-fiber-verschenken.png) |
| **Geschenk senden:** Fiber oder Fiber Classic | **Fiber verschenken:** Nachricht, Laufzeit, Effekt |
| ![Geschenk im Chat](docs/screenshots/71-nativ-geschenk-im-chat.png) | |
| **Geschenk im Chat:** mit Konfetti, zurücknehmbar | |
| ![GIFs im Chat](docs/screenshots/57-nativ-gif-chat.png) | ![GIF-Favoriten](docs/screenshots/58-nativ-gif-favoriten.png) |
| **GIFs:** animiert im Chat, Herz für Favoriten | **GIF-Auswahl:** Favoriten und Suche |
| ![Farbthemen](docs/screenshots/59-nativ-farbthemen.png) | ![Abonnements](docs/screenshots/62-nativ-abonnements.png) |
| **Darstellung:** 12 Farbthemen, pro Konto gespeichert | **Abonnements:** alle Pläne mit Orbi |
| ![Shop](docs/screenshots/60-nativ-shop.png) | ![Wallet](docs/screenshots/61-nativ-wallet.png) |
| **Shop:** Rahmen, Effekte, Namensfarben, Pakete | **Wallet:** Guthaben, Zahlungsarten, Verlauf |
| ![Abzeichen-Stufen](docs/screenshots/63-nativ-abzeichen-stufen.png) | ![Mikrofon](docs/screenshots/64-nativ-mikrofon.png) |
| **Abzeichen-Stufen:** Konto-Alter, Fiber, Uplinks | **Mikrofon:** Test und Rauschunterdrückung |
| ![Aufgaben](docs/screenshots/66-nativ-aufgaben.png) | ![Geschenke](docs/screenshots/67-nativ-geschenke.png) |
| **Aufgaben:** kleine Ziele mit Belohnung | **Geschenkinventar:** Codes einlösen |
| ![Rechtliches](docs/screenshots/65-nativ-rechtliches.png) | |
| **Rechtliches:** alle Bedingungen in der App | |
| ![Start-Animation](docs/screenshots/53-nativ-start-animation.png) | ![Freund hinzufügen](docs/screenshots/55-nativ-freund-hinzufuegen.png) |
| **Start:** der Satellit zieht seine Bahn um das Logo | **Freund hinzufügen:** mit der SUBNET-ID |
| ![Tray-Menü](docs/screenshots/56-nativ-tray-menue.png) | ![Anmelden](docs/screenshots/41-nativ-anmelden.png) |
| **Tray-Menü:** Rechtsklick unten rechts, mit Update-Suche | **Anmelden:** Konto liegt nur auf deinem PC |
| ![Startseite](docs/screenshots/42-nativ-start.png) | |
| **Startseite:** Freunde, Anfragen, Fiber und "Gerade aktiv" | |
| ![Server-Chat](docs/screenshots/44-nativ-chat.png) | ![Server erstellen](docs/screenshots/43-nativ-server-erstellen.png) |
| **Server-Chat:** Kanäle, Nachrichten, Sprachkanäle | **Server erstellen:** eigene Icons für jede Vorlage |
| ![Einstellungen](docs/screenshots/52-nativ-konto-email.png) | ![Datenschutz](docs/screenshots/47-nativ-datenschutz.png) |
| **Mein Konto:** E-Mail, Passwort, Konto löschen | **Datenschutz:** Link-Schutz, Spamfilter, Anfragen |
| ![Abzeichen](docs/screenshots/54-nativ-abzeichen.png) | ![Status-Studio](docs/screenshots/51-nativ-status-studio.png) |
| **Abzeichen:** neu gestaltet, mit Glanz und Leuchten | **Status-Studio:** eigener animierter Status-Punkt |
| ![Fiber](docs/screenshots/49-nativ-fiber.png) | ![Uplinks](docs/screenshots/50-nativ-uplinks.png) |
| **Fiber:** die zwei Unterstützer-Stufen | **Uplinks:** was ein Server pro Stufe bekommt |

Was sich in jeder Version geändert hat: [CHANGELOG.md](CHANGELOG.md).

## Woran wir gerade arbeiten

- **Netzwerk-Update:** Geräte verbinden sich direkt, ohne zentralen Server. Damit kommen Freundschaftsanfragen, Direktnachrichten, Einladungen, Geschenke und gesendetes Guthaben auch auf anderen Geräten an. Auf einem PC laufen sie schon heute zwischen den Konten.
- **Sprach- und Videokanäle:** Bitrate, Videoqualität, Personenlimit und Region lassen sich schon einstellen. Anrufe direkt zwischen den Geräten kommen mit dem Netzwerk-Update.
- **Englisch als App-Sprache:** die Einstellung ist schon da, die Übersetzung aller Texte kommt als Nächstes. Danach Japanisch, Russisch, Spanisch und weitere.
- **Altersprüfung:** nötig fürs Guthaben-Senden an Freunde und für Kanäle ab 18.
- **Echte Zahlungen:** Kreditkarte, PayPal und Co. gehen mit dem offiziellen Start live. Bis dahin gibt es Guthaben über Geschenkcodes. Fiber lässt sich mit Guthaben schon kaufen.
- **Moderation fürs Team:** Meldungen und Nutzer-Prüfung.

Fertig ist bisher: lokale Konten mit Zweitkonto, Freunde und Direktchats, Server mit Vorlagen, Rollen, Rechten pro Kanal, Kick, Bann und Audit-Log, Chat mit GIFs, Stickern, Emojis, Geschenken und Formatierung, die 5 Status mit Status-Studio, Profile mit Aktivität, Spiel- und Spotify-Erkennung, Abzeichen mit Stufen, 12 Farbthemen, Wallet, Shop, Aufgaben, Rauschunterdrückung, eigene Sounds, Link-Schutz, Einstellungen und ein eigener Installer.

## Roadmap

| Phase | Inhalt | Stand |
|---|---|---|
| v0.0.x | Fundament, Anmeldung, Orbit-Intro, Updater | fertig |
| v0.1.x | Haupt-App: Server, Chat, Status, Profile, Abzeichen, Fiber-Vorschau | läuft |
| v0.2.x | Netzwerk: Geräte direkt verbinden, Direktnachrichten, Freunde | geplant |
| v0.3.x | Sprachkanäle und Anrufe | geplant |
| v1.0.000 | offizielle Veröffentlichung | wird von Sandro festgelegt |

## Für Entwickler

### Technik

| Ebene | Technik | Warum |
|---|---|---|
| Native App | Rust (`crates/subnet-native`) | zeichnet die Oberfläche selbst über die GPU (OpenGL, sonst Software), kein Browser, keine DLL |
| Kern-Logik | Rust-Crates in `crates/` | ohne UI-Abhängigkeiten, später auch für iOS und Android nutzbar |

### Ordner

```
assets/brand/        Logo (subnet-mark.png) und App-Icon
assets/sounds/       eigene UI-Sounds
crates/subnet-core/  plattformunabhängiger Kern: Konten, Daten, Medien, Sitzung, Versionen
crates/subnet-native/ die App (Oberfläche in ui/, Logik in src/)
crates/subnet-installer/ der Installer, der die App mitbringt
docs/legal/          alle rechtlichen Texte (auch in der App)
scripts/             Build-Helfer und Abzeichen-Codes
docs/                Designsystem, Screenshots
```

### Entwickeln

Voraussetzungen: Rust (stable), für die Sounds Node 20+.

```powershell
cargo run -p subnet-native
cargo test -p subnet-core
node scripts/sound/render-ui.mjs   # UI-Sounds neu erzeugen
```

### App bauen

```powershell
.\scripts\build-native.ps1
```

Legt die fertige `SUBNET.exe` (mit App-Icon) und daneben `SUBNET_Installer.exe` direkt in den Projektordner. Der Installer bringt die App mit, legt sie nach `%LOCALAPPDATA%\Programs\SUBNET`, erstellt Verknüpfungen und einen Eintrag unter "Apps", über den sie sich wieder entfernen lässt. Daten liegen in `%APPDATA%\net.subnet.desktop` und bleiben beim Deinstallieren erhalten.

Geschenkcodes für Guthaben, Fiber oder Shop-Artikel erzeugt `node scripts/grant-gift.mjs <SUBNET-ID> credit 10` (braucht den privaten Team-Schlüssel).

### Versionen

Intern SemVer (`0.1.8`), angezeigt als `v0.1.008`. `v1.0.000` ist die offizielle Veröffentlichung und wird nur von Sandro festgelegt.

---

<div align="center">

SUBNET ist proprietäre Software, siehe [LICENSE](LICENSE). © SUBNET

</div>
