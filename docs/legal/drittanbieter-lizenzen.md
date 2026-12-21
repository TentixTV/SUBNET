*Entwurf. Vor der Veröffentlichung von einer Rechtsanwältin oder einem Rechtsanwalt prüfen lassen.*

# Drittanbieter-Lizenzen

Stand: 10.12.2026

SUBNET selbst ist proprietäre Software ([Name des Betreibers], alle Rechte vorbehalten). SUBNET verwendet jedoch Open-Source-Bibliotheken und Schriften anderer Urheberinnen und Urheber. Wir danken allen, die diese Projekte entwickeln. Die folgenden Hinweise erfüllen die Lizenzbedingungen dieser Bestandteile.

---

## 1. Benutzeroberfläche: Slint

Die Benutzeroberfläche von SUBNET ist mit **Slint** gebaut (Pakete `slint` 1.19.1 und `slint-build` 1.19.1; Urheberrechtshinweis siehe Paket).

Slint wird von SUBNET unter der **Slint Royalty-free License** (Slint Royalty-free Desktop, Mobile, and Web Applications License v2.0) verwendet. Slint ist außerdem unter GPL-3.0-only und einer kommerziellen Lizenz erhältlich; diese Lizenzen nutzt SUBNET nicht.

## 2. Direkte Abhängigkeiten von `subnet-core`

| Paket | Version | Zweck | Lizenz |
|---|---|---|---|
| argon2 | 0.5.3 | Passwort-Hashing | MIT OR Apache-2.0 |
| rand_core | 0.6.4 | Zufallszahlen | MIT OR Apache-2.0 |
| serde | 1.0.230 | Serialisierung | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | JSON | MIT OR Apache-2.0 |
| thiserror | 2.0.21 | Fehlerbehandlung | MIT OR Apache-2.0 |

Nur zum Testen (nicht Teil der ausgelieferten App):

| Paket | Version | Zweck | Lizenz |
|---|---|---|---|
| tempfile | 3.27.0 | temporäre Dateien in Tests | MIT OR Apache-2.0 |

## 3. Direkte Abhängigkeiten von `subnet-native`

| Paket | Version | Zweck | Lizenz |
|---|---|---|---|
| slint | 1.19.1 | Benutzeroberfläche | Slint Royalty-free License 2.0 (siehe Abschnitt 1) |
| rodio | 0.23.0 | Audiowiedergabe | MIT OR Apache-2.0 |
| chrono | 0.4.45 | Datum und Uhrzeit | MIT OR Apache-2.0 |
| png | 0.17.16 | PNG-Bilder | MIT OR Apache-2.0 |
| arboard | 3.7.0 | Zwischenablage | MIT OR Apache-2.0 |
| rfd | 0.15.4 | Dateidialoge | MIT |
| ed25519-dalek | 2.2.0 | digitale Signaturen | BSD-3-Clause |
| base64 | 0.22.1 | Base64-Kodierung | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | JSON | MIT OR Apache-2.0 |
| tray-icon | 0.28.0 | Symbol im Infobereich | MIT OR Apache-2.0 |
| ureq | 3.6.0 | HTTPS-Anfragen (Update-Prüfung) | MIT OR Apache-2.0 |

Nur zum Bauen der App (Build-Werkzeuge):

| Paket | Version | Zweck | Lizenz |
|---|---|---|---|
| slint-build | 1.19.1 | Übersetzen der Oberflächendateien | Slint Royalty-free License 2.0 (siehe Abschnitt 1) |
| embed-resource | 3.0.12 | Windows-Ressourcen (z. B. App-Symbol) | MIT |

## 4. Indirekte Abhängigkeiten

Die oben genannten Bibliotheken verwenden ihrerseits weitere Open-Source-Bibliotheken (indirekte Abhängigkeiten). Deren Lizenzen sind überwiegend MIT, Apache-2.0, BSD, ISC, Zlib oder vergleichbare freizügige Lizenzen. Die vollständige Liste mit allen Lizenztexten: siehe Paket bzw. [Ort der vollständigen Lizenzliste].

## 5. Schriften

| Schrift | Lizenz |
|---|---|
| Manrope | SIL Open Font License 1.1 (© The Manrope Project Authors) |
| Sora | SIL Open Font License 1.1 (© The Sora Project Authors) |
| Bebas Neue | SIL Open Font License 1.1 (© 2010 Dharma Type) |
| Bungee | SIL Open Font License 1.1 (© The Bungee Project Authors) |
| Caveat | SIL Open Font License 1.1 (© The Caveat Project Authors) |
| Monoton | SIL Open Font License 1.1 (© 2011 Vernon Adams) |
| Orbitron | SIL Open Font License 1.1 (© The Orbitron Project Authors) |
| Pacifico | SIL Open Font License 1.1 (© The Pacifico Project Authors) |
| Press Start 2P | SIL Open Font License 1.1 (© The Press Start 2P Project Authors) |
| Righteous | SIL Open Font License 1.1 (© 2011 Brian J. Bonislawsky, Astigmatic) |
| Rubik Glitch | SIL Open Font License 1.1 (© The Rubik Filtered Project Authors) |
| VT323 | SIL Open Font License 1.1 (© The VT323 Project Authors) |

Die SIL Open Font License 1.1 erlaubt die Verwendung, Einbettung und Weitergabe der Schriften zusammen mit Software. Die Schriften selbst dürfen nicht einzeln verkauft werden. Die Lizenztexte liegen im Quellcode unter `crates/subnet-native/ui/fonts/licenses`.

## 6. Lizenztexte

Die Lizenzbedingungen der oben genannten Lizenzen verlangen, dass der Urheberrechtshinweis und der Lizenztext mitgeliefert werden. Die vollständigen Lizenztexte sind hier abrufbar:

- MIT License: https://opensource.org/license/mit
- Apache License 2.0: https://www.apache.org/licenses/LICENSE-2.0
- BSD 3-Clause License: https://opensource.org/license/bsd-3-clause
- SIL Open Font License 1.1: https://openfontlicense.org
- Slint Royalty-free License 2.0: https://slint.dev/terms-and-conditions

Die Urheberrechtshinweise der einzelnen Pakete sind in den jeweiligen Paketen enthalten (siehe Paket).
