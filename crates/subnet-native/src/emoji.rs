//! The emoji in the picker, grouped, each with German search words.

pub struct Cat {
    pub id: &'static str,
    pub label: &'static str,
    /// one emoji per line: "<emoji> <words>"
    pub list: &'static str,
}

pub const CATS: [Cat; 8] = [
    Cat {
        id: "smileys",
        label: "Smileys",
        list: "😀 grinsen lachen freude
😃 grinsen große augen
😄 lachen freude
😁 strahlen grinsen
😆 lachen zusammengekniffen
😅 schweiß lachen erleichtert
🤣 rofl lachen boden
😂 tränen lachen lol
🙂 lächeln
🙃 kopfüber ironie
😉 zwinkern
😊 lächeln rot
😇 heiligenschein engel
🥰 verliebt herzen
😍 herzaugen verliebt
🤩 sterne begeistert
😘 kuss
😗 kuss
😚 kuss augen zu
😋 lecker zunge
😛 zunge
😜 zunge zwinkern
🤪 verrückt
😝 zunge augen zu
🤑 geld
🤗 umarmung
🤭 hand vor mund kichern
🤫 psst leise
🤔 nachdenken denken
🫡 salut
🤐 mund zu
🤨 augenbraue skeptisch
😐 neutral
😑 ausdruckslos
😶 ohne mund sprachlos
🫥 unsichtbar
😏 grinsen schief
😒 genervt
🙄 augenrollen
😬 grimasse
😮‍💨 ausatmen
🤥 lügen
😌 erleichtert
😔 nachdenklich traurig
😪 müde schläfrig
🤤 sabbern
😴 schlafen zzz
😷 maske krank
🤒 fieber krank
🤕 verletzt
🤢 übel
🤮 kotzen
🥵 heiß schwitzen
🥶 kalt frieren
🥴 benommen
😵 schwindelig
🤯 kopf explodiert
🤠 cowboy
🥳 party feiern
🥸 verkleidung
😎 cool sonnenbrille
🤓 nerd brille
🧐 monokel
😕 verwirrt
🫤 skeptisch
😟 besorgt
🙁 traurig
😮 staunen
😯 still staunen
😲 erstaunt
😳 rot verlegen
🥺 bitte flehen
🥹 rührung tränen
😦 besorgt
😧 gequält
😨 angst
😰 angstschweiß
😥 enttäuscht erleichtert
😢 weinen träne
😭 heulen weinen
😱 schreien angst
😖 verzweifelt
😣 durchhalten
😞 enttäuscht
😓 schweiß
😩 erschöpft
😫 müde fertig
🥱 gähnen
😤 schnauben triumph
😡 wütend
😠 sauer
🤬 fluchen
😈 teufel grinsen
👿 teufel wütend
💀 totenkopf tot
☠️ totenkopf
💩 kacke
🤡 clown
👻 geist
👽 alien
🤖 roboter
😺 katze lachen
😹 katze tränen
😻 katze herzaugen
😼 katze schief
🙀 katze erschrocken
😿 katze weinen",
    },
    Cat {
        id: "people",
        label: "Menschen",
        list: "👋 winken hallo
🤚 hand
✋ hand stopp
🖐️ hand finger
🖖 vulkanier
👌 ok
🤌 italienisch finger
🤏 bisschen
✌️ peace victory
🤞 daumen drücken
🫰 herz finger
🤟 love you
🤘 rock
🤙 ruf mich an
👈 links zeigen
👉 rechts zeigen
👆 hoch zeigen
👇 runter zeigen
☝️ zeigefinger
👍 daumen hoch gut
👎 daumen runter schlecht
✊ faust
👊 faust schlag
🤛 faust links
🤜 faust rechts
👏 klatschen applaus
🙌 hände hoch feiern
🫶 herz hände
👐 offene hände
🤲 hände
🤝 handschlag deal
🙏 bitte danke beten
✍️ schreiben
💅 nagellack
🤳 selfie
💪 stark muskel
🧠 gehirn
👀 augen schauen
👁️ auge
👅 zunge
👄 mund
🫦 lippe beißen
👶 baby
🧒 kind
👦 junge
👧 mädchen
🧑 person
👱 blond
👨 mann
👩 frau
🧓 älter
👴 opa
👵 oma
🙍 schmollen
🙎 schmollen
🙅 nein
🙆 ok
💁 info
🙋 melden hand hoch
🧏 gehörlos
🙇 verbeugen
🤦 facepalm
🤷 schulterzucken egal
🧑‍💻 programmierer computer
🧑‍🎤 sänger
🧑‍🚀 astronaut
🥷 ninja
🦸 superheld
🧙 zauberer
🧛 vampir
🧜 meerjungfrau
🧚 fee
💃 tanzen
🕺 tanzen
🗣️ sprechen
👥 leute
🫂 umarmen",
    },
    Cat {
        id: "nature",
        label: "Tiere und Natur",
        list: "🐶 hund
🐱 katze
🐭 maus
🐹 hamster
🐰 hase
🦊 fuchs
🐻 bär
🐼 panda
🐨 koala
🐯 tiger
🦁 löwe
🐮 kuh
🐷 schwein
🐸 frosch
🐵 affe
🙈 affe nichts sehen
🙉 affe nichts hören
🙊 affe nichts sagen
🐔 huhn
🐧 pinguin
🐦 vogel
🐤 küken
🦆 ente
🦅 adler
🦉 eule
🦇 fledermaus
🐺 wolf
🐗 wildschwein
🐴 pferd
🦄 einhorn
🐝 biene
🐛 raupe
🦋 schmetterling
🐌 schnecke
🐞 marienkäfer
🐢 schildkröte
🐍 schlange
🦖 dino t-rex
🐙 oktopus
🦑 tintenfisch
🦀 krabbe
🐠 fisch
🐬 delfin
🐳 wal
🦈 hai
🐊 krokodil
🦒 giraffe
🐘 elefant
🦥 faultier
🦦 otter
🐾 pfoten
🌵 kaktus
🎄 weihnachtsbaum
🌲 tanne
🌳 baum
🌴 palme
🌱 pflanze keim
🍀 kleeblatt glück
🍁 ahorn herbst
🍂 laub herbst
🍄 pilz
🌷 tulpe
🌹 rose
🌸 kirschblüte sakura
🌼 blume
🌻 sonnenblume
🌞 sonne
🌝 mond gesicht
🌙 mond
⭐ stern
🌟 stern glitzer
✨ funkeln glitzer
⚡ blitz
🔥 feuer
🌈 regenbogen
☀️ sonne
⛅ wolken sonne
☁️ wolke
🌧️ regen
⛈️ gewitter
❄️ schnee
☃️ schneemann
💧 tropfen
🌊 welle
🪐 planet
🌍 erde welt",
    },
    Cat {
        id: "food",
        label: "Essen und Trinken",
        list: "🍏 apfel grün
🍎 apfel
🍐 birne
🍊 orange
🍋 zitrone
🍌 banane
🍉 melone
🍇 trauben
🍓 erdbeere
🫐 blaubeeren
🍒 kirschen
🍑 pfirsich
🥭 mango
🍍 ananas
🥥 kokosnuss
🥝 kiwi
🍅 tomate
🥑 avocado
🥦 brokkoli
🌶️ chili scharf
🌽 mais
🥕 karotte
🥔 kartoffel
🥐 croissant
🥨 brezel
🧀 käse
🥚 ei
🍳 spiegelei
🥓 speck
🥩 steak
🍗 hähnchen
🍔 burger
🍟 pommes
🍕 pizza
🌭 hotdog
🥪 sandwich
🌮 taco
🌯 burrito
🥙 döner
🍝 nudeln spaghetti
🍜 ramen
🍣 sushi
🍙 reisball
🍚 reis
🍦 eis
🍩 donut
🍪 keks
🎂 geburtstag kuchen
🍰 kuchen
🧁 cupcake
🍫 schokolade
🍬 bonbon
🍭 lolli
🍿 popcorn
☕ kaffee
🍵 tee
🧋 bubble tea
🥤 becher
🧃 saft
🍺 bier
🍻 prost bier
🥂 anstoßen sekt
🍷 wein
🍹 cocktail
🧊 eiswürfel",
    },
    Cat {
        id: "activity",
        label: "Aktivitäten",
        list: "⚽ fußball
🏀 basketball
🏈 football
⚾ baseball
🎾 tennis
🏐 volleyball
🏓 tischtennis
🏸 badminton
🥊 boxen
🥋 kampfsport
⛳ golf
⛸️ schlittschuh
🎿 ski
🛹 skateboard
🏆 pokal sieg
🥇 gold erster
🥈 silber zweiter
🥉 bronze dritter
🏅 medaille
🎮 controller zocken gaming
🕹️ joystick arcade
🎲 würfel
🧩 puzzle
♟️ schach
🎯 ziel treffer
🎳 bowling
🎰 spielautomat
🎨 malen kunst
🎬 film klappe
🎤 mikrofon singen
🎧 kopfhörer musik
🎼 noten
🎹 klavier
🥁 schlagzeug
🎸 gitarre
🎻 geige
🎺 trompete
🎉 party konfetti
🎊 konfetti
🎈 ballon
🎁 geschenk
🎀 schleife
🎃 kürbis halloween
🎆 feuerwerk
🎇 wunderkerze
🧨 böller",
    },
    Cat {
        id: "travel",
        label: "Reisen und Orte",
        list: "🚗 auto
🚕 taxi
🚌 bus
🏎️ rennwagen
🚓 polizei
🚑 krankenwagen
🚒 feuerwehr
🚲 fahrrad
🛴 roller
🏍️ motorrad
🚂 zug lok
🚄 schnellzug
✈️ flugzeug
🚀 rakete
🛸 ufo
🚁 hubschrauber
⛵ segelboot
🚢 schiff
⚓ anker
🗺️ karte
🧭 kompass
🏔️ berg
🌋 vulkan
🏕️ camping
🏖️ strand
🏝️ insel
🏠 haus
🏡 haus garten
🏢 büro
🏥 krankenhaus
🏫 schule
🏰 burg schloss
🗼 turm
🗽 freiheitsstatue
🎡 riesenrad
🎢 achterbahn
🌃 nacht stadt
🌆 abend stadt
🌅 sonnenaufgang
🌌 milchstraße sterne",
    },
    Cat {
        id: "objects",
        label: "Objekte",
        list: "⌚ uhr
📱 handy
💻 laptop
⌨️ tastatur
🖥️ computer bildschirm
🖱️ maus
💾 diskette speichern
💿 cd
📷 kamera
🎥 filmkamera
📺 fernseher
📻 radio
🔋 akku
🔌 stecker
💡 idee glühbirne
🔦 taschenlampe
🕯️ kerze
💸 geld fliegt
💰 geldsack
💎 diamant
🔧 schraubenschlüssel
🔨 hammer
🛠️ werkzeug
⚙️ zahnrad
🔗 link
🧲 magnet
🔮 kristallkugel
💊 pille
🧸 teddy
🛒 einkaufswagen
✉️ brief
📦 paket
📝 notiz
📌 pin
📎 büroklammer
✂️ schere
🔒 schloss zu
🔓 schloss offen
🔑 schlüssel
🗝️ alter schlüssel
🛡️ schild
⚔️ schwerter
🏹 bogen
📚 bücher
📖 buch
🔔 glocke
📣 megafon
💬 sprechblase
💭 gedankenblase
🗑️ mülleimer",
    },
    Cat {
        id: "symbols",
        label: "Symbole",
        list: "❤️ herz rot liebe
🧡 herz orange
💛 herz gelb
💚 herz grün
💙 herz blau
💜 herz lila
🖤 herz schwarz
🤍 herz weiß
🤎 herz braun
💔 gebrochenes herz
❤️‍🔥 herz feuer
💕 zwei herzen
💞 herzen kreisen
💓 herz schlägt
💗 herz wächst
💖 herz glitzer
💘 herz pfeil
💝 herz schleife
💯 hundert
💢 wut
💥 knall
💫 schwindelig sterne
💦 schweiß tropfen
💨 weg rennen
🕳️ loch
💤 schlafen zzz
✅ haken erledigt ja
☑️ abgehakt
✔️ haken
❌ kreuz nein
❎ kreuz
➕ plus
➖ minus
❓ frage
❔ frage weiß
❗ ausrufezeichen
‼️ doppelt ausruf
⁉️ ausruf frage
⚠️ warnung
🚫 verboten
⛔ stopp
🔞 ab 18
♻️ recycling
🆗 ok
🆕 neu
🆒 cool
🆙 up
🔝 top
🔴 rot kreis
🟠 orange kreis
🟡 gelb kreis
🟢 grün kreis
🔵 blau kreis
🟣 lila kreis
⚫ schwarz kreis
⚪ weiß kreis
🔺 dreieck
🔻 dreieck runter
▶️ abspielen
⏸️ pause
⏩ vorspulen
🔁 wiederholen
🎵 note musik
🎶 noten musik
➡️ pfeil rechts
⬅️ pfeil links
⬆️ pfeil hoch
⬇️ pfeil runter
🔄 neu laden
™️ marke
©️ copyright",
    },
];

