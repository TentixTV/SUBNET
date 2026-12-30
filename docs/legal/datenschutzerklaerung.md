*Entwurf. Vor der Veröffentlichung von einer Rechtsanwältin oder einem Rechtsanwalt prüfen lassen.*

# Datenschutzerklärung für SUBNET

Stand: 30.12.2026

Diese Datenschutzerklärung informiert Sie darüber, welche personenbezogenen Daten bei der Nutzung der Windows-App SUBNET (im Folgenden „SUBNET“ oder „App“) verarbeitet werden, wer dafür verantwortlich ist und welche Rechte Sie haben.

---

## 1. Verantwortlicher

Verantwortlicher im Sinne der Datenschutz-Grundverordnung (DSGVO) ist:

[Name des Betreibers]
[Anschrift]
E-Mail: [E-Mail-Adresse]
Telefon: [Telefon]

Ein Datenschutzbeauftragter ist nicht benannt, da hierzu keine gesetzliche Pflicht besteht. Für alle Fragen zum Datenschutz erreichen Sie uns unter der oben genannten E-Mail-Adresse.

## 2. Grundprinzip: so wenig wie möglich auf dem Server

2.1 SUBNET arbeitet „local-first“. Nachrichten, Server, Kanäle und Einstellungen werden auf Ihrem eigenen PC gespeichert. Ihre Chats liegen zusätzlich bei Ihrem Konto auf dem SUBNET-Server (Abschnitt 3), damit sie nach der Anmeldung auf jedem PC verfügbar sind. Auf dem PC ist es der Ordner:

`%APPDATA%\net.subnet.desktop`

2.2 Auf diese lokal gespeicherten Daten haben wir keinen Zugriff. Die Speicherung auf Ihrem Gerät ist für die von Ihnen gewünschte Funktion der App unbedingt erforderlich (§ 25 Abs. 2 Nr. 2 TDDDG).

2.3 Für Konten, Freundschaften, die Zustellung von Nachrichten, Anrufe und Updates betreiben wir den SUBNET-Server unter `subnet.tentix.space`. Was dort liegt, steht in Abschnitt 3.

## 3. Was auf dem SUBNET-Server liegt

### 3.1 Konto

- Benutzername und Anzeigename
- Passwort, nur als Hash-Wert (Argon2), den auch wir nicht zurückrechnen können
- freiwillig: E-Mail-Adresse und Telefonnummer
- Zeitpunkt der Registrierung und der letzten Anmeldung, dazu die laufende Nummer des Kontos
- Sitzungen (Anmeldungen auf Geräten), gespeichert nur als Hash-Wert
- bei Konten, die das SUBNET-Team angelegt hat: ein Hash-Wert der IP-Adresse jeder Anmeldung, damit die Einführung an einem neuen Ort einmal erscheint. Die IP-Adresse selbst wird nicht gespeichert.

### 3.2 Öffentliches Profil

Profilbild, Banner, Profilfarbe, Status, Über mich, Board (Lieblingsspiele) und Abzeichen. Diese Angaben sehen andere Nutzerinnen und Nutzer.

### 3.3 Freundschaften und Status

Ihre Freundesliste, offene Anfragen, Online-Status und, wenn Sie das in den Einstellungen erlauben, Ihre aktuelle Aktivität (zum Beispiel welches Spiel läuft oder welcher Song gerade spielt).

### 3.4 Nachrichten

Direktnachrichten werden auf Ihrem Gerät für die Zustellung verschlüsselt. Der Server speichert sie verschlüsselt nur so lange, bis das Gerät der Empfängerin oder des Empfängers sie abgeholt hat, und löscht diese Zustellung danach.

Damit Ihre Chats zu Ihrem Konto gehören, speichert der Server außerdem eine Kopie: Nachrichten, Bilder, Reaktionen, Gruppen, angeheftete Nachrichten, Lesezeichen, Erinnerungen, den Lesestand und die Schlüssel Ihrer Chats und Server. Diese Kopie wird verschlüsselt gespeichert. Der Schlüssel dazu liegt ab Version 0.4.060 ebenfalls bei Ihrem Konto auf dem Server, damit Ihre Chats auf jedem PC ohne weitere Eingabe da sind. Die Chats sind damit nicht mehr Ende-zu-Ende verschlüsselt: Der Betreiber des Servers könnte die Kopie technisch öffnen. Wir tun das nicht, außer wir sind gesetzlich dazu verpflichtet. Ihr Passwort wird beim Anmelden verschlüsselt an den Server übertragen, dort geprüft und nicht im Klartext gespeichert. Der Server sieht, wie viele Einträge es gibt, wie groß sie sind und wann sie sich ändern. Löschen Sie eine Nachricht, wird auch der Inhalt ihrer Kopie gelöscht.

