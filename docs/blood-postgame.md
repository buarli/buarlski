# Post-game: building buarlski in Blood

> **Historical note:** this review covers the Blood era of the project. The desktop app was later rebuilt on the [Rune UI framework](https://github.com/anomalyco/rune) in Rust (see `desktop/` and the README), and is no longer a Blood `pkg/ui` workspace member. The numbers below describe the v0.7.0 Blood desktop window.

*What it was like to take buarlski from a ~500-line notes demo to a multi-platform
(v0.7.0) Blood app with a web UI, a native `pkg/ui` desktop window, 25 themes, eight
fonts, to-do lists, a Joplin importer and release automation.*

## By the numbers

| | |
| --- | --- |
| Hand-written Blood | ~5,600 lines across 3 workspace members (`buarlski`, `buarlski_desktop`, `buarlski_joplin`) |
| Largest source | `web.blood` (~2,700 lines, mostly embedded HTML/CSS/JS raw strings) |
| Native desktop | `desktop/desktop.blood` (~1,100 lines) + `desktop/selftest.blood` (~350) |
| Embedded font payloads | `fonts.blood` (~0.54 MB base64 WOFF2) and `desktop/fontdata.blood` (~0.89 MB base64 TTF/OTF), both single-line constants |
| Binaries | web ~1.6 MB, desktop ~2.7 MB (+ 9.3 MB `libwgpu_native.so`), Joplin importer ~0.36 MB |
| Tests | 17 `blood test` tests, 136 browser/CDP checks, 91 desktop `--selftest` checks |
| External deps | one root dep (`http`, with its `schedule`/`tls`/`tls.io`), `ui` + 6 kernel packages for the desktop member |
| Releases shipped | v0.1.0 → v0.7.0 |

## What Blood got right

- **Structured, readable code.** Services (`needs`), failure rows (`fails`), `@derive(std.Json)`
  structs with defaults, pattern matching and `match`/`try`/`catch` read cleanly. The store,
  HTTP layer and desktop handlers are easy to follow six weeks later.
- **Compiler diagnostics are the best part of the toolchain.** Errors name the rejected
  concept (`moved_read_param`, `unreachable_catch_arm`, `service_wiring`, `extra_struct_field`),
  show the exact expression and usually give a concrete fix ("write `move` on that parameter",
  "add `needs { … }`"). `blood check` is fast enough to run after every edit.
- **Effect tracking pays off.** Adding `needs { std.sys.Fs }` to a function is honest
  documentation; the compiler refused every attempt to call filesystem code from a callback
  that did not declare it, which made the web/desktop shared-file merge design explicit.
- **JSON is painless.** Defaults on struct fields gave us backward compatibility for free:
  old `notes.json` files without `todos`, and old configs without new fields, decode with
  defaults, and unknown fields are ignored. The same trick made the Joplin export structs tiny.
- **Workspaces are exactly what the project needed.** Keeping the desktop app as a second
  workspace member that depends on the root package meant the web build/tests never needed
  Clang 19, wgpu-native or Vulkan; the root stays a single `blood test` away from green.
- **Testing is built in.** `blood test` with `std.sys.MemFs` made HTTP/store tests instant and
  deterministic. A headless `ui.Scene` plus `FakeShell`/`Window.headless` made it possible to
  drive the real desktop layout (typing, Enter, wheel, focus, cursor roles) without a display.
- **One binary per program.** Embedding HTML/CSS/JS and even fonts as raw strings keeps
  deployment trivial: a single executable plus (for desktop) one shared library.
- **`blood guide` is terse but effective** once you know which topic to ask for; the
  `.blood/pkgs/...` source tree is readable and served as the real reference when the guide ran out.

## Where it hurt (and what we did about it)

### Native GUI (`pkg/ui` v0.0.22)

- **Single-line fields only.** `v.field`/`ui.TextField` are single-line by design; the
  multi-line `SharedDocument` editor has no public text accessor and its commit path is not wired
  for app consumption from outside `ui`. Result: the desktop notes body edits one line at a
  time and points long-form writing at the web app. This was the biggest product limitation.
- **No built-in cursor handling in `ui.run`.** Buttons get hover styling but the window never
  changed the pointer shape. We replaced `ui.run` with a host-measured loop
  (`Window.open` → `poll_inputs_with` → `Scene.step_host_with` → `Window.present`) and drove
  `Window.set_cursor` from `Scene.hovered()` + `a11y.node(id).role`.
- **Fonts are not loaded by `ui.run`.** We embedded TTF/OTF copies of the bundled fonts (static
  Fraunces weights via fontTools), unpack them at startup and register each family with
  `Window.font(face, "/abs/path.ttf", weight)`. The path-vs-family-name heuristic (a slash means
  a file, otherwise a fontconfig lookup) is undocumented but works.
- **Callbacks cannot write `needs`.** An inline closure that called a `needs { std.sys.Fs }`
  helper was rejected when passed to `ui.run`; a named function pointer with `needs` was
  accepted. We only found the working shape by probing the compiler.
- **Text stepping gotcha.** `Scene.step_with` takes a `TextSystem` (`OutlineText` for tests);
  accurate host text needs `Scene.step_host_with` + `Window`, while `poll_inputs_with` still
  wants an `OutlineText` argument. Fine once known, surprising when not.
- **No layout inspector.** Centering bugs (the empty state, footer baselines, placeholder/caret
  overlap) had to be diagnosed by rendering offscreen (`SurfaceMode.Headless` + screenshot) and
  measuring pixels with a script. Adding `--screenshot PATH` to the desktop binary made that loop fast.

### Linux native build friction

- Blood compiles external C with `-fno-gnu-inline-asm`, but `pkg/ui` uses GNU inline asm for ELF
  `.deplibs`; a `BLOOD_CC` wrapper that inserts `-fgnu-inline-asm` before `--` is mandatory on our
  Clang 23.
- External C headers are confined to the package or system include directories, so wgpu-native
  headers must live in `/usr/local/include` (or be bind-mounted there with `bwrap`). `pkg/ui`
  expects wgpu-native v29 and links `libwgpu_native.so`; the release workflow installs Clang 19
  from apt.llvm.org and stages wgpu-native into `/usr/local`. Workable, but the barrier to a
  first successful desktop build is high.

### Language/tooling rough edges

- **`let` is mutable, `let mut` is gone** — fine, but older examples and muscle memory disagree.
- **Ownership conventions produce noise.** Chasing `moved_read_param` / "takes argument by `move`"
  with `.clone()` at call sites is frequent; `blood lint` then asks you to remove some of those
  clones.
- **Service roots are strict.** Only `main`/tests can `provide { std.sys.Host }`; a non-`main`
  entry (`selftest`) could not, so the desktop self-test and the window share one `main` with
  flags. `provide` of multiple layers must be a valid root bundle.
- **Stdlib paper cuts:** `std.os.args()` omits argv[0]; `std.path.parent` has `fails { std.NotFound }`
  that must be handled even for an absolute file path; JSON decode fails with `std.json.Bad`
  (not `std.Malformed`); `std.sys.Fs.write` takes an owned `Vec<u8>` after base64 decoding.
- **Lint signal-to-noise:** `blood lint` prints hundreds of `advice` lines from dependency
  packages (`http`, `ui`, `tls`) before your own crate's few findings; filtering is manual.
  When it does speak about our files it was accurate (unused `fails`, needless clones).
- **Docs vs. reality:** the UI guide is a compact cheat sheet; the real API lives in source.
  We learned `Window.set_cursor`, `Scene.step_host_with`, `Window.font` path handling and the
  screenshot verb by reading `.blood/pkgs/...`. A generated API index or better `blood guide ui`
  would save hours.
- **Generated data files:** font payloads are single 700 KB raw-string lines; the compiler,
  editor and git diff handle them, but keep them in their own file.

### Bugs worth remembering

- **Shared-file clobbering.** Originally both apps cached `Data` in memory and wrote the whole
  file back. Editing in web could erase a desktop change (and vice versa). Fix: every request /
  desktop message re-reads `notes.json`, applies only its own change and writes back.
- **A stale server is a data-loss bug.** During the Joplin import we found an old v0.2.0
  `buarlski` process still listening with 3 stale notes in memory; saving from its old UI would
  have overwritten everything. Restarting the server against the new binary fixed it — a good
  argument for storing the authoritative copy on disk (or adding file locking/version checks).
- **Desktop feedback needed pixels, not just state.** Pressed colours, baseline alignment,
  placeholder ink and centering were only solved by rendering headless PNGs and checking
  coordinates.

## Scorecard (for this project)

| Area | Score | Notes |
| --- | --- | --- |
| Language expressiveness & safety | 8/10 | Services + JSON derives + defaults are a joy; clone/move friction |
| Compiler errors & speed | 9/10 | Best-in-class messages, fast checks |
| Stdlib | 7.5/10 | Solid core (fs, json, http ecosystem, base64, MemFs); small gaps |
| Docs / discoverability | 6/10 | `blood guide` helps; native UI needs source reading |
| Tooling & releases | 7.5/10 | Workspace, lockfile, lint, test great; lint noise and Linux UI C setup cost points |
| Native UI (`pkg/ui`) | 5.5/10 | Good looking, capable engine with custom drawing; single-line fields, no pointer API in `ui.run`, heavy Linux prerequisites |
| Overall for local-first apps | **7.5/10** | A genuinely pleasant way to build a self-contained web+desktop tool if you accept the native-toolkit workarounds |

## If we kept going

1. Multi-line desktop editing (either a public document-text API in `pkg/ui` or a textarea-style
   control) — the single biggest UX gap.
2. A proper in-app Joplin importer screen with notebook→tag mapping and an undo/preview step.
3. Incremental/partial saves or file locking for truly concurrent web+desktop sessions.
4. `--screenshot`-based visual regression checks in CI (needs a software Vulkan path or headless
   GPU on runners).
5. Upstream-friendly `pkg/ui` conveniences: cursor shape option on `ui.run`, font-file helpers,
   multi-line fields.

*— written after v0.5.2, updated for v0.7.0.*
