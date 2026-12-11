<div align="center">

<img src="assets/brand/subnet-mark.png" width="120" alt="SUBNET Logo">

# SUBNET

**Die Chat-App für deine Leute. Läuft auf deinem PC, braucht keinen zentralen Server und kann trotzdem alles.**

![Version](https://img.shields.io/badge/version-v0.1.008-7c4dff?style=flat-square)
![Phase](https://img.shields.io/badge/phase-alpha-ff5fa2?style=flat-square)
![Plattform](https://img.shields.io/badge/plattform-Windows-2ec4d6?style=flat-square)
![Lizenz](https://img.shields.io/badge/lizenz-propriet%C3%A4r-8a849e?style=flat-square)

[Idee](#die-idee) · [Was SUBNET kann](#was-subnet-kann) · [Bilder](#bilder) · [Woran wir arbeiten](#woran-wir-gerade-arbeiten) · [Roadmap](#roadmap) · [Entwickeln](#entwickeln)

</div>

![SUBNET](docs/promo/hero.png)

> **Stand:** v0.1.008, Alpha. Es gibt noch keinen öffentlichen Download.

## Die Idee

Bei SUBNET gehört dein Chat dir. Konto, Server und Nachrichten liegen auf deinem Gerät, niemand in der
Mitte liest mit, und nichts geht verloren, weil irgendwo ein Rechenzentrum ausfällt. Später sprechen die
Geräte direkt miteinander.

- **Lokal zuerst:** alles läuft auf deinem PC, auch ohne Internet.
- **Das Wichtige ist gratis:** Nachrichten, Anrufe, eigene Server, GIF-Profilbilder und dein gezeichneter Status kosten nie etwas.
- **Eine echte App:** keine Webseite im Fenster, sondern ein eigenes Programm, das sofort startet und wenig Speicher braucht.
- **Sicher von Anfang an:** Links werden lokal geprüft, Abzeichen sind signiert, Passwörter mit Argon2 gehasht.

## Was SUBNET kann

### Freunde und Direktchats

![Freunde und Direktchats](docs/promo/social.png)

Freunde findest du über ihre SUBNET-ID oder den Benutzernamen. Im Direktchat steht ihr Profil daneben,
mit Status, "Befreundet seit" und dem, was sie gerade machen. SUBNET erkennt laufende Spiele und deinen
Spotify-Song, mit Cover, Titel und einer Zeitleiste, die mitläuft. Rechts auf der Startseite zeigt
"Gerade aktiv", wer was spielt oder hört.

### Server, Rollen und Rechte

![Server, Rollen und Rechte](docs/promo/server.png)

Server startest du leer oder mit einer Vorlage (Gaming, Freunde, Lerngruppe, Schulklub, Creator und Musik).
In den Servereinstellungen legst du Rollen an und gibst ihnen Rechte, sortiert in Allgemein, Mitglieder,
Textkanäle, Sprachkanäle und Erweitert. Jedes Recht ist in einem Satz erklärt, und eine eigene Seite
"Rechte erklärt" zeigt, wie alles zusammenspielt. Pro Kanal kannst du Rechte für einzelne Rollen erlauben,
sperren oder übernehmen. Die Rechte greifen wirklich: wer nicht schreiben darf, sieht eine gesperrte
Leiste, Slow Mode bremst, private Kanäle bleiben unsichtbar. Kick und Bann brauchen eine Begründung und
landen im Audit-Log.

### Wallet, Fiber und Zweitkonto

![Wallet und Zweitkonto](docs/promo/wallet.png)

Die Wallet ist eine animierte Karte mit deiner SUBNET-ID. Guthaben lädst du per Geschenkcode auf und
holst damit Fiber, Uplinks oder Sachen aus dem Shop. Mit Fiber kannst du ein Zweitkonto anlegen, das
Guthaben und Fortschritt mit deinem Hauptkonto teilt. Gewechselt wird mit einem Klick unten bei "Konten".

### Und außerdem

| Bereich | Was drin ist |
|---|---|
| **Chat** | Text- und Sprachkanäle, Bearbeiten mit Pfeil hoch, Formatierung (`**fett**`, `*kursiv*`, `~~durch~~`, `` `Code` ``), leises Tippen, Strg+K zum Springen |
| **GIFs, Sticker, Emojis** | ein Fenster für alles: GIFs mit Favoriten und Suche, das kostenlose Pippa-Stickerpaket, über 500 Emojis mit deutscher Suche |
| **Geschenke** | Fiber verschenken, mit Nachricht und Konfetti, zurücknehmbar, solange es keiner eingelöst hat |
| **Status** | Online, Beschäftigt, Nicht stören, Offline und ein fünfter, den du im Status-Studio Pixel für Pixel selbst zeichnest |
| **Profil** | Bild und Banner auch als GIF, Profilfarbe, Pronomen, Biografie, Verbindungen zu Spotify, Steam, Twitch und mehr |
| **Abzeichen** | Stufen für Konto-Alter, Fiber und Uplinks, dazu Alpha-Tester, Founder, Moderator, Early Supporter und Bug Hunter, alle fälschungssicher signiert |
| **Fiber** | freiwillige Unterstützung: größere Uploads, Uplinks für Server, Profil-Themes, Zweitkonto, 20 % Rabatt im Shop |
| **Shop und Aufgaben** | Profilrahmen, Effekte und Namensfarben, kleine Aufgaben mit Guthaben als Belohnung |
| **Aussehen** | 12 Farbthemen (sechs dunkle, sechs helle), Textgröße, kompakter Modus |
| **Sprache und Ton** | Rauschunterdrückung direkt auf deinem PC, Mikrofontest, eigene ruhige UI-Sounds. Der Nachrichtenton kommt nur, wenn du nicht schon im Chat bist |
| **Sicherheit** | Link-Schutz gegen gefälschte Domains und Lockwörter, Spamfilter für Nachrichtenanfragen |
| **Rechtliches** | alle Bedingungen, Datenschutz und das Impressum direkt in der App |

## Bilder

| | |
|---|---|
| ![Spotify-Karte mit Cover und Zeitleiste](docs/screenshots/87-nativ-spotify-karte.png) | ![Direktchat mit Profil](docs/screenshots/74-nativ-direktnachricht.png) |
| **Aktivität:** Cover, Song und wie weit er ist | **Direktchat:** Profil, Aktivität und Guthaben senden |
| ![Rollen und Rechte](docs/screenshots/78-nativ-rollen.png) | ![Rechte erklärt](docs/screenshots/85-nativ-rechte-erklaert.png) |
| **Rollen:** Rechte in Gruppen, jedes erklärt | **Rechte erklärt:** wie alles zusammenspielt |
| ![Kanalrechte](docs/screenshots/86-nativ-kanalrechte-gruppen.png) | ![Audit-Log](docs/screenshots/79-nativ-audit-log.png) |
| **Kanalrechte:** erlauben, sperren, übernehmen | **Audit-Log:** wer hat was wann gemacht |
| ![Wallet-Karte](docs/screenshots/81-nativ-wallet-karte.png) | ![Konten](docs/screenshots/80-nativ-konten.png) |
| **Wallet:** animierte Karte, Geschenkcodes | **Konten:** Haupt- und Zweitkonto |
| ![Emojis](docs/screenshots/68-nativ-emojis.png) | ![Sticker](docs/screenshots/69-nativ-sticker.png) |
| **Emojis:** Suche, Kategorien, Favoriten | **Sticker:** das Pippa-Paket, für alle gratis |
| ![Fiber verschenken](docs/screenshots/72-nativ-fiber-verschenken.png) | ![Status-Studio](docs/screenshots/51-nativ-status-studio.png) |
| **Geschenke:** Fiber mit Nachricht verschenken | **Status-Studio:** dein eigener Status-Punkt |
| ![Abzeichen](docs/screenshots/82-nativ-abzeichen-neu.png) | ![Farbthemen](docs/screenshots/59-nativ-farbthemen.png) |
| **Abzeichen:** Stufen und Sonderabzeichen | **Farbthemen:** 12 Stück, pro Konto |

Ältere Bilder liegen in [docs/screenshots](docs/screenshots). Was sich in jeder Version geändert hat, steht im [CHANGELOG](CHANGELOG.md).

## Woran wir gerade arbeiten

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
| v0.1.x | Haupt-App: Server, Rollen, Chat, Freunde, Profile, Abzeichen, Wallet, Fiber | läuft |
| v0.2.x | Netzwerk: Geräte direkt verbinden | geplant |
| v0.3.x | Sprachkanäle und Anrufe | geplant |
| v1.0.000 | offizielle Veröffentlichung | legt Sandro fest |

## Entwickeln

SUBNET ist in Rust geschrieben und zeichnet seine Oberfläche selbst über die GPU, ohne Browser.

```
assets/                  Logo, App-Icon und UI-Sounds
crates/subnet-core/      Kern ohne Oberfläche: Konten, Daten, Rechte, Medien
crates/subnet-native/    die App (Oberfläche in ui/, Logik in src/)
crates/subnet-installer/ der Installer
docs/                    Designsystem, Bilder, rechtliche Texte
scripts/                 Build-Helfer, Geschenkcodes
```

Voraussetzung ist Rust (stable), für die Sounds Node 20+.

```powershell
cargo run -p subnet-native
cargo test -p subnet-core -p subnet-native
.\scripts\build-native.ps1
```

Das Build-Skript legt `SUBNET.exe` und `SUBNET_Installer.exe` in den Projektordner. Der Installer
installiert nach `%LOCALAPPDATA%\Programs\SUBNET` und legt Verknüpfungen an. Deine Daten liegen in
`%APPDATA%\net.subnet.desktop` und bleiben beim Deinstallieren erhalten.

Versionen laufen intern als SemVer (`0.1.8`) und werden als `v0.1.008` angezeigt.

---

<div align="center">

SUBNET ist proprietäre Software, siehe [LICENSE](LICENSE). © SUBNET

</div>
