# Changelog

## v0.1.008 (alpha)

- **Profile:** the status sits in a speech bubble next to the avatar, the bio has no box, main badges show on the profile and more badges open from a "+N" chip on hover. The profile scrolls and shows the current activity.
- **Unsaved changes:** a bar sticks to the bottom; leaving with unsaved changes makes it shake, glow and turn red.
- **Status Studio** moved under Profile. Tabs fade smoothly, "Bewegung reduzieren" is off by default, and the side menu highlights the right sub-section while scrolling.
- **Badges:** all 46 badges redrawn, an animated Alpha medal with its own tooltip, Fiber and Fiber Classic badges up to 4 years with the first one right away, Uplink badges from plain to wild with their time on the band, a verified server badge, and owned badges come first.
- **Wallet:** an animated card with the account number (your SUBNET ID) and owner, the gift code field types as XXXX-XXXX-XXXX-XXXX, and Pippa moves smoothly. Fiber can be bought with credit in a checkout; other payment methods say they are not available yet in this phase and charge nothing.
- **Sending credit to friends:** from the direct chat, only after three months of friendship and with both accounts verified 18+. Credit is never paid out, and sending to yourself is not allowed. The wallet terms explain the rules.
- **Friends:** add by SUBNET ID or username (unique, at least 3 characters), with Online, All, Pending and Blocked tabs. Direct chats show the friend's profile on the right with activity, friendship length, "Guthaben senden" and "Fiber schenken". A test friend answers to try everything out.
- **Members:** grouped by Online, Busy, Do not disturb and Offline with the counts side by side on top.
- **Activity:** running games and the current Spotify song are detected on the PC, the song card shows the cover, where you are in the song and its length, read locally from the Windows media overlay, and shown on the profile and under "Gerade aktiv", each can be turned off. A new "Verbindungen" page lists connected accounts.
- **Server settings:** overview, roles, members, bans and audit log. Roles are ranked and sortable, each with its own rights; @everyone is the default role and cannot be deleted; Administrator can do everything. The owner cannot be kicked and can hand the server to someone else.
- **Channel settings:** name, topic, slow mode, content visibility (Standard, Spoiler, 18+), bitrate 8 to 96 kbps, video quality, user limit and region for voice channels, a private switch, and rights per role with deny, neutral and allow.
- **Moderation:** kick and ban always ask for confirmation and a reason, which lands in the audit log. Bans can be lifted.
- **Rights, clearly laid out:** server settings have a new side menu with a server card, groups with icons and counters, and every channel one click away. Rights are sorted into Allgemein, Mitglieder, Textkanäle, Sprachkanäle and Erweitert, each with a full explanation, and a new page "Rechte erklärt" shows how roles, channel rules, private channels, ranking and the owner work together.
- **Rights are enforced:** hidden channels stay hidden, the message box locks without "Nachrichten senden", GIFs and stickers need "Dateien anhängen", @everyone needs its own right, slow mode makes you wait, voice channels need "Sprachkanälen beitreten", and creating or editing channels and the server needs the matching right.
- **Right-click menus** on channels and members.
- **GIF server pictures** play when you point at them in the server bar.
- **Accounts:** switch between accounts from the menu at the bottom left. With Fiber you get a second account that shares credit and quests with the main one; without Fiber it is locked but can be merged into the main account. Sharing accounts is not allowed.

![Direktchat](docs/screenshots/74-nativ-direktnachricht.png)
![Rollen](docs/screenshots/78-nativ-rollen.png)
![Kanalrechte](docs/screenshots/77-nativ-kanal-rechte.png)
![Konten](docs/screenshots/80-nativ-konten.png)

## v0.1.007 (alpha)