### 3.5 Anrufe

Bei Sprach- und Videoanrufen leitet ein Anrufraum auf dem Server Ton und Bild zwischen den Beteiligten weiter. Die Verbindung ist per TLS verschlüsselt. Ton und Bild werden weder gespeichert noch aufgezeichnet. Im Chat erscheint nur ein Hinweis auf den Anruf und seine Dauer.

### 3.6 Sicherheit und Moderation

Meldungen, die Sie absenden, Verwarnungen, Stummschaltungen, Sperren und Notizen des Teams zu einem Konto. Rechtsgrundlage ist unser berechtigtes Interesse an einer sicheren Plattform und die Erfüllung gesetzlicher Pflichten (Art. 6 Abs. 1 lit. c und f DSGVO, Digital Services Act).

Bewerben Sie sich für das SUBNET-Team, speichern wir den gewünschten Rang, Ihr Alter, Ihre Zeitangabe, Ihre Texte und die Entscheidung mit unserer Antwort. Das sehen nur Admins. Eine offene Bewerbung können Sie jederzeit zurückziehen, dann wird sie gelöscht. Mit Ihrem Konto werden alle Bewerbungen gelöscht. Rechtsgrundlage ist die Bearbeitung Ihrer Anfrage (Art. 6 Abs. 1 lit. b DSGVO).

### 3.7 Rechtsgrundlage

Die Verarbeitung erfolgt zur Bereitstellung der App und damit zur Erfüllung des Nutzungsvertrags (Art. 6 Abs. 1 lit. b DSGVO).

### 3.8 Hosting

Der SUBNET-Server läuft bei [Hosting-Anbieter] in einem Rechenzentrum in der EU.

## 4. Was auf Ihrem PC liegt

4.1 Notizen zu Freunden und Ihre Einstellungen bleiben nur auf Ihrem PC. Nachrichten, Lesezeichen und Erinnerungen liegen auf Ihrem PC und zusätzlich bei Ihrem Konto auf dem SUBNET-Server (Abschnitt 3).

4.2 Den Aktivitätsverlauf (was Sie gespielt und gehört haben). Er lässt sich in den Einstellungen ausblenden und löschen.

4.3 Mikrofon und Kamera werden nur verwendet, wenn Sie einen Anruf führen, einem Sprachkanal beitreten oder die Vorschau in den Einstellungen öffnen.

4.4 Welche Spiele laufen und welche Musik spielt, erkennt SUBNET auf Ihrem PC. Weitergegeben wird nur, was Sie als Aktivität teilen.

## 5. Updates

5.1 SUBNET prüft beim Start, ob es eine neue Version gibt, und lädt Updates vom SUBNET-Server. Jedes Update ist digital signiert, damit keine fremde Datei installiert wird.

5.2 Dabei werden technisch bedingt Ihre IP-Adresse, Datum und Uhrzeit sowie die installierte Version übertragen. Rechtsgrundlage ist unser berechtigtes Interesse, Ihnen Sicherheits- und Funktionsupdates bereitzustellen (Art. 6 Abs. 1 lit. f DSGVO).

## 6. Externe Dienste

### 6.1 GIF-Suche

Für die GIF-Suche nutzt SUBNET einen externen GIF-Dienst. Die Suche läuft über den SUBNET-Server, sodass der Anbieter Ihre IP-Adresse bei der Suche nicht erfährt. Beim Anzeigen werden die GIF-Dateien direkt vom Anbieter geladen, dabei sieht er Ihre IP-Adresse.

### 6.2 Eigene Emojis

Wenn Sie in den Einstellungen nach Emojis von emoji.gg suchen, werden Suchbegriff und IP-Adresse an emoji.gg übertragen.

### 6.3 Verknüpfungen

Wenn Sie ein anderes Konto verknüpfen (zum Beispiel X, Twitch, Spotify, Steam oder Xbox), werden Sie zur Anmeldeseite dieses Dienstes weitergeleitet. Wir erhalten nur den Namen und die Kennung Ihres Kontos dort und speichern sie auf dem SUBNET-Server, damit sie in Ihrem Profil erscheinen. Sie können eine Verknüpfung jederzeit wieder lösen.

