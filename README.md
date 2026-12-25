# buarlski

A small, fast, Notion-like notes and to-do app that runs on your own computer.
Written in [Blood](https://github.com/anomalyco/blood) as one ~1 MB web binary plus a native desktop app, with zero frontend dependencies.

![buarlski screenshot](docs/screenshot.png)

- **Local by default** — notes, to-dos and settings live in one plain JSON file on your PC. No account, no cloud, no telemetry.
- **Simple editor** — title, body, autosave, search, newest first, keyboard shortcuts, and hover-preview cards that let you read a note (or to-do) right from the list without opening it. A leading `:` (Shift+`.` on a German keyboard) starts a Stichpunkt bullet.
- **To-do lists** — a second list beside your notes: add, check off, delete, clear completed, search, with a progress bar. Notes and to-dos live in the same file and browser tab, and the chosen note font also styles the To-dos page (web and desktop), while the surrounding interface stays in Libron. The **New note** / **Add to-do** buttons wear a **+1** badge on the left.
- **Native desktop app** — `buarlski-desktop` is a real Blood `pkg/ui` window (no browser, no Electron) that opens the same `notes.json`, so you can switch between the web and desktop views freely. The installer adds a launcher entry and icon, so it shows up in app launchers such as Quickshell, rofi, wofi, GNOME and KDE. The desktop note editor shows eight body lines under **Body**: a full line wraps its overflow onto the line below, `Enter` moves down a line, and a leading `:` makes a Stichpunkt bullet.
- **A theme page worth visiting** — 25 hand-tuned themes, including T3 Code Dark/Soft/Light/Soft Light (near-black neutrals + electric blue), Tokyo Night, Cappuccino, Catppuccin Mocha/Latte, Nord, Dracula, Gruvbox Dark/Light, Everforest, Rosé Pine/Dawn, One Dark, GitHub Dark/Light, Monokai, Kanagawa, Carbon and Solarized Light, sorted into **Light themes** and **Dark themes** — light on the left, dark on the right (with All / Light / Dark filter chips), live previews, any accent colour, separate **wallpapers for Notes and To-dos**, text size, line spacing, page width, raw custom CSS, and eight note fonts. Works in the web app; the desktop app switches its palette, accent, note font and wallpapers from the same page.
- **Bundled fonts** — [Libron](https://github.com/nicoverbruggen/libron), [Departure Mono](https://departuremono.com), JetBrains Mono, Fraunces and Atkinson Hyperlegible ship inside the binary, so notes look the same everywhere with no web-font CDN. The interface itself (brand, tabs, buttons, labels, hints, settings) is set in Libron; the chosen note font styles notes and the To-dos page.
- **Smooth by default** — eased transitions with a touch of motion blur for theme changes, list switches, sidebar entries, note swaps, hover previews, checkboxes, buttons and dialogs, plus full `prefers-reduced-motion` support. Hover feedback answers the pointer almost at once: hovering a note or to-do title washes it in the same translucent accent tint as the selected row (just lighter) and underlines the title, buttons underline their label, and the desktop app's hover preview card is there within a tenth of a second. Sidebar title rows sit close together and their hit boxes touch, so gliding from one title to the next never drops the hover or re-opens the preview.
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
| `~/.local/share/applications/buarlski.desktop` | launcher entry — **buarlski** appears in Quickshell, rofi, wofi, GNOME, KDE and other app launchers |
| `~/.local/share/icons/hicolor/scalable/apps/buarlski.svg` | app icon used by the launcher entry and window switchers |

Options:

```sh
sh install.sh --version v0.9.0   # pick a specific release
sh install.sh --dir ~/bin        # install somewhere else (library goes to <parent>/lib/buarlski)
```

The web binary needs glibc 2.34 or newer (Ubuntu 22.04+, Debian 12+, Fedora 35+). The desktop app
also needs a Wayland or X11 desktop with a Vulkan driver and the usual desktop libraries
(`libwayland-client`, `libxcb`, `libxcb-randr`, `libxkbcommon`, `libharfbuzz`, `libfontconfig`,
`libfreetype`); every mainstream Linux desktop already has them. If you extract the tarball by hand,
run `./buarlski-desktop` next to its `lib/` folder; to add it to launchers, copy `buarlski.desktop`
to `~/.local/share/applications/` (change its `Exec=` to the absolute binary path) and
`buarlski.svg` to `~/.local/share/icons/hicolor/scalable/apps/`.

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
field, eight **Body** lines, **+1 New note**, **-1 Delete note**) and the to-do list (input, **Add**,
checkboxes, **Delete**, **Clear completed**, progress bar). Hovering a note or to-do title washes it
in a translucent accent tint (lighter than the selected row) and underlines it, and hovering a
button underlines its label; the accent action buttons are leaf-shaped pebbles with their label
centred, and sidebar titles sit in compact rows whose hit areas touch so moving between them never
crosses a dead gap. Hovering a note
or to-do in the sidebar (or a to-do card in the list) opens a reading preview card with the note
title and body or the full to-do text. Everything saves automatically to the same
`notes.json` as the web app, so you can use whichever view you like — even at the same time: both
apps re-read the file before every change and apply only their own edit on top, so edits made in
the other one are kept.

Click **Themes** in the sidebar footer (or start it with `buarlski-desktop --themes`) to open the
desktop **Themes & fonts** page: accent swatches, font chips (each drawn in its own font) and notes /
to-dos wallpaper pickers stay at the top, with all 25 theme cards painted in their own palettes
scrolling below in two columns — light themes on the left, dark themes on the right. Every click applies and saves
instantly — there is no separate apply step after **Done**.

The desktop app embeds TTF/OTF copies of the bundled fonts (decoded into `desktop-fonts/` inside the
data directory and registered with FreeType at startup), so the font you pick really is used for
note titles, note text, the notes list, the empty-state heading, and the whole To-dos page (heading,
summary, input, rows and the sidebar to-do labels). The selected font is shared with the web app
through `notes.json`.

![buarlski desktop app](docs/desktop.png)

![buarlski desktop themes and fonts page](docs/desktop-themes.png)

![buarlski desktop to-dos page using Departure Mono](docs/desktop-todos.png)

The desktop **Body** area is a stack of eight single-line fields (the current `pkg/ui` simple
field is single-line), so you can write and read eight lines of a note in the native app. Each row
knows its real text width and the body font's measured character advances: when a line is full the
overflow wraps onto the line below and the caret follows it, `Enter` moves down a line (from the
title into the first body line, too), and typing `:` (Shift+`.` on a German keyboard) at the start
of a line turns it into a `• ` Stichpunkt bullet. The web app handles arbitrary long-form notes.
Both views share the same data, so nothing is lost by switching. After installing, look for **buarlski** in your app
launcher (Quickshell apps tab, rofi, wofi, …); `buarlski.desktop` points `Exec=` at the installed
binary.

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

Open the **Themes & fonts** page with the palette button at the top of the sidebar or the moon/sun
button at the bottom (both open the same full-screen page, in the web app and on the desktop). Every
change previews live across the whole app; **Cancel** or `Esc` reverts it, **Save changes** stores
it in `notes.json`, and **Reset to defaults** puts everything back. The page works entirely in the
web app — no desktop app required.

![buarlski themes and fonts page](docs/theme-page.png)

![hover preview with dots wallpaper](docs/hover-preview.png)

### Themes

25 palettes, sorted into **Light themes** and **Dark themes** in two side-by-side columns in both
the web and desktop pages — light on the left, dark on the right (on phones the columns stack); the
web page also has **All / Light / Dark** chips to filter the gallery. Picking a
theme also switches to its signature accent; the accent dots and colour picker below can override it
afterwards.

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
and the desktop app registers TTF/OTF copies with FreeType, so the chosen font applies to note
titles/body and the To-dos page (heading, summary, input, rows, empty hint) in both apps. Everything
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

The desktop app draws the same five patterns behind its main pane (dots, rules, grid and accent
glow) and offers the same pickers on its Themes & fonts page.

### Reading comfort

| Option | Values | Default |
| --- | --- | --- |
| Accent colour | 8 presets or any custom colour | `#e07a5f` |
| Text size | 13–28 px | 17 px |
| Line spacing | Compact (1.5), Normal (1.75), Relaxed (2.0) | Normal |
| Page width | Narrow (620 px), Medium (800 px), Wide (1040 px) | Medium |
| Custom CSS | any CSS | empty |

### Custom CSS variables

Everything is driven by CSS variables, so custom CSS can override any of it (active theme rules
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
| `--radius` | `10px` | corner rounding |
| `--bg`, `--bg-soft`, `--panel`, `--panel-2`, `--text`, `--muted`, `--faint`, `--border`, `--hover`, `--shadow` | per theme | colours |

The whole interface already uses Libron (`--font-ui: var(--font-libron)`). Add `:root { --font-ui: var(--font-system); }` to Custom CSS if you prefer the system sans stack for chrome instead.

For example:

```css
:root {
  --radius: 14px;
  --note-size: 19px;
}
.title-input { letter-spacing: -0.02em; }
```

### Animations and feedback

Colours cross-fade when you switch theme or accent, views slide/fade in with a touch of motion
blur when switching between Notes and To-dos, and opening a note plays a short blur-to-sharp swap
on the editor. Sidebar notes and to-do rows stagger in with a blur when a list changes, hovering a
note or to-do opens a floating reading card that eases out of blur, and changing the note font
cross-fades the editor text (and animates the picked font card) instead of snapping. Theme and font
cards lift on hover and stagger into view, checkboxes pop when ticked, buttons, dialogs and toasts
use the same eased timing, and press feedback is immediate with the pointer cursor shown on every
clickable control. The desktop app shows hand cursors over buttons, an I-beam over text fields and
distinct pressed colours on every control, washes hovered note/to-do titles in a translucent accent
tint, underlines hovered buttons, and fades/slides rows, cards, wallpapers and its hover preview card
in with spring curves — hover fills, underlines and the preview card use a 0.1 s curve so they keep
up with the pointer instead of trailing it. The web animations are plain CSS and respect
`prefers-reduced-motion: reduce`, which turns animations and smooth scrolling off.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+N` / `Cmd+N` | New note (in To-dos mode: focus the new-to-do box; the desktop app also creates one) |
| `Ctrl+K` / `Cmd+K` | Focus search |
| `Ctrl+S` / `Cmd+S` | Save the current note now (desktop: save immediately) |
| `Enter` | In To-dos mode: add the to-do; in the search box: open the first result; in the title or a desktop body line: move the caret down one line |
| `:` (Shift+`.`) | At the start of a body line: turn it into a `• ` Stichpunkt bullet (web and desktop) |
| `Esc` | Clear search / the to-do box, or close the open dialog (theme page included; reverts unsaved previews) |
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
`{ "text": "<same text>", "done": true }`. `PUT /api/config` accepts the 13 theme ids and 8 font
ids listed above; invalid values fall back to defaults (`note_size` is clamped to 13–28). Unknown
JSON fields are ignored, and older data files keep loading.

## Development

The repository is a small Blood workspace: the web app at the root and the native desktop app in
`desktop/`. The desktop package depends on the root package for the shared data model and storage.

| File | What lives there |
| --- | --- |
| `main.blood` | HTTP server, routes, env parsing, graceful shutdown |
| `store.blood` | data model (notes, to-dos, config), atomic JSON persistence, shared helpers |
| `web.blood` | embedded HTML, CSS and vanilla JS (Notes + To-dos views, theme page, animations) |
| `fonts.blood` | embedded WOFF2 payloads for the five bundled font families |
| `fonts/` | font licenses, notes and regeneration steps |
| `store_tests.blood`, `app_tests.blood` | unit tests and in-memory HTTP tests |
| `desktop/desktop.blood` | native `pkg/ui` window: layout, drawing, theme page, fonts, pointer cursor, message handling |
| `desktop/fontdata.blood` | embedded TTF/OTF copies of the bundled fonts for FreeType |
| `desktop/selftest.blood` | headless end-to-end UI self-test (`buarlski-desktop --selftest`) |
| `tools/joplin/` | Joplin profile exporter (`export.py`) + Blood importer (`main.blood`, workspace member `buarlski_joplin`) |
| `packaging/buarlski.desktop`, `packaging/buarlski.svg` | launcher entry and icon shipped in releases |
| `docs/blood-postgame.md` | post-game review of building buarlski with Blood |
| `workspace.blood` | workspace members (`.`, `desktop`, `tools/joplin`) and http capability grants |

```sh
blood pkg fetch       # once after cloning
blood check           # typechecks all workspace members
blood test            # web unit + HTTP tests (no GPU or wgpu-native needed)
blood lint
blood build buarlski.main -o buarlski
```

The desktop build needs the `wgpu-cc` wrapper described under
[Build from source](#build-from-source). Its self-test drives the real `ui.Scene` (clicks, typing,
Enter, shortcuts, persistence, cross-app merges, theme page picks) without opening a window:

```sh
BLOOD_CC=~/.local/bin/wgpu-cc blood build buarlski_desktop.main -o buarlski-desktop
./buarlski-desktop --selftest
# Optional: render one frame offscreen (no OS window) to a PNG, e.g. the theme page
BUARLSKI_DATA=/tmp/buarlski-shot ./buarlski-desktop --themes --screenshot /tmp/themes.png
```

Releases are automated: pushing a tag like `v0.9.0` runs
[`.github/workflows/release.yml`](.github/workflows/release.yml), which checks and tests the code,
builds the web app plus the desktop app (with Clang 19 and wgpu-native v29) for Linux x86-64 and
arm64, smoke-runs the desktop self-test from the staged archive, and publishes the tarballs with
`SHA256SUMS.txt` on the Releases page. Tarballs include both binaries, `lib/libwgpu_native.so`,
`buarlski.desktop`, `buarlski.svg`, the fonts and their licenses; `install.sh` installs the
binaries, renderer library, launcher entry and icon.

## Credits

- [Libron](https://github.com/nicoverbruggen/libron) by Nico Verbruggen, a reading-optimised serif based on Readerly and Newsreader — SIL Open Font License 1.1; see [`fonts/OFL.txt`](fonts/OFL.txt).
- [Departure Mono](https://departuremono.com) by Helena Zhang — SIL Open Font License 1.1; see [`fonts/licenses/DepartureMono-OFL.txt`](fonts/licenses/DepartureMono-OFL.txt).
- [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) by The JetBrains Mono Project Authors — SIL Open Font License 1.1; see [`fonts/licenses/JetBrainsMono-OFL.txt`](fonts/licenses/JetBrainsMono-OFL.txt).
- [Fraunces](https://github.com/undercasetype/Fraunces) by The Fraunces Project Authors — SIL Open Font License 1.1; see [`fonts/licenses/Fraunces-OFL.txt`](fonts/licenses/Fraunces-OFL.txt).
- [Atkinson Hyperlegible](https://www.brailleinstitute.org/freefont) by the Braille Institute of America — SIL Open Font License 1.1; see [`fonts/licenses/AtkinsonHyperlegible-OFL.txt`](fonts/licenses/AtkinsonHyperlegible-OFL.txt).
- The app icon uses the letter “b” from Libron Bold.
- [wgpu-native](https://github.com/gfx-rs/wgpu-native) provides the Vulkan-backed renderer used by the native desktop window (BSD-3-Clause; `libwgpu_native.so` is bundled in release archives, not stored in this repository).
- Built with [Blood](https://github.com/anomalyco/blood). See [`docs/blood-postgame.md`](docs/blood-postgame.md) for a post-game review of how the language worked out on this project.

## License

[MIT](LICENSE) for the app. The bundled fonts are under the [SIL Open Font License 1.1](fonts/README.md).