- **Start animation:** always plays after SUBNET was fully closed from the tray, also with "Bewegung reduzieren" on. Starting minimised with Windows skips it.
- **12 colour themes:** six dark and six light ones, including pink and white and GitHub-style themes. The whole app follows, chat included, and the choice is saved per account.
- **Settings with sections:** every page has sub-sections in the side menu; clicking jumps there, scrolling moves the highlight along.
- **Title bar:** the app icon top left, the current place in the middle, inbox, help and (with developer mode) developer tools on the right.
- **GIFs in chat:** GIF links play animated inside the message, a heart saves them as favourites, and a GIF window next to the message box shows favourites and search.
- **Message bar:** buttons for silent typing, gifts, GIFs, stickers and emoji, each with a hover hint.
- **One picker for GIFs, stickers and emoji:** GIF favourites and search, the free Pippa sticker pack (12 stickers), over 500 emoji with German search words, favourites by right-click, "Häufig verwendet" and a preview line. Messages made only of emoji show large. Esc closes the picker.
- **Gifts:** "Ein Geschenk senden" with Fiber and Fiber Classic cards, then "Fiber verschenken" with a gift card, an optional note (190 characters), one month or one year, and confetti or a star shower. It is paid from the SUBNET credit and appears as a card in the channel; until someone redeems it, the buyer can take it back for a full refund or keep it.
- **Chat:** stays at the newest message while pictures load, and the hover colour over messages is subtle again in dark themes.
- **Chat formatting:** bold, italic, strikethrough and code; text size, compact mode and message spacing under Darstellung.
- **Profile:** pronouns after the name, a bio of up to 1000 characters with "Mehr anzeigen", status next to the avatar, "Ändern" and a delete button when hovering the avatar, and a colour field that drags smoothly.
- **Wallet:** SUBNET credit, signed one-time gift codes for credit, Fiber, Fiber Classic, Uplinks and shop items, saved payment kinds (credit card, Visa, Mastercard, PayPal, Stripe, Sofort) and a transaction list. Real payments start with the official launch.
- **Shop and quests:** profile frames, effects, name colours and bundles with a 20 % Fiber discount, an inventory to equip them, and quests with rewards.
- **Subscriptions:** one page with cards for Fiber, Fiber Classic and Uplinks, and the mascot Pippa.
- **Badge tiers:** 16 account-age badges, 8 Fiber tenure badges, 2 Fiber Classic badges and 13 Uplink badges up to 48 months, each with the current badge large on top.
- **Microphone:** a neural noise filter running locally ("Stark" uses two passes and a voice gate), automatic input sensitivity, and a mic test showing the raw and the filtered signal with optional listen-back.
- **Darker sounds:** mute, unmute, deafen, undeafen and the message sound are now low, minor and muffled.
- **"Gerade aktiv":** only friends' activity; without any it simply says "Hier ist es ruhig".
- **Legal:** terms of use, privacy policy, wallet and credit terms, gift code terms, subscription terms, shop and quest terms, community rules, imprint and licences, readable in the app.
- **Language and time:** German now, English next, more languages marked as coming soon; 12/24-hour and date formats.
- **Installer:** `SUBNET_Installer.exe` is built next to `SUBNET.exe`, installs to the user's programs folder with shortcuts and an uninstall entry.

![Sticker](docs/screenshots/69-nativ-sticker.png)
![Fiber verschenken](docs/screenshots/72-nativ-fiber-verschenken.png)
![GIFs](docs/screenshots/58-nativ-gif-favoriten.png)
![Farbthemen](docs/screenshots/59-nativ-farbthemen.png)
![Abonnements](docs/screenshots/62-nativ-abonnements.png)

## v0.1.006 (alpha)

- **Start animation is back:** it plays in the 600x800 start window again; sign-in stays in that window, and it grows into the full app once you are signed in (and shrinks back when you sign out). Stars fade in, the SUBNET mark settles, a satellite draws its orbit once around it and bursts into sparks, the wordmark opens up, then the view dives into the app. A click skips it; "Bewegung reduzieren" turns it off.
- **Tray icon:** closing the window keeps SUBNET running in the background with its icon bottom right in the taskbar. Click it to open SUBNET again. Right-click opens SUBNET's own menu: open, mute, sound off, settings, "Nach Updates suchen" (checks the GitHub releases) and "SUBNET beenden". Only after "Beenden" does the next start show the intro again.
- **App icon without background:** the EXE, the window, the title bar and the sign-in card use the SUBNET mark on a transparent background.
- The Slint box under "Über SUBNET" is gone.
- **New badges:** metal frames, gloss and glow, each with its own shape; the selected badge floats and sparkles. "Supporter der ersten Stunde" is now "Early Supporter".
- **Animated Fiber mark:** light pulses run up the fibres into the glowing tip.
- **Calmer sounds:** new message sound (a soft low note, then a higher one, quietly in the background) and cleaner mute, unmute, deafen and undeafen sounds as short runs of three soft tones.
- **Add friend:** the ID field and buttons no longer overlap.
- **Cleaned up:** the old web version (React, Tauri, WebView, installer) is removed from the project.