/// All emoji with their words, in picker order.
pub fn all() -> impl Iterator<Item = (&'static str, &'static str, &'static str)> {
    CATS.iter().flat_map(|c| {
        c.list.lines().filter_map(move |l| {
            let l = l.trim();
            let (e, words) = l.split_once(' ').unwrap_or((l, ""));
            (!e.is_empty()).then_some((c.id, e, words))
        })
    })
}

/// The first search word, shown as :name: under the grid.
pub fn name_of(e: &str) -> String {
    all().find(|(_, x, _)| *x == e).map(|(_, _, w)| w.split(' ').next().unwrap_or("").to_string()).unwrap_or_default()
}

/// Emoji whose words start with or contain the query.
pub fn search(q: &str) -> Vec<(&'static str, String)> {
    let q = q.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let mut exact = Vec::new();
    let mut starts = Vec::new();
    let mut contains = Vec::new();
    for (_, e, words) in all() {
        let name = words.split(' ').next().unwrap_or("").to_string();
        if words.split(' ').any(|w| w == q) {
            exact.push((e, name));
        } else if words.split(' ').any(|w| w.starts_with(&q)) {
            starts.push((e, name));
        } else if words.contains(&q) {
            contains.push((e, name));
        }
    }
    exact.extend(starts);
    exact.extend(contains);
    exact.truncate(90);
    exact
}

