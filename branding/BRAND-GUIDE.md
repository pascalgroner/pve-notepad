# PVE Notepad — logo and brand guide

Rust based notepad. Author: Pascal Groner, PV Electronic. Supported by Claude Code.

## The idea

A text caret (the I-beam) turns into the **P** of PVE and hangs over an outlined page. The orange P is the identifier; the thin grey page stays quiet and says "document". The wordmark is set in **Hack**, the editor font that is also used inside the app.

## Files

| Folder | Content |
| --- | --- |
| `svg/` | Masters: `app-icon.svg` (tile), `app-icon-small.svg` (cut for 16–32 px), `symbol-*.svg` (no tile: `light`, `dark`, `black`, `white`, `navy`), `lockup-horizontal-*.svg`, `lockup-stacked-*.svg`, `wordmark-navy.svg` |
| `png/` | App icon 16–512 px, `app-icon.ico` (Windows, 16–256), `favicon.ico`, `apple-touch-icon-180.png`, `icon-192.png`, `icon-512.png`, raw 128 px RGBA used by the window icon |
| `board/`, `board.html` | Presentation board with mockups (README, app icon, website, terminal, sticker, social). The mockups use placeholder texts such as the version number and handle |
| `tools/` | `build_all.py` rebuilds everything (needs headless Chrome through the logo-design skill's `render_png.py`); `kit.py` draws the SVGs; `ttf.py` outlines the wordmark from Hack |

The wordmark is outlined (paths, no live text). The symbol uses strokes for the page: scaling is exact, but if a printer needs filled outlines, expand the strokes in a vector editor first.

## Colour

| Role | HEX | RGB | CMYK (approx.) |
| --- | --- | --- | --- |
| Navy (tile, text on light) | `#1C2745` | 28, 39, 69 | 59 43 0 73 |
| Orange (P on dark) | `#FF8A3D` | 255, 138, 61 | 0 46 76 0 |
| Orange, on light | `#E8670F` | 232, 103, 15 | 0 56 94 9 |
| Grey-blue (page on dark) | `#8D98B8` | 141, 152, 184 | 23 17 0 28 |
| Grey-blue, on light | `#5B6785` | 91, 103, 133 | 32 23 0 48 |

Contrast (WCAG): orange on navy 6.3 : 1, grey on navy 5.1 : 1, dark orange on white 3.3 : 1 (large graphic), dark grey on white 5.6 : 1, navy on white 14.7 : 1. Never place the bright orange `#FF8A3D` on white (2.4 : 1) — use the "light" symbol.

## Which version where

| Background | Use |
| --- | --- |
| White / light | `symbol-light`, `lockup-horizontal-light`, `lockup-stacked-light` |
| Navy / dark | `symbol-dark`, `lockup-horizontal-dark`, `lockup-stacked-dark` |
| One colour, light background | `symbol-black` / `symbol-navy`, `lockup-horizontal-black` |
| One colour, dark background | `symbol-white`, `lockup-horizontal-white` |
| App icon, taskbar, favicon | `app-icon.svg`; for 16–32 px always the small-size cut (`app-icon-small`), already inside `app-icon.ico` and `favicon.ico` |

## Clear space and minimum sizes

- Clear space: keep at least the width of the P's stem (about one eighth of the symbol width) free on every side; for the lockup, at least half the symbol width.
- Minimum size: symbol 16 px (use the small-size cut below 40 px), horizontal lockup 24 px high (about 120 px wide), stacked lockup 48 px high. In print: symbol 6 mm, lockup 8 mm high.

## Misuse

- Do not recolour the P or the page; do not put the bright orange on white.
- Do not outline, shadow, tilt or stretch the mark; do not redraw the page filled.
- Do not set the name in another font, and do not separate the P from the page.
- Do not use the full app icon (with all text lines) below 40 px.

## Tests done

Size ladder 16/24/32/64 (see the board, slide "Final design"); one-colour black and white lockups; reversed on navy and near-black; mirror/rotate not reviewed beyond a visual check; audit with the skill's `svg_audit.py` (one colour in the one-colour files, no raster, no live text, no filters; the only notes are "stroke based" and the font's own diagonal angles).

## Open items (not done)

- No trademark or reverse-image search was performed; do this before the public release. Check that "PVE Notepad" and the mark do not clash with existing products.
- Hack is licensed under MIT and the Bitstream Vera licence; keep its licence text in the third-party notices.
- macOS `.icns` and the Windows tile images are not produced yet.