![Start-Animation](docs/screenshots/53-nativ-start-animation.png)
![Abzeichen](docs/screenshots/54-nativ-abzeichen.png)
![Tray-Menü](docs/screenshots/56-nativ-tray-menue.png)

## v0.1.005 (alpha)

- **The native app now has everything the previous one had:** all settings pages (account, profile, privacy with link tester and spam filter, voice and video with a live mic test, sounds, appearance, shortcuts, about), the Status-Studio, badges, Fiber and Uplinks.
- **Sign in:** the circle behind the card is gone, switching to "Konto erstellen" and into the app now fades softly instead of jumping.
- **Status-Studio:** 16x16 pixel circle, pen, eraser, fill and pipette, up to 60 frames with onion skin, presets, a hover bubble, and the animated dot shows in the avatar and the status menu.
- **Badges:** gallery with details, team codes are checked against the Ed25519 team key and only work for your own SUBNET-ID.
- **Fiber and Uplinks:** both plans with their own marks, and the four server levels with everything each one unlocks.
- F11 for full screen, Ctrl+, opens the settings.
- **E-mail address:** required when creating an account, checked for a valid shape and unique on this PC. Older accounts can add it under Mein Konto.
- **New mute, unmute, deafen and undeafen sounds:** two short, round mallet notes (down for off, up for on) instead of the switch with glide.
- **Start sound:** a short sound when SUBNET opens or you sign in, can be switched off under Töne & Hinweise and played there.
- **Free colour choice:** the profile colour and the Status-Studio now have a colour field with a hue bar, besides the fixed swatches.
- **Sign-in screen:** the real app icon in the title bar and on the card, a slowly drifting star field with twinkling stars, and an eye button to show the password.

![Status-Studio](docs/screenshots/51-nativ-status-studio.png)
![Uplinks](docs/screenshots/50-nativ-uplinks.png)

## v0.1.004 (alpha)

- **SUBNET becomes its own app:** a new native app in Rust with Slint draws the whole interface itself on the GPU. No browser, no Edge, no web view and no DLL next to the EXE.
- Already in the native app: own title bar (drag, minimise, maximise, close), sign in and create account with "Angemeldet bleiben", server rail with hover labels, create servers from templates with SUBNET icons, text and voice channels, chat with day separators and grouped messages, profile bar with the animated mic and headphone buttons and their sounds, status menu with hover flyouts and durations.
- Uses the same data folder as before, so existing accounts, servers and messages carry over.
- `scripts/build-native.ps1` builds it and puts `SUBNET.exe` in the project folder. 

![Native Status-Menü](docs/screenshots/45-nativ-status.png)
![Native Chat](docs/screenshots/44-nativ-chat.png)

## v0.1.003 (alpha)

- **New mute, unmute, deafen and undeafen sounds:** tactile like a real switch (a small tick, a soft low body and a short warm glide) instead of glass chimes.
- **Animated mic and sound buttons:** a slash is drawn across when switching off and pulled back when switching on, the mic capsule dips, the ear cups press together.
- **Own icons instead of emojis:** server templates now use hand-drawn SUBNET glyphs with a soft colour fill.
- **Uplinks in detail:** how they work, four server levels (Basis, 2, 7, 14 Uplinks) with everything each level unlocks, and what you get yourself.
- `SUBNET.exe` is now copied into the project folder by the build script, ready to start directly.

## v0.1.002 (alpha)

- **Status menu:** hovering your status opens all statuses, and the durations open beside them (15 minutes up to "für immer").
- **Own status:** now a circle, exactly as many frames as you draw, preview with controls on the right, a name and a designable hover bubble.
- **Tooltips:** SUBNET's own tooltips everywhere, no more Windows tooltips.
- **Badges:** icons only, name on hover, "+N" opens all. New emblems: Founder, Moderator, Supporter der ersten Stunde, Bug Hunter (3 tiers). Gallery with "Code einlösen", codes are Ed25519-signed per SUBNET-ID. Moderation view for Founder and Moderators.
- **Fiber:** new wordmarks. Fiber gets a living border, Fiber Classic a plate with "CLASSIC" cut out.
- **Servers:** create from scratch or from templates, join with an invite, new Entdecken page.
- **Friends:** the planet is gone, "Gerade aktiv" shows what friends are doing.
- **Microphone:** works in the app without a browser prompt. Allow button, speaker test, "Mich selbst hören", hint when muted.
- **App icon:** no background any more and filling the whole icon, so it stands out in the taskbar.
- Fixed the cut-off home circle at the top of the server rail. Removed every mention of another chat app.