### 6.4 Bilder von Spielen und Minecraft-Servern

Zeigt SUBNET ein Spiel an, lädt es dessen Bild aus dem Steam-Store, aus der App-Suche von Apple oder von Wikipedia. Dabei werden der Name des Spiels und Ihre IP-Adresse an den jeweiligen Anbieter übertragen. Das Bild wird danach auf Ihrem Gerät gespeichert. Läuft auf Ihrem PC ein Spiel über Steam, fragt SUBNET dessen Namen im Steam-Store ab.

Spielen Sie Minecraft auf einem öffentlichen Server, liest SUBNET dessen Adresse aus der Protokolldatei des Spiels und fragt den Server nach seinem Bild. Adressen, die nur aus Zahlen bestehen oder in Ihrem Heimnetz liegen, werden weder angezeigt noch abgefragt.

### 6.5 Rechtsgrundlage

Die Übertragung findet nur statt, wenn Sie die jeweilige Funktion aktiv nutzen. Rechtsgrundlage ist die Erfüllung des Nutzungsvertrags (Art. 6 Abs. 1 lit. b DSGVO).

## 7. Kostenpflichtige Produkte und Zahlungsabwicklung (geplant)

7.1 Kostenpflichtige Produkte sind geplant, aber noch nicht verfügbar. Dazu gehören die Abonnements „Fiber“ und „Fiber Classic“, „Uplinks“ für Server, ein Shop für kosmetische Gegenstände, SUBNET-Guthaben, Geschenk- und Einlösecodes sowie Quests mit Belohnungen. Dieser Abschnitt gilt, sobald diese Produkte verfügbar sind.

7.2 Für die Abwicklung eines Kaufs verarbeiten wir die dafür nötigen Daten, zum Beispiel das gekaufte Produkt, Preis, Zeitpunkt, eine Bestell- oder Transaktionsnummer, den Status der Zahlung und, soweit für die Kaufbestätigung nötig, Ihre E-Mail-Adresse. Rechtsgrundlage ist die Erfüllung des Vertrags (Art. 6 Abs. 1 lit. b DSGVO) und die Erfüllung gesetzlicher Aufbewahrungspflichten (Art. 6 Abs. 1 lit. c DSGVO).

7.3 Zahlungen werden über folgende Zahlungsdienstleister abgewickelt:

| Zahlungsart | Anbieter | Rolle |
|---|---|---|
| Kreditkarte (Visa, Mastercard) | Abwicklung über einen Zahlungsdienstleister, z. B. Stripe; beteiligt sind außerdem das jeweilige Kartennetzwerk und die kartenausgebende Bank | Zahlungsdienstleister, Kartennetzwerk und Bank verarbeiten die Zahlungsdaten in eigener Verantwortung |
| Stripe | Stripe Payments Europe, Limited, Dublin, Irland | eigenständiger Verantwortlicher für die Zahlungsabwicklung, Betrugsprävention und gesetzliche Pflichten |
| PayPal | PayPal (Europe) S.à r.l. et Cie, S.C.A., Luxemburg | eigenständiger Verantwortlicher für die Zahlungsabwicklung |
| Sofort | Sofort GmbH (Klarna-Gruppe) | eigenständiger Verantwortlicher für die Zahlungsabwicklung |

7.4 Wenn Sie eine Zahlungsart auswählen, geben Sie Ihre Zahlungsdaten (zum Beispiel Kartennummer, PayPal-Zugangsdaten oder Bankdaten) direkt beim jeweiligen Anbieter ein. SUBNET speichert keine vollständigen Kartennummern. Wir erhalten vom Anbieter nur die Informationen, die wir zur Abwicklung brauchen, zum Beispiel ob die Zahlung erfolgreich war, eine Transaktionsnummer und gegebenenfalls die letzten Ziffern der Karte.

7.5 Die Zahlungsdienstleister können Daten auch zur Betrugsprävention und Bonitätsprüfung verarbeiten und dabei Daten in Länder außerhalb der EU übermitteln. Einzelheiten finden Sie in den Datenschutzhinweisen der jeweiligen Anbieter.

## 8. Keine Cookies, kein Tracking

