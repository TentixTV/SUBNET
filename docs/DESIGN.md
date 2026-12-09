# SUBNET design system v1

Mood: a warm cabin at night under a violet sky. Cozy, calm, a little sci-fi.
Never "generic AI app": no gradient blobs everywhere, no identical card grids.

## Colour

| Token | Value | Use |
|---|---|---|
| `--ink` | `#0d0b17` | app background (plum ink, not pure black) |
| `--dusk` | `#15121f` | inputs, panels |
| `--haze` | `#201b31` | raised surfaces, hover |
| `--starlight` | `#efeaff` | primary text |
| `--mist` | `#9d95b9` | secondary text |
| `--orbit` → `--nebula` | `#7c4dff` → `#b44cf2` | the only strong colour, from the logo's orbit; primary actions, focus |
| `--ember` | `#ffb48c` | small warm highlights (channel badge, "local" dot) |

The background has a faint violet glow at the top and an ember glow at the
bottom. Violet is used sparingly: one primary action per screen.

## Type

- **Sora** (display): titles, wordmark. Semibold, slightly negative tracking for big titles.
- **Manrope** (body): everything else.
- Sentence case everywhere. No all-caps labels (the SUBNET wordmark is the exception).
- Fonts are bundled (offline app, no CDN).

## Shape and space

- 4 px grid (`--s1`…`--s7`).
- Radius follows hierarchy: 8 px small controls, 12 px inputs/buttons, 20 px panels.

## Icons

Own icon set in `src/components/Icon.tsx`: 20 px grid, 1.6 px round strokes,
`currentColor`. Wrap a button in `.glow-icon` and its icon lights up on hover
and keyboard focus. Destructive buttons set `--icon-glow` to a red glow.

## Motion

- One orchestrated moment: the orbit intro at startup (~3 s, skippable).
- Everything else only answers a user action: switch thumb slides, focus ring
  glows, primary button gets a light sweep on hover.
- `prefers-reduced-motion` turns animations off.

## Copy

German, plain verbs, sentence case. Buttons say what happens ("Konto erstellen").
Errors say what is wrong and how to fix it, without apologising.
