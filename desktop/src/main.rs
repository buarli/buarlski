//! buarlski's native desktop app, rebuilt on the Rune UI framework.
//!
//! It shares `notes.json` with the web app (see `src/model.rs`), follows the web app's themes,
//! fonts, wallpapers and comfort settings, and re-reads the file before every mutation so both
//! apps can run side by side.

#![forbid(unsafe_code)]

mod model;
mod state;
mod themes;
mod view;

use rune::{AppSpec, Cx, El};

use crate::state::{AppState, Page};

/// All bundled note fonts: TTF/OTF copies of the same SIL OFL families the web app serves as
/// WOFF2. `Libron` is both the interface font and the default note font.
const FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/libron-regular.ttf"),
    include_bytes!("../assets/fonts/libron-bold.ttf"),
    include_bytes!("../assets/fonts/departure-regular.otf"),
    include_bytes!("../assets/fonts/jetbrains-regular.ttf"),
    include_bytes!("../assets/fonts/jetbrains-bold.ttf"),
    include_bytes!("../assets/fonts/fraunces-regular.ttf"),
    include_bytes!("../assets/fonts/fraunces-bold.ttf"),
    include_bytes!("../assets/fonts/atkinson-regular.ttf"),
    include_bytes!("../assets/fonts/atkinson-bold.ttf"),
];

const FAMILIES: (&str, &str) = ("Libron", "JetBrains Mono");

fn init() -> AppState {
    AppState::load_from_env()
}

fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    view::view(s, cx)
}

const SCENES: &[(&str, fn(&mut AppState))] = &[
    ("notes", |_| {}),
    ("todos", |s| {
        let mut tx = rune::Tx::default();
        s.set_page(Page::Todos, &mut tx);
        s.search.replace_text("");
    }),
    ("themes", |s| {
        let mut tx = rune::Tx::default();
        s.open_themes(&mut tx);
    }),
    ("todos-themes", |s| {
        let mut tx = rune::Tx::default();
        s.set_page(Page::Todos, &mut tx);
        s.open_themes(&mut tx);
    }),
];

