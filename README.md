# buarlski

A small, fast, Notion-like notes app that runs on your own computer.
Written in [Blood](https://github.com/anomalyco/blood) as one ~1 MB binary with zero frontend dependencies.

![buarlski screenshot](docs/screenshot.png)

- **Local by default** — notes and settings live in one plain JSON file on your PC. No account, no cloud, no telemetry.
- **Simple editor** — title, body, autosave, search, newest first, keyboard shortcuts.
- **Make it yours** — dark / light / paper themes, accent colours, note font (Libron, Sans, Serif, Mono), text size, line spacing, page width, and raw custom CSS.
- **Bundled reading font** — [Libron](https://github.com/nicoverbruggen/libron) ships inside the binary, so notes look the same on every device with no web-font CDN.
- **Tiny and fast** — embeds the whole UI and HTTP server; nothing to install besides glibc.
- **Works on your phone too** — responsive layout, and you can open it over your local network.

## Install from GitHub

### Prebuilt binary (Linux x86-64 / arm64)

Every release ships ready-to-run binaries. Either download
`buarlski-<tag>-linux-x86_64.tar.gz` (or `-linux-arm64`) from the
[Releases page](https://github.com/buarli/buarlski/releases/latest), or use the installer:

```sh
curl -fsSL https://raw.githubusercontent.com/buarli/buarlski/main/install.sh | sh
```

The installer downloads the latest release for your architecture, verifies its SHA-256 against
`SHA256SUMS.txt`, and puts `buarlski` in `~/.local/bin`. Options:

```sh
sh install.sh --version v0.2.0   # pick a specific release
sh install.sh --dir ~/bin        # install somewhere else
```

The Linux binaries need glibc 2.34 or newer (Ubuntu 22.04+, Debian 12+, Fedora 35+).

### Build from source

You need [Blood](https://github.com/anomalyco/blood) 0.0.22:

```sh
curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh
sh install.sh --version 0.0.22
```

Then:

```sh
git clone https://github.com/buarli/buarlski.git
cd buarlski
blood pkg fetch                       # once: fetch the locked http dependency
blood build buarlski.main -o buarlski
./buarlski
```

## Run

```sh
buarlski
```

```text
buarlski is running at http://127.0.0.1:8787
  data: /home/you/.local/share/buarlski/notes.json
```

Open <http://127.0.0.1:8787> in your browser. Press `Ctrl+C` to stop.

### Environment variables

| Variable | Default | What it does |
| --- | --- | --- |
| `BUARLSKI_ADDR` | `127.0.0.1` | IPv4 address to listen on. `0.0.0.0` makes it reachable from your local network. `localhost` means `127.0.0.1`. |
| `BUARLSKI_PORT` | `8787` | Port to listen on (1–65535). |
| `BUARLSKI_DATA` | XDG data dir | Directory for `notes.json`. Default: `$XDG_DATA_HOME/buarlski`, else `~/.local/share/buarlski`. |

```sh
BUARLSKI_PORT=9000 ./buarlski                         # different port
BUARLSKI_ADDR=0.0.0.0 ./buarlski                      # open http://<your-pc-ip>:8787 on your phone
BUARLSKI_DATA=~/notes/buarlski ./buarlski             # keep notes somewhere else
```

> **Note:** binding to `0.0.0.0` has no login or encryption — anyone on your network can read and
> edit your notes. Only do it on a network you trust.

### Your data

Notes and appearance settings are stored in `notes.json` inside the data directory. Writes are
atomic, so a crash cannot leave a half-written file, and the file is plain pretty-printed JSON you
can back up, sync, or edit by hand:

```json
{
  "next_id": 4,
  "notes": [
    { "id": 3, "title": "Welcome to buarlski", "body": "A quiet place for everything worth remembering." }
  ],
  "config": {
    "theme": "dark",
    "accent": "#e07a5f",
    "font": "libron",
    "note_size": 17,
    "spacing": "normal",
    "width": "medium",
    "custom_css": ""
  }
}
```

## Customization

Open the customisation sheet with the sliders icon at the top of the sidebar. Changes preview live;
**Cancel** or `Esc` reverts them, **Save changes** stores them alongside your notes. Reset restores
the defaults.

| Option | Values | Default |
| --- | --- | --- |
| Theme | Dark, Light, Paper | Dark |
| Accent colour | 8 presets or any custom colour | `#e07a5f` |
| Note font | Libron, Sans, Serif, Mono | Libron |
| Text size | 13–28 px | 17 px |
| Line spacing | Compact (1.5), Normal (1.75), Relaxed (2.0) | Normal |
| Page width | Narrow (620 px), Medium (800 px), Wide (1040 px) | Medium |
| Custom CSS | any CSS | empty |

The moon/sun button at the bottom of the sidebar cycles the theme without opening the sheet.

Everything above is driven by CSS variables, so custom CSS can override any of it. Handy variables:

| Variable | Default | Controls |
| --- | --- | --- |
| `--font-note` | `var(--font-libron)` | note title and body font |
| `--font-libron` | `"Libron"`, then serif fallbacks | the bundled Libron font stack |
| `--note-size` | `17px` | note body text size |
| `--line` | `1.75` | note body line height |
| `--doc-width` | `800px` | editor column width |
| `--accent`, `--accent-fg` | `#e07a5f`, computed | accent colour and text on top of it |
| `--radius` | `10px` | corner rounding |
| `--bg`, `--bg-soft`, `--panel`, `--panel-2`, `--text`, `--muted`, `--border` | per theme | colours |
| `--font-ui`, `--font-mono` | system stacks | interface fonts |

The buttons and sidebar stay on the system sans stack by default; add `:root { --font-ui: var(--font-libron); }` to Custom CSS if you want Libron everywhere.

For example:

```css
:root {
  --radius: 14px;
  --note-size: 19px;
}
.title-input { letter-spacing: -0.02em; }
```

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+N` / `Cmd+N` | New note |
| `Ctrl+K` / `Cmd+K` | Focus search |
| `Ctrl+S` / `Cmd+S` | Save the current note now |
| `Esc` | Clear search, or close the open dialog |
| `↓` / `↑` / `Home` / `End` | Move through search results |

## HTTP API

The UI is a thin client over a small JSON API, so you can script it too:

| Method & path | Body | Response |
| --- | --- | --- |
| `GET /api/notes` | — | `{ "notes": [...], "config": {...} }` |
| `POST /api/notes` | `{ "title": "...", "body": "..." }` | `201` + note |
| `PUT /api/notes/{id}` | `{ "title": "...", "body": "..." }` | `200` + note (`404` if missing) |
| `DELETE /api/notes/{id}` | — | `204` (`404` if missing) |
| `PUT /api/config` | any config fields | `200` + sanitized config |

Invalid config values fall back to defaults (`note_size` is clamped to 13–28). Unknown JSON fields
are ignored, so older data files keep loading.

## Development

The whole app is three Blood source files plus tests:

| File | What lives there |
| --- | --- |
| `main.blood` | HTTP server, routes, env parsing, graceful shutdown |
| `store.blood` | data model, config sanitising, atomic JSON persistence |
| `web.blood` | embedded HTML, CSS and vanilla JS |
| `store_tests.blood`, `app_tests.blood` | unit tests and in-memory HTTP tests |

```sh
blood pkg fetch       # once after cloning
blood check
blood test
blood lint
blood build buarlski.main -o buarlski
```

Releases are automated: pushing a tag like `v0.1.1` runs
[`.github/workflows/release.yml`](.github/workflows/release.yml), which tests the code, builds
Linux x86-64 and arm64 binaries, and publishes them with `SHA256SUMS.txt` on the Releases page.

## Credits

- [Libron](https://github.com/nicoverbruggen/libron) by Nico Verbruggen, a reading-optimised serif based on Readerly and Newsreader — SIL Open Font License 1.1. The four WOFF2 files are embedded in the binary; see [`fonts/OFL.txt`](fonts/OFL.txt) and [`fonts/README.md`](fonts/README.md).
- Built with [Blood](https://github.com/anomalyco/blood).

## License

[MIT](LICENSE) for the app. The bundled Libron font is under the [SIL Open Font License 1.1](fonts/OFL.txt).