## v0.1.001 (alpha)

- The Fiber logo comes alive on hover and while open: light pulses run along the three strands and the tip flares.
- Every category now has its own colour. The open tab glows in it (tinted background, light bar, coloured icon), hovering colours the icon. Works in the settings and in the home sidebar.
- New Uplink icon: a power crystal with light chevrons climbing inside and two sparks, animated on hover. Empty Uplink slots show it in grey.

## v0.1.000 (alpha): die Hauptanwendung

The first big update: SUBNET now has a full main app after sign-in.

- **Transition:** after the orbit intro the view zooms in and the window grows smoothly to 1200×850. F11 toggles fullscreen. "Angemeldet bleiben" restores your session on the next start.
- **Layout:** server rail on the left, sidebar, profile bar at the bottom left (mic, sound and settings, each with its own sound; Strg+Shift+M / Strg+Shift+D).
- **Servers:** create, edit, delete (confirm by typing the name), picture (PNG, JPG, WEBP or animated GIF), colour, text and voice channels, right-click menu, Strg+K switcher.
- **Chat:** messages with day separators, edit (Arrow up) and delete, unread badges 1–9+, message sound.
- **Link protection:** links are checked on your device; fake brand domains, shorteners and bait words get a warning before opening.
- **Statuses:** Online, Beschäftigt (crescent), Nicht stören (no messages, no sounds) and Offline (thick grey ring) with a duration (30 min up to 7 days, or until you switch back), plus a fifth status you draw yourself in the **Status-Studio** (16×16 pixels, up to 60 frames, onion skin, presets).
- **Profile:** profile picture and banner (GIFs free for everyone), profile colour, status text, about me.
- **Friends:** friends page with empty states, Nachrichtenanfragen (received, sent, filtered), add friend with your SUBNET-ID. Sending between devices comes in a later update.
- **Fiber:** Fiber and Fiber Classic as optional support plans, 4 Uplinks for servers. Not purchasable yet.
- **Settings:** Mein Konto (name, password, delete account), Profil, Status-Studio, Datenschutz & Sicherheit, Sprache & Video (mic test), Töne & Hinweise, Darstellung, Tastenkürzel, Über SUBNET.
- `scripts/build-alpha.ps1` now also copies the newest setup to `SUBNET_Installer.exe` in the project folder (not in git).

## v0.0.006 (alpha)

- Removed the "Lokal gespeichert" label from the sign-in screen.
- Removed the Alpha badge from the title bar.

## v0.0.005 (alpha)

- Smoother orbit: ring, satellite and its glowing comet tail now run on one frame-accurate clock instead of separate CSS/SVG animations.
- The satellite bursts into clean sparks with a soft light flash and shock ring when the orbit closes.
- Startup sound is now "Glass", retimed to the burst (tiny spark plings on the burst moment) and much quieter (about -8 dB).
- Intro timeline shared between animation and sound (`src/components/introTimeline.ts`).

## v0.0.004 (alpha)

- New default startup sound "Air": a soft breath that moves with the satellite, air that gently sings in a chord, and a light high bell with a long airy tail when the orbit closes.
- "Bloom", "Glass" and "Deep" stay in `assets/sounds/` for comparison; only the selected sound is bundled.

## v0.0.003 (alpha)

- New startup sound "Bloom": a warm chord that blooms with the orbit, glass notes riding along with the satellite, and a soft bell when the orbit closes. Replaces the v0.0.002 sound.
- Sound is rendered offline by `scripts/sound/render-startup.mjs` (with reverb and stereo movement); two more variants, "Glass" and "Deep", are in `assets/sounds/` for comparison.

## v0.0.002 (alpha)

- Startup sound for the orbit intro: an airy sweep that travels with the satellite (left, right, left) and a clean two-note chime when the orbit closes. Synthesised live, no audio files. Stops when the intro is skipped; off when the system asks for reduced motion.
- WebView2 may now play the startup sound without a click first.

## v0.0.001 "Project Genesis" (alpha)

- Project foundation: Tauri 2 + Rust core crate + React/TypeScript UI.
- Portrait 600×800 frameless window with custom title bar and glowing window controls.
- Orbit startup animation (skippable with click or any key).
- Local accounts: create account and sign in, passwords stored only as Argon2id hash.
- Design system v1 (tokens, typography, icon set), see docs/DESIGN.md.
- Signed auto-update foundation (alpha channel) and NSIS installer.
- Proprietary license.
