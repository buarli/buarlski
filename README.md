# buarlski

A small, fast, Notion-like notes and to-do app that runs on your own computer.
The web app is written in [Blood](https://github.com/anomalyco/blood) as one ~1 MB binary; the native desktop app is rebuilt on the [Rune UI framework](https://github.com/anomalyco/rune) in Rust. Both share one `notes.json` and one design language, with zero frontend dependencies.

![buarlski screenshot](docs/screenshot.png)

- **Local by default** — notes, to-dos and settings live in one plain JSON file on your PC. No account, no cloud, no telemetry.
- **Simple editor** — title, body, autosave, search, newest first, keyboard shortcuts, and hover-preview cards that let you read a note (or to-do) right from the list without opening it. In the web app, a leading `:` (Shift+`.` on a German keyboard) starts a Stichpunkt bullet.
- **To-do lists** — a second list beside your notes: add, check off, delete, clear completed, search, with a progress bar. Notes and to-dos live in the same file and browser tab, and the chosen note font also styles the To-dos page (web and desktop), while the surrounding interface stays in Libron. The **New note** / **Add to-do** buttons wear a **+1** badge on the left.
- **Native desktop app** — `buarlski-desktop` is a native Rune window (no browser, no Electron) with the same sidebar, search, hover preview cards, full multi-line note editor, to-do cards, progress bar and **Themes & fonts** page as the web app. It opens the same `notes.json`, so you can switch between the web and desktop views freely. The installer adds a launcher entry and icon, so it shows up in app launchers such as Quickshell, rofi, wofi, GNOME and KDE.
- **A theme page worth visiting** — 25 hand-tuned themes, including T3 Code Dark/Soft/Light/Soft Light (near-black neutrals + electric blue), Tokyo Night, Cappuccino, Catppuccin Mocha/Latte, Nord, Dracula, Gruvbox Dark/Light, Everforest, Rosé Pine/Dawn, One Dark, GitHub Dark/Light, Monokai, Kanagawa, Carbon and Solarized Light, sorted into **Light themes** and **Dark themes** — light on the left, dark on the right (with All / Light / Dark filter chips), live previews, any accent colour, separate **wallpapers for Notes and To-dos**, text size, line spacing, page width, raw custom CSS, and eight note fonts. Works in both apps: the Rune desktop page mirrors the web layout and behaviour — live draft previews, **Reset to defaults**, **Cancel** / `Esc` and **Save changes** that persist to `notes.json` — and shares the palette, accent, note font, wallpapers, reading-comfort settings and custom CSS through `notes.json`.
- **Bundled fonts** — [Libron](https://github.com/nicoverbruggen/libron), [Departure Mono](https://departuremono.com), JetBrains Mono, Fraunces and Atkinson Hyperlegible ship inside the binary, so notes look the same everywhere with no web-font CDN. The interface itself (brand, tabs, buttons, labels, hints, settings) is set in Libron; the chosen note font styles notes and the To-dos page.
- **Smooth by default** — eased transitions with a touch of motion blur for theme changes, list switches, sidebar entries, note swaps, hover previews, checkboxes, buttons and dialogs, plus full `prefers-reduced-motion` support. In the web app, hover feedback answers the pointer almost at once: hovering a note or to-do title washes it in the same translucent accent tint as the selected row (just lighter) and underlines the title, buttons underline their label, and sidebar title rows sit close together so gliding between them never drops the preview. The Rune desktop app mirrors the hover preview cards, pressed/hover fills and spring motion, with a hand cursor over controls.
- **Tiny and fast** — the web app embeds the whole UI and HTTP server; nothing to install besides glibc. The Rune desktop app is one self-contained Rust binary with the fonts embedded inside it — no Electron, no browser, no bundled renderer library.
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
| `~/.local/bin/buarlski-desktop` | native Rune desktop window |
| `~/.local/share/applications/buarlski.desktop` | launcher entry — **buarlski** appears in Quickshell, rofi, wofi, GNOME, KDE and other app launchers |
| `~/.local/share/icons/hicolor/scalable/apps/buarlski.svg` | app icon used by the launcher entry and window switchers |

Options:

```sh
sh install.sh --version v0.9.0   # pick a specific release
sh install.sh --dir ~/bin        # install somewhere else
```

The web binary needs glibc 2.34 or newer (Ubuntu 22.04+, Debian 12+, Fedora 35+). The Rune desktop
app needs a Wayland or X11 desktop with a Vulkan driver (software Vulkan works too) and the usual
desktop runtime libraries (`libxkbcommon`, `libxcb`, `libwayland-client`, `libfontconfig`,
`libfreetype`); every mainstream Linux desktop already has them. If you extract the tarball by hand,
run `./buarlski-desktop`; to add it to launchers, copy `buarlski.desktop` to
`~/.local/share/applications/` (change its `Exec=` to the absolute binary path) and `buarlski.svg`
to `~/.local/share/icons/hicolor/scalable/apps/`.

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
blood pkg fetch                        # once: fetch the locked http dependency
blood build buarlski.main -o buarlski
./buarlski
```

The desktop app is a standalone Rust crate in `desktop/` built on the [Rune UI framework](https://github.com/anomalyco/rune);
it shares `notes.json` with the web app but does not depend on the Blood workspace package. You need
a current stable Rust toolchain (Rune's pinned commit uses let-chains and targets Rust 1.99.1, so
use current stable; `desktop/Cargo.toml` pins the exact Rune revision `fe9b5cf` and Cargo fetches
it). Linux builds need a Vulkan driver and the desktop runtime
libraries listed above.

```sh
cargo build --release --manifest-path desktop/Cargo.toml
./desktop/target/release/buarlski-desktop
```

Run the headless tests (no display or GPU needed):

```sh
cargo test --manifest-path desktop/Cargo.toml
```

Debug builds also include Rune's headless snapshot flags, useful for checking the UI without a
window:

```sh
BUARLSKI_DATA=/tmp/buarlski-shot cargo run --manifest-path desktop/Cargo.toml -- --themes --snap /tmp/themes.png
```

The web app still builds with nothing but Blood and Clang. The release workflow currently packages
Linux builds only.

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

The Rune window deliberately mirrors the web app's layout and design tokens: the same 286 px
sidebar with **Notes / To-dos** tabs, search (Ctrl+K), the accent new-note button, list rows and
hover preview cards; the same editor with a large title, full multi-line body (autosizing with the
chosen size, line spacing and page width) and word count; the same to-do list with checkbox cards,
progress bar, **Clear completed** and sidebar rows; and the same five wallpapers. Hovering a title
washes it in the translucent accent tint and opens the reading preview card. Everything saves
automatically to the same `notes.json` as the web app, so you can use whichever view you like —
even at the same time: both apps re-read the file before every change and apply only their own edit
on top, so edits made in the other one are kept.

Click the palette button (or start it with `buarlski-desktop --themes`) to open the full-window
**Themes & fonts** page: the same header, two-column light/dark theme gallery with **All / Light /
Dark** filters, accent swatches and custom colour picker, font cards rendered in their own font,
Notes and To-dos wallpaper chips, reading-comfort controls (text size, line spacing, page width),
the Custom CSS editor and footer as the web app. Every pick previews live on the whole app;
**Reset to defaults** previews the defaults, **Cancel**, the close button or `Esc` discards the
draft, and **Save changes** writes it to `notes.json`.

The desktop app embeds TTF/OTF copies of the bundled fonts in `desktop/assets/fonts` and registers
them with Rune at startup, so the font you pick really is used for note titles, body text and the
whole To-dos page, while interface chrome stays in Libron. The selected font is shared with the web
app through `notes.json`.

![buarlski desktop app](docs/desktop.png)

![buarlski desktop themes and fonts page](docs/desktop-themes.png)

![buarlski desktop to-dos page using Departure Mono](docs/desktop-todos.png)

The desktop body is a real multi-line editor: `Enter` inserts a newline, long notes scroll
smoothly inside the page, and title/body edits merge into the shared `notes.json` on every change.
After installing, look for **buarlski** in your app launcher (Quickshell apps tab, rofi, wofi, …);
`buarlski.desktop` points `Exec=` at the installed binary.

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
    "theme": "tokyo-night",
    "accent": "#7aa2f7",
    "font": "departure",
    "note_size": 17,
    "spacing": "normal",
    "width": "medium",
    "custom_css": ""
  }
}
```

Notes and to-dos share one id sequence (`next_id`). Files written before to-dos existed simply
load with an empty `todos` list — nothing to migrate. Unknown theme or font ids fall back to the
defaults (`dark`, `libron`), so files from older releases keep loading.

## Import from Joplin

A small Blood tool in `tools/joplin/` (its own workspace member) brings an existing Joplin desktop
profile into buarlski. It merges into your current `notes.json` — existing notes, to-dos, ids and
settings are kept.

```sh
# 1. Read-only export of Joplin's database.sqlite + resources into JSON
python3 tools/joplin/export.py ~/.config/joplin-desktop joplin-export.json

# 2. Build and run the Blood importer against your buarlski database
blood build buarlski_joplin.main -o buarlski-joplin
./buarlski-joplin joplin-export.json ~/.local/share/buarlski/notes.json
# (use $XDG_DATA_HOME/buarlski/notes.json or $BUARLSKI_DATA/notes.json if you moved it)
```

What the import does:

- Every non-deleted Joplin note becomes a buarlski note, preserving title and Markdown body and
  keeping Joplin's update order (newest first). Notes from Joplin's main notebook (`normal list`)
  keep their titles; notes from other notebooks get a `[Notebook] ` title prefix because buarlski
  has one flat notes list.
- Every Joplin to-do (`is_todo = 1`) is also added to buarlski's To-dos list: title → text,
  completed state → done. Its full body stays in the note copy.
- Attachments referenced as `:/<resource-id>` are copied into `<data dir>/resources/` and the link
  is rewritten to the new absolute path.
- Notes that look like credentials — titled `github token` or containing a `ghp_` token — are
  skipped on purpose.
- Restart a running `buarlski` server after importing (and delete the temporary export JSON, which
  still contains the raw Joplin data).

## Themes & fonts

Open the **Themes & fonts** page with the palette button in the sidebar (or start the desktop app
with `buarlski-desktop --themes`). Both apps use the same full-window page and live draft previews:
**Reset to defaults** previews the defaults, **Cancel**, the close button or `Esc` discards the
unsaved draft and restores the saved settings, and **Save changes** stores it in `notes.json`
(keeping notes and to-dos edited elsewhere). The footer matches the web page's **Reset to
defaults / Live preview — save to keep it / Cancel / Save changes** layout, and the custom colour
picker and Custom CSS editor are present in both apps.

![buarlski themes and fonts page](docs/theme-page.png)

![hover preview with dots wallpaper](docs/hover-preview.png)

### Themes

25 palettes, sorted into **Light themes** and **Dark themes** in two side-by-side columns in both
the web and desktop pages — light on the left, dark on the right (on phones the columns stack); both
pages have **All / Light / Dark** chips to filter the gallery. Picking a theme also switches to its
signature accent; the accent dots and custom colour picker below can override it afterwards.

| Dark | Light |
| --- | --- |
| Buarlski Dark (`dark`) | Buarlski Light (`light`) |
| **T3 Code Dark** (`t3-dark`) | **T3 Code Light** (`t3-light`) |
| **T3 Code Soft** (`t3-soft`) | **T3 Code Soft Light** (`t3-light-soft`) |
| Tokyo Night (`tokyo-night`) | Paper (`paper`) |
| Catppuccin Mocha (`catppuccin-mocha`) | Cappuccino (`cappuccino`) |
| Nord (`nord`) | Rosé Pine Dawn (`rose-pine-dawn`) |
| Dracula (`dracula`) | Solarized Light (`solarized-light`) |
| Gruvbox Dark (`gruvbox`) | GitHub Light (`github-light`) |
| Everforest (`everforest`) | Catppuccin Latte (`catppuccin-latte`) |
| Rosé Pine (`rose-pine`) | Gruvbox Light (`gruvbox-light`) |
| One Dark (`one-dark`) | |
| GitHub Dark (`github-dark`) | |
| Monokai (`monokai`) | |
| Kanagawa (`kanagawa`) | |
| Carbon (`carbon`) | |

The **T3 Code** themes mirror the neutral near-black / white palette and electric-blue (`#009fff`)
accent of T3 Code / Pierre: `t3-dark` uses `#0a0a0a` content on `#171717` panels with `#fafafa`
text; `t3-soft` is the softer gray variant with `#69b1ff`; `t3-light` and `t3-light-soft` are the
bright neutral counterparts. `capuccino` is accepted as an alias for `cappuccino`. Each card shows
a miniature preview of the theme's background, sidebar, text and accent colours before you pick it.

### Note fonts

Eight choices, picked from preview cards rendered in each font:

| Font id | Family | Where it comes from |
| --- | --- | --- |
| `libron` | **Libron** | bundled default; also used for all interface chrome (brand, tabs, buttons, labels, hints) |
| `departure` | **Departure Mono** | bundled pixel monospace ([departuremono.com](https://departuremono.com)) |
| `jetbrains` | **JetBrains Mono** | bundled coding monospace |
| `fraunces` | **Fraunces** | bundled soft display serif with variable weight 100–900 |
| `atkinson` | **Atkinson Hyperlegible** | bundled high-contrast sans |
| `sans` | System Sans | your OS interface font |
| `serif` | System Serif | your OS serif |
| `mono` | System Mono | your OS monospace |

All five bundled families are embedded in the app: the web app serves WOFF2 files from `/fonts/...`
and the desktop app registers TTF/OTF copies from `desktop/assets/fonts` with Rune, so the chosen
font applies to note titles/body and the To-dos page (heading, summary, input, rows, empty hint) in
both apps. Everything
else in the interface — the “buarlski” brand, Notes / To-dos tabs, buttons, labels, search, hints,
settings and theme-page chrome — is always drawn in **Libron** (regular and bold), so the app keeps
one coherent look even when notes use Departure Mono or Fraunces. See
[`fonts/README.md`](fonts/README.md) for versions, byte counts and licenses.

### Wallpaper

The **Wallpaper** section gives the Notes editor and the To-dos page separate backgrounds. Both
follow the active theme and accent and are saved in `notes.json` as `notes_wallpaper` and
`todos_wallpaper`:

| Id | Look |
| --- | --- |
| `none` | plain theme background (default) |
| `dots` | faint dot grid |
| `grid` | quiet graph-paper lines |
| `lines` | ruled horizontal lines |
| `glow` | soft accent-coloured glow in the corners |

The desktop app draws the same five patterns behind its main pane (dots, grid, ruled lines and
accent glow) and offers the same pickers on its Themes & fonts page.

### Reading comfort

| Option | Values | Default |
| --- | --- | --- |
| Accent colour | 8 presets + custom colour picker | `#e07a5f` |
| Text size | 13–28 px | 17 px |
| Line spacing | Compact (1.5), Normal (1.75), Relaxed (2.0) | Normal |
| Page width | Narrow (620 px), Medium (800 px), Wide (1040 px) | Medium |
| Custom CSS | any CSS | empty |

### Custom CSS variables

The web app applies any CSS you write. The desktop theme page includes the same Custom CSS editor
and saves it to `notes.json`; it natively previews the palette/colour variables (`--bg`, `--bg-soft`,
`--panel`, `--panel-2`, `--text`, `--muted`, `--faint`, `--border`, `--accent`, `--accent-fg`),
`--font-note`, `--radius`, and reading metrics (`--note-size`, `--line`, `--doc-width`) for `:root`
and active `[data-theme="…"]` blocks, while arbitrary selectors apply in the web app. Everything is driven by CSS variables, so custom CSS can override any of it (active theme rules
apply on `:root`, and `[data-theme="tokyo-night"]`-style selectors also match):

| Variable | Default | Controls |
| --- | --- | --- |
| `--font-note` | `var(--font-libron)` | chosen font for note title/body and the To-dos page |
| `--font-ui` | `var(--font-libron)` | interface chrome (brand, tabs, buttons, labels, hints) — Libron |
| `--font-system` | system sans stack | the OS sans stack used by the System Sans option and as a fallback |
| `--font-libron`, `--font-departure`, `--font-jetbrains`, `--font-fraunces`, `--font-atkinson` | bundled stacks | font stacks for each bundled family |
| `--note-size` | `17px` | note body text size |
| `--line` | `1.75` | note body line height |
| `--doc-width` | `800px` | editor column width |
| `--accent`, `--accent-fg` | `#e07a5f`, computed | accent colour and text on top of it |
| `--radius` | `10px` | Rune Kit control rounding on desktop; defined but not used by the web stylesheet |
| `--bg`, `--bg-soft`, `--panel`, `--panel-2`, `--text`, `--muted`, `--faint`, `--border`, `--hover`, `--shadow` | per theme | colours |

The whole interface already uses Libron (`--font-ui: var(--font-libron)`). In the web app, add `:root { --font-ui: var(--font-system); }` to Custom CSS if you prefer the system sans stack for chrome instead.

For example (the `.title` selector applies in the web app; desktop previews the shared variables):

```css
:root {
  --note-size: 19px;
}
.title { letter-spacing: -0.02em; }
```

### Animations and feedback

Colours cross-fade when you switch theme or accent, views slide/fade in with a touch of motion
blur when switching between Notes and To-dos, and opening a note plays a short blur-to-sharp swap
on the editor. Sidebar notes and to-do rows stagger in with a blur when a list changes, hovering a
note or to-do opens a floating reading card that eases out of blur, and changing the note font
cross-fades the editor text (and animates the picked font card) instead of snapping. Theme and font
cards lift on hover and stagger into view, checkboxes pop when ticked, buttons, dialogs and toasts
use the same eased timing, and press feedback is immediate with the pointer cursor shown on every
clickable control. The desktop app uses Rune's spring motion for controls, hover fills and its hover preview card, with
hand cursors over buttons, an I-beam over text fields and distinct pressed colours. The web
animations are plain CSS and respect `prefers-reduced-motion: reduce`, which turns animations and
smooth scrolling off.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+N` / `Cmd+N` | New note (in To-dos mode: focus the new-to-do box) |
| `Ctrl+K` / `Cmd+K` | Focus search |
| `Ctrl+S` / `Cmd+S` | Save the current note now (desktop: save immediately) |
| `Enter` | In To-dos mode: add the to-do; in the web search box: open the first result; in the desktop title: move into the body; in the desktop body: insert a newline |
| `:` (Shift+`.`) | At the start of a body line in the web app: turn it into a `• ` Stichpunkt bullet |
| `Ctrl+1` / `Ctrl+2` | Desktop: switch between Notes and To-dos |
| `Ctrl+,` | Desktop: open Themes & fonts (while it is open, shortcuts stay with the page) |
| `Esc` | Clear search / close the open dialog; in the Themes page on web and desktop, cancel and revert unsaved previews |
| `↓` / `↑` / `Home` / `End` | Move through sidebar results (web app) |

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
`{ "text": "<same text>", "done": true }`. `PUT /api/config` accepts the 25 theme ids and 8 font
ids listed above; invalid values fall back to defaults (`note_size` is clamped to 13–28). Unknown
JSON fields are ignored, and older data files keep loading.

## Development

The repository is a Blood workspace for the web app and Joplin importer, plus a standalone Cargo
crate for the Rune desktop app in `desktop/`. Both apps read and write the same `notes.json` format.

| File | What lives there |
| --- | --- |
| `main.blood` | HTTP server, routes, env parsing, graceful shutdown |
| `store.blood` | data model (notes, to-dos, config), atomic JSON persistence, shared helpers |
| `web.blood` | embedded HTML, CSS and vanilla JS (Notes + To-dos views, theme page, animations) |
| `fonts.blood` | embedded WOFF2 payloads for the five bundled font families |
| `fonts/` | font licenses, notes and regeneration steps |
| `store_tests.blood`, `app_tests.blood` | unit tests and in-memory HTTP tests |
| `desktop/Cargo.toml` | Rune desktop crate (pins the exact Rune revision `fe9b5cf`) |
| `desktop/src/main.rs` | window entry, embedded fonts, scenes and headless UI tests |
| `desktop/src/model.rs` | shared `notes.json` model, atomic merge/save, sanitising |
| `desktop/src/state.rs` | app state, actions, shortcuts and cross-app merge logic |
| `desktop/src/themes.rs` | 25 palettes, 8 fonts, Custom CSS variables and the `rune-kit` token mapping |
| `desktop/src/view.rs` | Rune views: sidebar, editor, to-dos, theme page, wallpapers, previews |
| `desktop/assets/fonts/` | bundled TTF/OTF copies of the five font families |
| `tools/joplin/` | Joplin profile exporter (`export.py`) + Blood importer (`main.blood`, workspace member `buarlski_joplin`) |
| `packaging/buarlski.desktop`, `packaging/buarlski.svg` | launcher entry and icon shipped in releases |
| `docs/blood-postgame.md` | post-game review of building buarlski with Blood |
| `workspace.blood` | workspace members (`.`, `tools/joplin`) and http capability grants |

```sh
blood pkg fetch       # once after cloning
blood check           # typechecks the Blood workspace
blood test            # web unit + HTTP tests
blood lint
blood build buarlski.main -o buarlski
```

The desktop crate builds and tests with Cargo (no GPU or display required for the tests):

```sh
cargo test --manifest-path desktop/Cargo.toml
cargo build --release --manifest-path desktop/Cargo.toml
# Optional (debug build): render one frame offscreen to a PNG, e.g. the theme page
BUARLSKI_DATA=/tmp/buarlski-shot cargo run --manifest-path desktop/Cargo.toml -- --themes --snap /tmp/themes.png
```

Releases are automated: pushing a tag like `v0.9.0` runs
[`.github/workflows/release.yml`](.github/workflows/release.yml), which checks and tests both apps,
builds the Blood web app plus the Rust/Rune desktop app for Linux x86-64 and arm64, and publishes
the tarballs with `SHA256SUMS.txt` on the Releases page. Tarballs include both binaries,
`buarlski.desktop`, `buarlski.svg`, the fonts and their licenses, Rune's MIT license, Inter's OFL license, and Rune's third-party notices; `install.sh` installs the
binaries, launcher entry and icon (it still installs the legacy renderer library for older
releases that bundled one).

## Credits

- [Libron](https://github.com/nicoverbruggen/libron) by Nico Verbruggen, a reading-optimised serif based on Readerly and Newsreader — SIL Open Font License 1.1; see [`fonts/OFL.txt`](fonts/OFL.txt).
- [Departure Mono](https://departuremono.com) by Helena Zhang — SIL Open Font License 1.1; see [`fonts/licenses/DepartureMono-OFL.txt`](fonts/licenses/DepartureMono-OFL.txt).
- [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) by The JetBrains Mono Project Authors — SIL Open Font License 1.1; see [`fonts/licenses/JetBrainsMono-OFL.txt`](fonts/licenses/JetBrainsMono-OFL.txt).
- [Fraunces](https://github.com/undercasetype/Fraunces) by The Fraunces Project Authors — SIL Open Font License 1.1; see [`fonts/licenses/Fraunces-OFL.txt`](fonts/licenses/Fraunces-OFL.txt).
- [Atkinson Hyperlegible](https://www.brailleinstitute.org/freefont) by the Braille Institute of America — SIL Open Font License 1.1; see [`fonts/licenses/AtkinsonHyperlegible-OFL.txt`](fonts/licenses/AtkinsonHyperlegible-OFL.txt).
- The app icon uses the letter “b” from Libron Bold.
- [Rune](https://github.com/anomalyco/rune) is the native UI framework (MIT) powering the desktop window; its embedded Inter fallback (SIL OFL 1.1) and Chromium cursor notices are included in [`packaging/Inter-LICENSE.txt`](packaging/Inter-LICENSE.txt) and [`packaging/Rune-THIRD_PARTY_NOTICES.md`](packaging/Rune-THIRD_PARTY_NOTICES.md).
- The web app is built with [Blood](https://github.com/anomalyco/blood); see [`docs/blood-postgame.md`](docs/blood-postgame.md) for a post-game review of how the language worked out on this project.

## License

[MIT](LICENSE) for the app. The bundled fonts are under the [SIL Open Font License 1.1](fonts/README.md).
