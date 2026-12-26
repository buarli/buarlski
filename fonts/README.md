# Bundled fonts

buarlski embeds five note-font families so notes look the same everywhere without loading anything
from the internet. Pick them on the **Themes & fonts** page in the app. Every bundled font is under
the SIL Open Font License 1.1; the license texts live in [`licenses/`](licenses/).

| Id | Family | Style | Upstream | License |
| --- | --- | --- | --- | --- |
| `libron` | **Libron** | reading serif, 4 styles | <https://github.com/nicoverbruggen/libron> v0.33 | [`OFL.txt`](OFL.txt) |
| `departure` | **Departure Mono** | pixel monospace, regular | <https://departuremono.com> / <https://github.com/rektdeckard/departure-mono> v1.500 | [`licenses/DepartureMono-OFL.txt`](licenses/DepartureMono-OFL.txt) |
| `jetbrains` | **JetBrains Mono** | coding monospace, regular + bold (Latin subset) | <https://github.com/JetBrains/JetBrainsMono> v2.304 | [`licenses/JetBrainsMono-OFL.txt`](licenses/JetBrainsMono-OFL.txt) |
| `fraunces` | **Fraunces** | soft display serif, variable weight 100–900 | <https://github.com/undercasetype/Fraunces> | [`licenses/Fraunces-OFL.txt`](licenses/Fraunces-OFL.txt) |
| `atkinson` | **Atkinson Hyperlegible** | high-contrast sans, regular + bold (Latin subset) | <https://www.brailleinstitute.org/freefont> | [`licenses/AtkinsonHyperlegible-OFL.txt`](licenses/AtkinsonHyperlegible-OFL.txt) |

Both apps also offer three system stacks: `sans`, `serif` and `mono`.

## Files

| Constant (`fonts.blood`) | Route | WOFF2 bytes |
| --- | --- | --- |
| `LIBRON_REGULAR_WOFF2_B64` | `/fonts/libron-regular.woff2` | 63 032 |
| `LIBRON_BOLD_WOFF2_B64` | `/fonts/libron-bold.woff2` | 63 688 |
| `LIBRON_ITALIC_WOFF2_B64` | `/fonts/libron-italic.woff2` | 68 376 |
| `LIBRON_BOLD_ITALIC_WOFF2_B64` | `/fonts/libron-bold-italic.woff2` | 69 620 |
| `DEPARTURE_MONO_REGULAR_WOFF2_B64` | `/fonts/departure-mono-regular.woff2` | 22 496 |
| `JETBRAINS_MONO_REGULAR_WOFF2_B64` | `/fonts/jetbrains-mono-regular.woff2` | 21 168 |
| `JETBRAINS_MONO_BOLD_WOFF2_B64` | `/fonts/jetbrains-mono-bold.woff2` | 21 908 |
| `FRAUNCES_REGULAR_WOFF2_B64` | `/fonts/fraunces-regular.woff2` | 36 444 |
| `ATKINSON_REGULAR_WOFF2_B64` | `/fonts/atkinson-regular.woff2` | 17 208 |
| `ATKINSON_BOLD_WOFF2_B64` | `/fonts/atkinson-bold.woff2` | 17 524 |

The server decodes them from the base64 strings in `../fonts.blood` (see `font_response` and the
`/fonts/...` routes in `../main.blood`). Release archives ship the license files under
`fonts/licenses/`.

## Desktop copies

The Rune desktop window loads fonts through Rune's text stack rather than a browser, so it embeds
TTF/OTF copies of the same five families in `../desktop/assets/fonts` (regular and bold where
available: Departure Mono regular only; Libron regular/bold; Fraunces split into static 400 and 700
instances; JetBrains Mono and Atkinson Hyperlegible regular/bold Latin subsets). They are registered with `AppSpec::fonts` at startup; the picked font then
styles note titles, note text, the To-dos page and the font picker chips themselves, while the
sidebar list and interface chrome stay in Libron like the web app.
Libron is also the interface font in both apps: the web app sets `--font-ui: var(--font-libron)`,
and the desktop app sets `("Libron", "JetBrains Mono")` as its Rune families, so brand, tabs,
buttons, labels and hints stay in Libron whichever note font is chosen. Rune additionally embeds
its own Inter fallback face (SIL OFL 1.1) and Chromium cursor bitmaps; their notices ship in
[`../packaging/Inter-LICENSE.txt`](../packaging/Inter-LICENSE.txt) and
[`../packaging/Rune-THIRD_PARTY_NOTICES.md`](../packaging/Rune-THIRD_PARTY_NOTICES.md). The
licenses above cover these copies too.

## Regenerating

Libron's WOFF2 files come from the `Libron_Web.zip` release archive. Departure Mono ships
`DepartureMono-Regular.woff2` inside `DepartureMono-<version>.zip`. The JetBrains Mono and Atkinson
Hyperlegible files are the `latin` WOFF2 subsets from Fontsource
(`@fontsource/jetbrains-mono`, `@fontsource/atkinson-hyperlegible`); Fraunces is the variable `wght`
file from `@fontsource-variable/fraunces`. Keep the license file next to any update, rebuild
`fonts.blood` from the raw WOFF2 files, and update the byte counts in the table above. Keep the
TTF/OTF copies in `../desktop/assets/fonts` in sync too (Libron regular/bold, Departure Mono OTF,
JetBrains Mono regular/bold, Fraunces 400/700, Atkinson Hyperlegible regular/bold):

```python
import base64, re

fonts = [
    ('DEPARTURE_MONO_REGULAR_WOFF2_B64', 'departure-mono-regular.woff2'),
    ('JETBRAINS_MONO_REGULAR_WOFF2_B64', 'jetbrains-mono-regular.woff2'),
    ('JETBRAINS_MONO_BOLD_WOFF2_B64', 'jetbrains-mono-bold.woff2'),
    ('FRAUNCES_REGULAR_WOFF2_B64', 'fraunces-regular.woff2'),
    ('ATKINSON_REGULAR_WOFF2_B64', 'atkinson-regular.woff2'),
    ('ATKINSON_BOLD_WOFF2_B64', 'atkinson-bold.woff2'),
]

old = open('fonts.blood').read()
out = []
for name, fname in fonts:
    if name.startswith('LIBRON_'):
        b64 = re.search(rf'pub const {name}: str = r##"(.*?)"##', old, re.S).group(1)
        raw = base64.b64decode(b64)
    else:
        raw = open(fname, 'rb').read()
        b64 = base64.b64encode(raw).decode()
    out += [f'/// {fname}, base64-encoded WOFF2 ({len(raw)} bytes).',
            f'pub const {name}: str = r##"{b64}"##\n']
# Reassemble with the namespace, comments and LIBRON_* constants already in fonts.blood.
```