Die App verwendet keine Cookies, keine Analyse- oder Tracking-Werkzeuge und keine Werbe-Netzwerke. Wir verkaufen keine Daten.

## 9. Speicherdauer

9.1 Auf Ihrem PC gespeicherte Daten bleiben auf Ihrem PC, bis Sie sie löschen, zum Beispiel indem Sie den Ordner `%APPDATA%\net.subnet.desktop` entfernen.

9.2 Kontodaten auf dem SUBNET-Server speichern wir, solange Ihr Konto besteht. Nach der Löschung des Kontos werden sie gelöscht, soweit keine gesetzlichen Pflichten oder ein laufender Moderationsfall entgegenstehen. Die Zustellung einer Nachricht löscht der Server, sobald sie abgeholt und gespeichert ist, spätestens beim Löschen des Kontos. Die Kopie Ihrer Chats bleibt, bis Sie die Nachrichten oder Ihr Konto löschen.

9.3 Inhalte, die Sie an andere gesendet haben, liegen auch auf deren Geräten. Diese Kopien können wir nicht löschen.

9.4 Daten zu Käufen speichern wir, solange es für die Vertragsabwicklung nötig ist, und darüber hinaus nur, soweit gesetzliche Aufbewahrungspflichten bestehen (insbesondere nach § 147 AO und § 257 HGB, je nach Art der Unterlage bis zu zehn Jahre).

9.5 Wie lange der GIF-Anbieter, emoji.gg und die Zahlungsdienstleister Daten speichern, richtet sich nach deren eigenen Datenschutzhinweisen.

## 10. Ihre Rechte

10.1 Sie haben nach der DSGVO folgende Rechte:

- Auskunft über Ihre Daten (Art. 15 DSGVO),
- Berichtigung unrichtiger Daten (Art. 16 DSGVO),
- Löschung (Art. 17 DSGVO),
- Einschränkung der Verarbeitung (Art. 18 DSGVO),
- Datenübertragbarkeit (Art. 20 DSGVO),
- Widerspruch gegen Verarbeitungen auf Grundlage von Art. 6 Abs. 1 lit. f DSGVO aus Gründen, die sich aus Ihrer besonderen Situation ergeben (Art. 21 DSGVO),
- Widerruf einer erteilten Einwilligung mit Wirkung für die Zukunft (Art. 7 Abs. 3 DSGVO).

10.2 Daten auf Ihrem PC können Sie jederzeit selbst einsehen, ändern und löschen. Ihr Profil ändern Sie direkt in der App. Für alle Daten auf dem SUBNET-Server, etwa eine Auskunft oder die Löschung Ihres Kontos, wenden Sie sich an [E-Mail-Adresse].

## 11. Beschwerderecht

Sie haben das Recht, sich bei einer Datenschutz-Aufsichtsbehörde zu beschweren, insbesondere in dem Mitgliedstaat Ihres Aufenthaltsorts, Ihres Arbeitsplatzes oder des Orts des mutmaßlichen Verstoßes (Art. 77 DSGVO). Die für uns zuständige Aufsichtsbehörde ist:

Der Hamburgische Beauftragte für Datenschutz und Informationsfreiheit, Ludwig-Erhard-Str. 22, 20459 Hamburg

## 12. Minderjährige

SUBNET richtet sich an Personen ab 16 Jahren. Personen unter 16 Jahren dürfen kein Konto erstellen. Erfahren wir, dass Daten einer Person unter 16 Jahren an uns übermittelt wurden, löschen wir diese, soweit sie bei uns vorliegen.

## 13. Datensicherheit

Wir setzen angemessene technische und organisatorische Maßnahmen ein, um Ihre Daten zu schützen. Dazu gehören Passwörter nur als Hash-Wert, eine verschlüsselt gespeicherte Kopie Ihrer Chats, verschlüsselte Verbindungen (HTTPS und TLS) zum SUBNET-Server und digital signierte Updates. Bitte schützen Sie auch Ihren PC, zum Beispiel durch ein Benutzerpasswort und aktuelle Sicherheitsupdates, da Ihre Daten dort gespeichert sind.

## 14. Änderungen dieser Datenschutzerklärung

Wir passen diese Datenschutzerklärung an, wenn sich die App oder die Rechtslage ändert, zum Beispiel beim Start der kostenpflichtigen Produkte. Die jeweils aktuelle Fassung finden Sie in der App unter Einstellungen, Regeln & Rechtliches.
