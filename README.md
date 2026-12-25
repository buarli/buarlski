# buarlski

A small, fast, Notion-like notes and to-do app that runs on your own computer.
Written in [Blood](https://github.com/anomalyco/blood) as one ~1 MB web binary plus a native desktop app, with zero frontend dependencies.

![buarlski screenshot](docs/screenshot.png)

- **Local by default** — notes, to-dos and settings live in one plain JSON file on your PC. No account, no cloud, no telemetry.
- **Simple editor** — title, body, autosave, search, newest first, keyboard shortcuts.
- **To-do lists** — a second list beside your notes: add, check off, delete, clear completed, search, with a progress bar. Notes and to-dos live in the same file and browser tab.
- **Native desktop app** — `buarlski-desktop` is a real Blood `pkg/ui` window (no browser, no Electron) that opens the same `notes.json`, so you can switch between the web and desktop views freely.
- **Make it yours** — dark / light / paper themes, accent colours, note font (Libron, Sans, Serif, Mono), text size, line spacing, page width, and raw custom CSS. The desktop app follows your theme and accent colour.
- **Bundled reading font** — [Libron](https://github.com/nicoverbruggen/libron) ships inside the binary, so notes look the same on every device with no web-font CDN.
- **Tiny and fast** — the web app embeds the whole UI and HTTP server; nothing to install besides glibc. The desktop app is a single ~1.6 MB binary plus the wgpu-native renderer library.
- **Works on your phone too** — responsive layout, and you can open the web app over your local network.

## Install from GitHub

### Prebuilt binaries (Linux x86-64 / arm64)

Every release ships ready-to-run binaries. Either download
`buarlski-<tag>-linux-x86_64.tar.gz` (or `-linux-arm64`) from the
[Releases page](https://github.com/buarli/buarlski/releases/latest), or use the installer:

```sh
curl -fsSL https://raw.githubusercontent.com/buarli/buarlski/main/install.sh | sh
```

The installer downloads the latest release for your architecture, verifies its SHA-256 against
`SHA256SUMS.txt`, and installs:

| File | What it is |
| --- | --- |
| `~/.local/bin/buarlski` | web app + HTTP server |
| `~/.local/bin/buarlski-desktop` | native desktop window |
| `~/.local/lib/buarlski/libwgpu_native.so` | renderer library used by the desktop app |

Options:

```sh
sh install.sh --version v0.3.0   # pick a specific release
sh install.sh --dir ~/bin        # install somewhere else (library goes to <parent>/lib/buarlski)
sh install.sh --lib-dir DIR      # put libwgpu_native.so somewhere else
```

The web binary needs glibc 2.34 or newer (Ubuntu 22.04+, Debian 12+, Fedora 35+). The desktop app
also needs a Wayland or X11 desktop with a Vulkan driver and the usual desktop libraries
(`libwayland-client`, `libxcb`, `libxcb-randr`, `libxkbcommon`, `libharfbuzz`, `libfontconfig`,
`libfreetype`); every mainstream Linux desktop already has them. If you extract the tarball by hand,
run `./buarlski-desktop` next to its `lib/` folder.

### Build from source

You need [Blood](https://github.com/anomalyco/blood) 0.0.22:

```sh
curl -fsSLO https://github.com/anomalyco/blood/raw/HEAD/tools/install/install.sh
sh install.sh --version 0.0.22
```

Then build the web app:

```sh
git clone https://github.com/buarli/buarlski.git
cd buarlski
blood pkg fetch                        # once: fetch the locked http and ui dependencies
blood build buarlski.main -o buarlski
./buarlski
```

The desktop app lives in its own workspace member under `desktop/` so the web app still builds and
tests with nothing but Blood and Clang. On Linux the native UI needs Clang 19+, the development
packages for Wayland, XCB, xkbcommon, FreeType, HarfBuzz and Fontconfig
(`libwayland-dev libxcb1-dev libxcb-randr0-dev libxkbcommon-dev libfreetype-dev libharfbuzz-dev
libfontconfig-dev` on Debian/Ubuntu), and [wgpu-native](https://github.com/gfx-rs/wgpu-native) v29
(headers + `libwgpu_native.so`).

Unpack a wgpu-native release (for example `wgpu-linux-x86_64-release.zip` from `v29.0.1.1`) to
`~/.local/wgpu-native`, then install its headers and library into `/usr/local` — Blood confines
external C headers to the package or system include directories, and `pkg/ui` already searches
`/usr/local/include` and `/usr/local/lib`:

```sh
sudo cp -r ~/.local/wgpu-native/include/. /usr/local/include/
sudo cp ~/.local/wgpu-native/lib/libwgpu_native.so /usr/local/lib/
sudo ldconfig
```

Create a compiler wrapper `~/.local/bin/wgpu-cc` (Blood passes `-fno-gnu-inline-asm` to external
C, but `pkg/ui` needs GNU inline asm, and the rpaths let the binary find the renderer library both
in an extracted tarball and in `~/.local/bin`):

```sh
#!/bin/bash
args=()
inserted=0
for a in "$@"; do
  if [ "$a" = "--" ] && [ "$inserted" -eq 0 ]; then args+=("-fgnu-inline-asm"); inserted=1; fi
  args+=("$a")
done
if [ "$inserted" -eq 0 ]; then args+=("-fgnu-inline-asm"); fi
exec clang -DUI_LINUX_HAS_WGPU=1 \
  -Wl,-rpath,'$ORIGIN/lib' -Wl,-rpath,'$ORIGIN/../lib/buarlski' "${args[@]}"
```

Then build and try it (the bundled self-test needs no display):

```sh
chmod +x ~/.local/bin/wgpu-cc
BLOOD_CC=~/.local/bin/wgpu-cc blood build buarlski_desktop.main -o buarlski-desktop
./buarlski-desktop --selftest
./buarlski-desktop
```

No root? Bind-mount the unpacked wgpu-native into `/usr/local` for the build instead, e.g.
`bwrap --bind / / --dev /dev --proc /proc --bind ~/.local/wgpu-native/include /usr/local/include
--bind ~/.local/wgpu-native/lib /usr/local/lib --chdir "$PWD" env BLOOD_CC=~/.local/bin/wgpu-cc
blood build buarlski_desktop.main -o buarlski-desktop`, and run it with
`LD_LIBRARY_PATH=~/.local/wgpu-native/lib`.

Other desktop operating systems use Blood's own platform hosts (macOS, Windows); the release
workflow currently packages Linux builds only.

## Run

### Web app

```sh
buarlski
```

```text
buarlski is running at http://127.0.0.1:8787
  data: /home/you/.local/share/buarlski/notes.json
```

Open <http://127.0.0.1:8787> in your browser. Press `Ctrl+C` to stop.

Use the **Notes / To-dos** switch at the top of the sidebar to change list. In **To-dos** mode,
type in the box and press Enter (or click **Add**) to add an item; tick the checkbox to mark it done,
use the × button to delete one item, or **Clear completed** to remove everything that is ticked.
Open to-dos are shown first, completed ones below them, and the count in the sidebar badge shows
how many are still open. Search is scoped to the list you are in.

### Desktop app

```sh
buarlski-desktop
```

The native window shows the same sidebar with a **Notes / To-dos** switch, the notes editor (title
and body fields, **New note**, **Delete note**) and the to-do list (input, **Add**, checkboxes,
**Delete**, **Clear completed**, progress bar). Everything saves automatically to the same
`notes.json` as the web app, so you can use whichever view you like — even at the same time: both
apps re-read the file before every change and apply only their own edit on top, so edits made in
the other one are kept. The desktop app honours your saved dark/light theme and accent colour from
the settings sheet; use **Light mode / Dark mode** in the sidebar footer to flip it.

![buarlski desktop app](docs/desktop.png)

The desktop build edits one line at a time per field (the newline-free title/body fields of the
current `pkg/ui` toolkit); use the web app for long multi-paragraph notes. Both views share the
same data, so nothing is lost by switching.

### Environment variables

| Variable | Default | What it does |
| --- | --- | --- |
| `BUARLSKI_ADDR` | `127.0.0.1` | IPv4 address the web app listens on. `0.0.0.0` makes it reachable from your local network. `localhost` means `127.0.0.1`. |
| `BUARLSKI_PORT` | `8787` | Port the web app listens on (1–65535). |
| `BUARLSKI_DATA` | XDG data dir | Directory for `notes.json`. Default: `$XDG_DATA_HOME/buarlski`, else `~/.local/share/buarlski`. Used by both the web and desktop apps. |

```sh
BUARLSKI_PORT=9000 ./buarlski                         # different port
BUARLSKI_ADDR=0.0.0.0 ./buarlski                      # open http://<your-pc-ip>:8787 on your phone
BUARLSKI_DATA=~/notes/buarlski ./buarlski             # keep notes somewhere else
BUARLSKI_DATA=~/notes/buarlski ./buarlski-desktop     # point the desktop app at the same folder
```

> **Note:** binding to `0.0.0.0` has no login or encryption — anyone on your network can read or
> edit your notes. Only do it on a network you trust.

### Your data

Notes, to-dos and appearance settings are stored in `notes.json` inside the data directory. Writes
are atomic, so a crash cannot leave a half-written file, and the file is plain pretty-printed JSON
you can back up, sync, or edit by hand:

```json
{
  "next_id": 12,
  "notes": [
    { "id": 3, "title": "Welcome to buarlski", "body": "A quiet place for everything worth remembering." }
  ],
  "todos": [
    { "id": 11, "text": "Write the release notes", "done": false },
    { "id": 9, "text": "Water the plants", "done": true }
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

Notes and to-dos share one id sequence (`next_id`). Files written before to-dos existed simply
load with an empty `todos` list — nothing to migrate.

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

The moon/sun button at the bottom of the sidebar cycles the theme without opening the sheet. The
desktop app reads the saved theme (dark vs. light) and accent colour from this same configuration.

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
| `Ctrl+N` / `Cmd+N` | New note (in To-dos mode: focus the new-to-do box; the desktop app also creates one) |
| `Ctrl+K` / `Cmd+K` | Focus search |
| `Ctrl+S` / `Cmd+S` | Save the current note now (desktop: save immediately) |
| `Enter` | In To-dos mode: add the to-do; in the search box: open the first result |
| `Esc` | Clear search / the to-do box, or close the open dialog |
| `↓` / `↑` / `Home` / `End` | Move through sidebar results |

## HTTP API

The web UI is a thin client over a small JSON API, so you can script it too:

| Method & path | Body | Response |
| --- | --- | --- |
| `GET /api/notes` | — | `{ "notes": [...], "todos": [...], "config": {...} }` |
| `POST /api/notes` | `{ "title": "...", "body": "..." }` | `201` + note |
| `PUT /api/notes/{id}` | `{ "title": "...", "body": "..." }` | `200` + note (`404` if missing) |
| `DELETE /api/notes/{id}` | — | `204` (`404` if missing) |
| `POST /api/todos` | `{ "text": "...", "done": false }` | `201` + to-do (`422` if `text` is blank) |
| `PUT /api/todos/{id}` | `{ "text": "...", "done": true }` | `200` + to-do (`404` if missing, `422` if `text` is blank) |
| `DELETE /api/todos/{id}` | — | `204` (`404` if missing) |
| `POST /api/todos/clear` | — | `200` + `{ "cleared": <count> }` (removes completed to-dos) |
| `PUT /api/config` | any config fields | `200` + sanitized config |

`PUT /api/todos/{id}` replaces text and done state in place, so a checkbox toggle is just
`{ "text": "<same text>", "done": true }`. Invalid config values fall back to defaults
(`note_size` is clamped to 13–28). Unknown JSON fields are ignored, and older data files keep
loading.

## Development

The repository is a small Blood workspace: the web app at the root and the native desktop app in
`desktop/`. The desktop package depends on the root package for the shared data model and storage.

| File | What lives there |
| --- | --- |
| `main.blood` | HTTP server, routes, env parsing, graceful shutdown |
| `store.blood` | data model (notes, to-dos, config), atomic JSON persistence, shared helpers |
| `web.blood` | embedded HTML, CSS and vanilla JS (Notes + To-dos views) |
| `fonts.blood` | embedded Libron WOFF2 payloads |
| `store_tests.blood`, `app_tests.blood` | unit tests and in-memory HTTP tests |
| `desktop/desktop.blood` | native `pkg/ui` window: layout, drawing, message handling |
| `desktop/selftest.blood` | headless end-to-end UI self-test (`buarlski-desktop --selftest`) |
| `workspace.blood` | workspace members (`.`, `desktop`) and http capability grants |

```sh
blood pkg fetch       # once after cloning
blood check           # typechecks both workspace members
blood test            # web unit + HTTP tests (no GPU or wgpu-native needed)
blood lint
blood build buarlski.main -o buarlski
```

The desktop build needs the `wgpu-cc` wrapper described under
[Build from source](#build-from-source). Its self-test drives the real `ui.Scene` (clicks, typing,
Enter, shortcuts, persistence, theme toggle) without opening a window:

```sh
BLOOD_CC=~/.local/bin/wgpu-cc blood build buarlski_desktop.main -o buarlski-desktop
./buarlski-desktop --selftest
```

Releases are automated: pushing a tag like `v0.3.0` runs
[`.github/workflows/release.yml`](.github/workflows/release.yml), which checks and tests the code,
builds the web app plus the desktop app (with Clang 19 and wgpu-native v29) for Linux x86-64 and
arm64, smoke-runs the desktop self-test from the staged archive, and publishes the tarballs with
`SHA256SUMS.txt` on the Releases page.

## Credits

- [Libron](https://github.com/nicoverbruggen/libron) by Nico Verbruggen, a reading-optimised serif based on Readerly and Newsreader — SIL Open Font License 1.1. The four WOFF2 files are embedded in the binary; see [`fonts/OFL.txt`](fonts/OFL.txt) and [`fonts/README.md`](fonts/README.md).
- [wgpu-native](https://github.com/gfx-rs/wgpu-native) provides the Vulkan-backed renderer used by the native desktop window (BSD-3-Clause; `libwgpu_native.so` is bundled in release archives, not stored in this repository).
- Built with [Blood](https://github.com/anomalyco/blood).

## License

[MIT](LICENSE) for the app. The bundled Libron font is under the [SIL Open Font License 1.1](fonts/OFL.txt).
