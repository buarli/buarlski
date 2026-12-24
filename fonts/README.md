# Bundled fonts

buarlski embeds **Libron** so notes look the same everywhere without loading anything from the internet.

- Upstream: <https://github.com/nicoverbruggen/libron> (v0.33)
- Author: Nico Verbruggen, with Readerly and Newsreader (The Newsreader Project Authors)
- License: SIL Open Font License 1.1 — see [`OFL.txt`](OFL.txt)

## Files

| Weight | Style | Embedded constant (`fonts.blood`) | WOFF2 bytes |
| --- | --- | --- | --- |
| 400 | normal | `LIBRON_REGULAR_WOFF2_B64` | 63 032 |
| 700 | normal | `LIBRON_BOLD_WOFF2_B64` | 63 688 |
| 400 | italic | `LIBRON_ITALIC_WOFF2_B64` | 68 376 |
| 700 | italic | `LIBRON_BOLD_ITALIC_WOFF2_B64` | 69 620 |

The server exposes them at `/fonts/libron-regular.woff2`, `/fonts/libron-bold.woff2`,
`/fonts/libron-italic.woff2` and `/fonts/libron-bold-italic.woff2`, decoded from the base64
strings in `../fonts.blood` (see `font_response` in `../main.blood`).

## Regenerating

Download the upstream TTF files (from the project's release archives or `Libron-*.ttf`), compress
them and rebuild `fonts.blood`:

```sh
for f in Libron-Regular Libron-Bold Libron-Italic Libron-BoldItalic; do
  woff2_compress "$f.ttf"
done
python3 - <<'PY'
import base64
fonts = [
    ('LIBRON_REGULAR_WOFF2_B64', 'Libron-Regular.woff2'),
    ('LIBRON_BOLD_WOFF2_B64', 'Libron-Bold.woff2'),
    ('LIBRON_ITALIC_WOFF2_B64', 'Libron-Italic.woff2'),
    ('LIBRON_BOLD_ITALIC_WOFF2_B64', 'Libron-BoldItalic.woff2'),
]
out = [
    'namespace buarlski\n',
    '// Libron (https://github.com/nicoverbruggen/libron), SIL Open Font License 1.1 (see fonts/OFL.txt).',
    '// The four WOFF2 files are base64-encoded here so buarlski stays a single self-contained binary.\n',
]
for name, fname in fonts:
    raw = open(fname, 'rb').read()
    out += [f'/// {fname}, base64-encoded WOFF2 ({len(raw)} bytes).',
            f'pub const {name}: str = r##"{base64.b64encode(raw).decode()}"##\n']
open('fonts.blood', 'w').write('\n'.join(out))
PY
```