/// True when the text is only emoji (and spaces), up to 27 of them.
pub fn only_emoji(text: &str) -> bool {
    let t = text.trim();
    if t.is_empty() || t.chars().count() > 60 {
        return false;
    }
    let mut n = 0;
    for c in t.chars() {
        let u = c as u32;
        let part = c.is_whitespace()
            || matches!(u, 0x200D | 0xFE0F | 0x20E3)
            || (0x1F000..=0x1FAFF).contains(&u)
            || (0x2190..=0x2BFF).contains(&u)
            || matches!(u, 0x00A9 | 0x00AE | 0x203C | 0x2049 | 0x2122 | 0x3030);
        if !part {
            return false;
        }
        if !c.is_whitespace() && !matches!(u, 0x200D | 0xFE0F) {
            n += 1;
        }
    }
    n > 0 && n <= 27
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emoji_only_and_search() {
        assert!(only_emoji("😂"));
        assert!(only_emoji(" ❤️ 🔥 "));
        assert!(!only_emoji("hi 😂"));
        assert!(!only_emoji(""));
        assert_eq!(search("herz").first().map(|x| x.1.as_str()), Some("herz"));
        assert!(search("katze").len() >= 5);
        assert_eq!(name_of("👍"), "daumen");
        assert!(all().count() > 400);
    }
}