/// Headless startup/persistence smoke test used by release packaging (`--selftest`).
fn selftest() -> Result<(), String> {
    let dir = std::env::temp_dir().join(format!("buarlski-desktop-selftest-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("create temp dir: {e}"))?;
    let path = dir.join("notes.json");
    let result = (|| -> Result<(), String> {
        let mut data = model::Data::default();
        data.create_note("Selftest", "body");
        data.create_todo("todo", false);
        model::save(&path, &data)?;
        let mut state = AppState::from_path(&path, data, false);
        let mut tx = rune::Tx::default();
        state.open_themes(&mut tx);
        state.set_theme("tokyo-night");
        state.set_accent("#4fb3a5");
        state.set_font("departure");
        state.custom_css.replace_text(":root { --accent: #112233; }");
        state.sync_custom_css();
        state.save_themes();
        let disk = model::load(&path)?;
        if disk.config.theme != "tokyo-night"
            || disk.config.accent != "#4fb3a5"
            || disk.config.font != "departure"
            || disk.config.custom_css != ":root { --accent: #112233; }"
            || disk.notes.len() != 1
            || disk.todos.len() != 1
        {
            return Err("selftest persisted unexpected state".into());
        }
        // Also exercise the real Rune view/rendering path headlessly with the embedded fonts.
        let _fonts = rune::text::with_fonts(FONTS, FAMILIES);
        let state = AppState::from_path(&path, disk, false);
        let mut rt = rune::Runtime::new(state, view, (1120.0, 740.0), rune::Env::new(false, 1.0));
        rt.frame(0.0);
        rt.update(|s, _| {
            let mut tx = rune::Tx::default();
            s.set_page(Page::Todos, &mut tx);
        });
        rt.frame(0.0);
        rt.update(|s, _| {
            let mut tx = rune::Tx::default();
            s.open_themes(&mut tx);
        });
        rt.frame(0.0);
        rt.update(|s, _| s.close_themes());
        rt.frame(0.0);
        if rt.state.save_error {
            return Err("selftest render left an error status".into());
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn main() {
    if rune::extra_args().iter().any(|a| a == "--selftest") {
        match selftest() {
            Ok(()) => {
                println!("buarlski-desktop selftest ok");
                return;
            }
            Err(err) => {
                eprintln!("buarlski-desktop selftest failed: {err}");
                std::process::exit(1);
            }
        }
    }
    rune::set_app_id("buarlski");
    rune::run(AppSpec {
        min_size: Some((760.0, 520.0)),
        fonts: FONTS,
        families: FAMILIES,
        scenes: SCENES,
        on_key: Some(state::on_key),
        ..AppSpec::new("buarlski", (1120.0, 740.0), init, view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Data;
    use rune::{Env, Runtime};

    fn seeded_state(tag: &str) -> (std::path::PathBuf, AppState) {
        let dir = std::env::temp_dir().join(format!("buarlski-ui-test-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("notes.json");
        let mut data = Data::default();
        data.create_note(
            "Welcome to buarlski",
            "A quiet place for everything worth remembering.\n\nEverything here lives in one plain JSON file on your computer.",
        );
        let n = data.create_note("Weekend ideas", "Bake sourdough bread. Fix the bike light.");
        data.create_note("Reading list", "Books and long articles to get to this winter.");
        let _ = n;
        data.create_todo("Write the release notes", false);
        data.create_todo("Water the plants", true);
        model::save(&path, &data).unwrap();
        let state = AppState::from_path(&path, data, false);
        (path, state)
    }

    fn focused_key(rt: &Runtime<AppState>) -> Option<String> {
        rt.elements().into_iter().find(|e| e.focused).and_then(|e| e.key)
    }

    #[test]
    fn views_render_at_every_page_and_appearance() {
        for theme in ["dark", "light", "t3-dark", "tokyo-night"] {
            let (path, mut state) = seeded_state(theme);
            state.set_theme(theme);
            let mut rt = Runtime::new(state, view, (1120.0, 740.0), Env::new(false, 1.0));
            rt.frame(0.0);
            rt.update(|s, _| {
                s.page = Page::Todos;
                s.return_page = Page::Todos;
            });
            rt.frame(0.0);
            rt.update(|s, _| {
                s.open_themes(&mut rune::Tx::default());
            });
            rt.frame(0.0);
            rt.update(|s, _| {
                s.close_themes();
            });
            rt.frame(0.0);
            let _ = std::fs::remove_dir_all(path.parent().unwrap());
        }
    }

    #[test]
    fn clicking_sidebar_note_selects_it() {
        let (path, state) = seeded_state("select");
        let mut rt = Runtime::new(state, view, (1120.0, 740.0), Env::new(false, 1.0));
        rt.frame(0.0);
        let (x, y) = rt.find("note-2").expect("second sidebar note");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.selected, Some(2));
        assert_eq!(rt.state.title.text, "Weekend ideas");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn new_note_button_creates_and_focuses_title() {
        let (path, state) = seeded_state("new");
        let mut rt = Runtime::new(state, view, (1120.0, 740.0), Env::new(false, 1.0));
        rt.frame(0.0);
        let (x, y) = rt.find("new-note").expect("new note button");
        rt.pointer_move(x, y);
        rt.frame(0.0);
        assert_eq!(rt.cursor(), rune::Cursor::Pointer);
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        rt.frame(0.0);
        assert_eq!(rt.state.data.notes.len(), 4);
        assert_eq!(rt.state.title.text, "");
        assert_eq!(focused_key(&rt).as_deref(), Some("note-title"));
        assert_eq!(model::load(&path).unwrap().notes.len(), 4);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn theme_page_previews_cancel_and_save_changes() {
        let (path, state) = seeded_state("theme-page");
        // Tall enough that the accent row and footer are visible for pointer clicks.
        let mut rt = Runtime::new(state, view, (1120.0, 2600.0), Env::new(false, 1.0));
        rt.frame(0.0);
        rt.update(|s, _| {
            s.open_themes(&mut rune::Tx::default());
        });
        rt.frame(0.0);
        assert!(rt.find("theme-page-title").is_some());
        assert!(rt.find("theme-tokyo-night").is_some());
        assert!(rt.find("theme-cancel").is_some());
        assert!(rt.find("theme-save").is_some());
        assert!(rt.find("custom-css").is_some());

        // Picking a theme previews only; Cancel throws the draft away.
        let (x, y) = rt.find("theme-tokyo-night").expect("tokyo night card");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.effective_config().theme, "tokyo-night");
        assert_eq!(model::load(&path).unwrap().config.theme, "dark");
        let (x, y) = rt.find("theme-cancel").expect("cancel button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.page, Page::Notes);
        assert_eq!(model::load(&path).unwrap().config.theme, "dark");

        // Reopen, pick a theme, and Save changes persists to notes.json.
        rt.update(|s, _| {
            s.open_themes(&mut rune::Tx::default());
        });
        rt.frame(0.0);
        let (x, y) = rt.find("theme-tokyo-night").expect("tokyo night card");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        let (x, y) = rt.find("theme-save").expect("save button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.page, Page::Notes);
        assert_eq!(model::load(&path).unwrap().config.theme, "tokyo-night");

        // Filter chips still work in the page.
        rt.update(|s, _| {
            s.open_themes(&mut rune::Tx::default());
        });
        rt.frame(0.0);
        let (x, y) = rt.find("filter-light").expect("light filter chip");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.theme_filter, crate::state::ThemeFilter::Light);

        // Accent swatches, fonts, wallpapers and reading chips all preview the draft.
        let (x, y) = rt.find("accent-#4fb3a5").expect("teal accent dot");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.effective_config().accent, "#4fb3a5");
        let (x, y) = rt.find("font-departure").expect("departure font card");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.effective_config().font, "departure");
        let (x, y) = rt.find("wp-notes-dots").expect("notes dots wallpaper");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.effective_config().notes_wallpaper, "dots");
        let (x, y) = rt.find("spacing-relaxed").expect("relaxed spacing chip");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.effective_config().spacing, "relaxed");

        // The custom accent colour button opens the colour picker popover.
        let (x, y) = rt.find("accent-custom").expect("custom accent picker");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.accent_picker_open);
        assert!(rt.find("accent-picker-content").is_some());
        rt.update(|s, _| {
            s.close_accent_picker();
            s.close_themes();
        });
        rt.frame(0.0);
        assert_eq!(rt.state.page, Page::Notes);
        assert_eq!(model::load(&path).unwrap().config.theme, "tokyo-night");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn theme_page_renders_compact_layout_and_reset_button() {
        let (path, state) = seeded_state("theme-compact");
        let mut rt = Runtime::new(state, view, (760.0, 520.0), Env::new(false, 1.0));
        rt.frame(0.0);
        rt.update(|s, _| s.open_themes(&mut rune::Tx::default()));
        rt.frame(0.0);
        let header = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("theme-header"))
            .expect("header");
        assert!(header.rect[0] >= 0.0 && header.rect[0] + header.rect[2] <= 760.0);
        assert!(rt.find("theme-page-title").is_some());
        assert!(rt.find("theme-page-subtitle").is_none());
        assert!(rt.find("theme-now").is_none());
        assert!(rt.find("theme-foot-note").is_none());
        let rect_of = |key: &str| {
            rt.elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some(key))
                .map(|e| e.rect)
                .unwrap_or_else(|| panic!("missing {key}"))
        };
        let light = rect_of("theme-col-light");
        let dark = rect_of("theme-col-dark");
        assert!(dark[1] >= light[1] + light[3] - 1.0, "theme columns should stack compact");
        let libron = rect_of("font-libron");
        let departure = rect_of("font-departure");
        assert!(departure[1] >= libron[1] + libron[3] - 1.0, "fonts should be one column compact");
        let wp_notes = rect_of("wp-notes-row");
        let wp_todos = rect_of("wp-todos-row");
        assert!(wp_todos[1] >= wp_notes[1] + wp_notes[3] - 1.0, "wallpaper fields should stack compact");
        // Reset to defaults previews defaults without closing or saving.
        rt.state.set_theme("tokyo-night");
        rt.frame(0.0);
        let (x, y) = rt.find("theme-reset").expect("reset button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.effective_config().theme, "dark");
        assert_eq!(rt.state.page, Page::Themes);
        assert_eq!(model::load(&path).unwrap().config.theme, "dark");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn save_failure_keeps_draft_open_and_shows_footer_error() {
        let (path, state) = seeded_state("theme-save-fail");
        let mut rt = Runtime::new(state, view, (1120.0, 2600.0), Env::new(false, 1.0));
        rt.frame(0.0);
        rt.update(|s, _| s.open_themes(&mut rune::Tx::default()));
        rt.frame(0.0);
        rt.update(|s, _| s.set_theme("tokyo-night"));
        rt.frame(0.0);
        std::fs::write(&path, "{ broken").unwrap();
        let (x, y) = rt.find("theme-save").expect("save button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.page, Page::Themes);
        assert_eq!(rt.state.effective_config().theme, "tokyo-night");
        assert!(rt.find("theme-foot-note").is_some());
        assert!(rt.state.theme_save_error);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ broken");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn enter_activates_focused_controls() {
        let (path, state) = seeded_state("enter-activate");
        let mut rt = Runtime::new(state, view, (1120.0, 740.0), Env::new(false, 1.0));
        rt.frame(0.0);
        rt.update(|_, tx| tx.focus("new-note", true));
        rt.frame(0.0);
        rt.key(rune::KeyEvent::from(rune::Key::Enter));
        rt.frame(0.0);
        rt.frame(0.0);
        assert_eq!(rt.state.data.notes.len(), 4);
        assert_eq!(model::load(&path).unwrap().notes.len(), 4);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn deleting_a_note_requires_confirmation() {
        let (path, state) = seeded_state("confirm-delete");
        let mut rt = Runtime::new(state, view, (1120.0, 740.0), Env::new(false, 1.0));
        rt.frame(0.0);
        let (x, y) = rt.find("delete-note").expect("delete note button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.confirm_delete.is_some());
        assert!(rt.find("confirm-card").is_some());
        assert_eq!(rt.state.data.notes.len(), 3);
        let (x, y) = rt.find("confirm-cancel").expect("cancel delete button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert!(rt.state.confirm_delete.is_none());
        assert_eq!(rt.state.data.notes.len(), 3);

        let (x, y) = rt.find("delete-note").expect("delete note button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        // Clicking the backdrop dismisses the sheet.
        rt.pointer_down(5.0, 5.0);
        rt.pointer_up(5.0, 5.0);
        rt.frame(0.0);
        assert!(rt.state.confirm_delete.is_none());
        assert_eq!(rt.state.data.notes.len(), 3);

        let (x, y) = rt.find("delete-note").expect("delete note button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        let (x, y) = rt.find("confirm-delete").expect("confirm delete button");
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.0);
        assert_eq!(rt.state.confirm_delete, None);
        assert_eq!(rt.state.data.notes.len(), 2);
        assert_eq!(model::load(&path).unwrap().notes.len(), 2);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn hovering_a_main_todo_row_opens_its_preview_card() {
        let (path, state) = seeded_state("todo-preview-row");
        let mut rt = Runtime::new(state, view, (1120.0, 740.0), Env::new(false, 1.0));
        rt.frame(0.0);
        rt.update(|s, _| s.set_page(Page::Todos, &mut rune::Tx::default()));
        rt.frame(0.0);
        let (x, y) = rt.find("todo-row-4").expect("main todo row");
        rt.pointer_move(x, y);
        rt.frame(0.0);
        rt.frame(0.0);
        assert_eq!(rt.state.preview, Some(crate::state::Preview::Todo(4)));
        assert!(rt.find("todo-preview-card").is_some());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn hovering_a_sidebar_note_opens_its_preview_card() {
        let (path, state) = seeded_state("hover-preview");
        let mut rt = Runtime::new(state, view, (1120.0, 740.0), Env::new(false, 1.0));
        rt.frame(0.0);
        assert!(rt.find("note-preview-2-card").is_none());
        let (x, y) = rt.find("note-2").expect("second sidebar note");
        rt.pointer_move(x, y);
        rt.frame(0.0);
        rt.frame(0.0);
        assert!(rt.find("note-preview-2-card").is_some());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
