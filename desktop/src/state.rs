//! Application state and the actions that mutate it. Every mutation reloads the shared
//! `notes.json` before applying its own change so edits from a running web app survive.

use std::path::{Path, PathBuf};

use rune::{Key, KeyEvent, TextEdit, Tx};
use rune_kit::Hsv;

use crate::model::{self, Config, Data, Note, Todo};
use crate::themes;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Notes,
    Todos,
    Themes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preview {
    Note(u64),
    SidebarTodo(u64),
    Todo(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeFilter {
    All,
    Light,
    Dark,
}

pub struct AppState {
    pub data_path: PathBuf,
    pub data: Data,
    pub page: Page,
    pub return_page: Page,
    pub selected: Option<u64>,
    pub title: TextEdit,
    pub body: TextEdit,
    pub search: TextEdit,
    pub todo_draft: TextEdit,
    pub status: String,
    pub save_error: bool,
    pub preview: Option<Preview>,
    pub theme_filter: ThemeFilter,
    /// Working copy of the appearance settings while the Themes & fonts page is open. Nothing is
    /// written to `notes.json` until **Save changes**; **Cancel** / `Esc` discard it.
    pub theme_draft: Option<Config>,
    /// Live editor for the Custom CSS textarea, mirrored into `theme_draft.custom_css`.
    pub custom_css: TextEdit,
    /// Hex text field used by the custom accent colour popover.
    pub accent_hex: TextEdit,
    pub accent_picker_open: bool,
    pub theme_save_error: bool,
    /// Live HSV while the colour picker is open so dragging through black/gray keeps its hue.
    pub accent_hsv: Hsv,
    /// Note id awaiting delete confirmation (web shows the same sheet).
    pub confirm_delete: Option<u64>,
    /// Last successfully loaded/persisted title/body for the selected note, used to detect real
    /// local edits even after a failed save.
    pub baseline_title: String,
    pub baseline_body: String,
}

pub fn data_dir_or_exit() -> PathBuf {
    match model::data_dir() {
        Some(dir) => dir,
        None => {
            eprintln!("buarlski-desktop: set HOME, XDG_DATA_HOME, or BUARLSKI_DATA to choose where notes are stored");
            std::process::exit(1);
        }
    }
}

pub fn state_path(dir: &Path) -> PathBuf {
    dir.join("notes.json")
}

impl AppState {
    pub fn load_from_env() -> AppState {
        let dir = data_dir_or_exit();
        let path = state_path(&dir);
        let data = match model::load(&path) {
            Ok(data) => data,
            Err(err) => {
                eprintln!("buarlski-desktop: {err} — fix or move that file, then try again");
                std::process::exit(1);
            }
        };
        let start_themes = rune::extra_args().iter().any(|a| a == "--themes");
        AppState::from_path(&path, data, start_themes)
    }

    /// Build a state over `path` with `data`; tests and scene helpers use this directly.
    pub fn from_path(path: &Path, data: Data, start_themes: bool) -> AppState {
        AppState::new(path.to_path_buf(), data.sanitized(), start_themes)
    }

    fn new(path: PathBuf, data: Data, start_themes: bool) -> AppState {
        let natural_start = if data.notes.is_empty() && !data.todos.is_empty() {
            Page::Todos
        } else {
            Page::Notes
        };
        let start_page = if start_themes { Page::Themes } else { natural_start };
        let selected = data.notes.first().map(|n| n.id);
        let (title_text, body_text) = selected
            .and_then(|id| data.notes.iter().find(|n| n.id == id))
            .map(|n| (n.title.clone(), n.body.clone()))
            .unwrap_or_default();
        let theme_draft = (start_page == Page::Themes).then(|| data.config.clone());
        let custom_css = theme_draft
            .as_ref()
            .map(|d| d.custom_css.clone())
            .unwrap_or_default();
        let accent_hex = theme_draft
            .as_ref()
            .map(|d| d.accent.clone())
            .unwrap_or_else(|| data.config.accent.clone());
        let accent_hsv = Hsv::from_hex(&accent_hex).unwrap_or_default();
        let title_text_clone = title_text.clone();
        let body_text_clone = body_text.clone();
        AppState {
            data_path: path,
            data,
            page: start_page,
            return_page: if start_page == Page::Themes { natural_start } else { start_page },
            selected,
            title: TextEdit::new(title_text),
            body: TextEdit::new(body_text),
            search: TextEdit::default(),
            todo_draft: TextEdit::default(),
            status: "Saved".into(),
            save_error: false,
            preview: None,
            theme_filter: ThemeFilter::All,
            theme_draft,
            custom_css: TextEdit::new(custom_css),
            accent_hex: TextEdit::new(accent_hex),
            accent_picker_open: false,
            theme_save_error: false,
            accent_hsv,
            confirm_delete: None,
            baseline_title: title_text_clone,
            baseline_body: body_text_clone,
        }
    }

    /// The saved appearance settings on disk (in memory).
    #[allow(dead_code)]
    pub fn config(&self) -> &Config {
        &self.data.config
    }

    /// Settings the UI should render with: the unsaved preview draft while the theme page is
    /// open, otherwise the saved config.
    pub fn effective_config(&self) -> &Config {
        self.theme_draft.as_ref().unwrap_or(&self.data.config)
    }

    pub fn current_note(&self) -> Option<&Note> {
        let id = self.selected?;
        self.data.notes.iter().find(|n| n.id == id)
    }

    /// Replaces the editor buffers with the selected note's saved text, preserving the caret if
    /// the text is unchanged.
    fn load_editors_for(&mut self, id: Option<u64>) {
        self.selected = id;
        let (title, body) = id
            .and_then(|id| self.data.notes.iter().find(|n| n.id == id))
            .map(|n| (n.title.clone(), n.body.clone()))
            .unwrap_or_default();
        if self.title.text != title {
            self.title.replace_text(title.clone());
        }
        if self.body.text != body {
            self.body.replace_text(body.clone());
        }
        self.baseline_title = title;
        self.baseline_body = body;
    }

    pub fn has_pending_edits(&self) -> bool {
        self.selected.is_some()
            && (self.title.text != self.baseline_title || self.body.text != self.baseline_body)
    }

    fn reconcile_selection(&mut self) {
        let still_there = self.selected.is_some_and(|id| self.data.note_index(id).is_some());
        if still_there {
            let pending_title = self.title.text != self.baseline_title;
            let pending_body = self.body.text != self.baseline_body;
            if pending_title || pending_body {
                // Keep unsaved local edits after a failed write, but refresh the other field from
                // fresh data so an external change to it isn't hidden.
                if let Some(id) = self.selected {
                    if let Some(i) = self.data.note_index(id) {
                        let (disk_title, disk_body) =
                            (self.data.notes[i].title.clone(), self.data.notes[i].body.clone());
                        if !pending_title {
                            if self.title.text != disk_title {
                                self.title.replace_text(disk_title.clone());
                            }
                            self.baseline_title = disk_title;
                        }
                        if !pending_body {
                            if self.body.text != disk_body {
                                self.body.replace_text(disk_body.clone());
                            }
                            self.baseline_body = disk_body;
                        }
                        let i = self.data.note_index(id).unwrap();
                        if pending_title {
                            self.data.notes[i].title = self.title.text.clone();
                        }
                        if pending_body {
                            self.data.notes[i].body = self.body.text.clone();
                        }
                    }
                }
                return;
            }
            // Refresh the editor buffers from fresh data (an external web edit may have changed
            // this note); load_editors_for keeps the caret when the text is unchanged.
            self.load_editors_for(self.selected);
            return;
        }
        let next = self.data.notes.first().map(|n| n.id);
        self.load_editors_for(next);
    }

    pub fn reload(&mut self) -> bool {
        match model::load(&self.data_path) {
            Ok(data) => {
                self.data = data;
                self.reconcile_selection();
                self.finish_ok();
                true
            }
            Err(_) => {
                self.status = "Couldn't read notes".into();
                self.save_error = true;
                false
            }
        }
    }

    /// Marks the app clean only when no failed/pending note edit is still in memory.
    fn finish_ok(&mut self) {
        if self.has_pending_edits() {
            if !self.save_error {
                self.status = "Unsaved".into();
                self.save_error = true;
            }
        } else {
            self.status = "Saved".into();
            self.save_error = false;
        }
    }

    fn after_mutation(&mut self, result: Result<Data, ()>) -> bool {
        match result {
            Ok(data) => {
                self.data = data;
                self.reconcile_selection();
                self.finish_ok();
                true
            }
            Err(()) => {
                self.status = "Couldn't save".into();
                self.save_error = true;
                false
            }
        }
    }

    /// Applies a data mutation on top of the latest file contents, persists it, and updates the
    /// in-memory view. When the write fails the in-memory copy still reflects the change.
    fn mutate_data<F>(&mut self, change: F)
    where
        F: FnOnce(&mut Data),
    {
        let mut fresh = match model::load(&self.data_path) {
            Ok(data) => data,
            Err(_) => {
                self.status = "Couldn't read notes".into();
                self.save_error = true;
                return;
            }
        };
        change(&mut fresh);
        let fresh = fresh.sanitized();
        match model::save(&self.data_path, &fresh) {
            Ok(()) => {
                self.data = fresh;
                self.reconcile_selection();
                self.finish_ok();
            }
            Err(_) => {
                self.data = fresh;
                self.reconcile_selection();
                self.status = "Couldn't save".into();
                self.save_error = true;
            }
        }
    }

    fn mutate_config<F>(&mut self, change: F)
    where
        F: FnOnce(&mut Config),
    {
        self.mutate_data(|data| change(&mut data.config));
    }

    // ------------------------------------------------------------------ navigation

    pub fn set_page(&mut self, page: Page, tx: &mut Tx) {
        match page {
            Page::Themes => self.open_themes(tx),
            Page::Notes | Page::Todos => {
                let switched = self.page != page;
                if self.page == Page::Themes {
                    self.theme_draft = None;
                    self.accent_picker_open = false;
                    self.theme_save_error = false;
                } else {
                    self.return_page = page;
                }
                self.reload();
                self.custom_css.replace_text(self.data.config.custom_css.clone());
                self.accent_hex.replace_text(self.data.config.accent.clone());
                self.accent_hsv = Hsv::from_hex(&self.data.config.accent).unwrap_or_default();
                self.page = page;
                self.confirm_delete = None;
                if switched {
                    self.search.replace_text("");
                }
                self.preview = None;
            }
        }
    }

    pub fn open_themes(&mut self, _tx: &mut Tx) {
        if self.page == Page::Themes {
            return;
        }
        self.return_page = if self.page == Page::Todos { Page::Todos } else { Page::Notes };
        self.reload();
        let draft = self.data.config.clone();
        self.custom_css.replace_text(draft.custom_css.clone());
        self.accent_hex.replace_text(draft.accent.clone());
        self.accent_hsv = Hsv::from_hex(&draft.accent).unwrap_or_default();
        self.theme_draft = Some(draft);
        self.page = Page::Themes;
        self.preview = None;
        self.accent_picker_open = false;
        self.theme_save_error = false;
    }

    /// Cancel / close / Escape: throw away the preview draft and return to the saved settings.
    pub fn close_themes(&mut self) {
        self.theme_draft = None;
        self.accent_picker_open = false;
        self.theme_save_error = false;
        let reloaded = self.reload();
        self.custom_css.replace_text(self.data.config.custom_css.clone());
        self.accent_hex.replace_text(self.data.config.accent.clone());
        self.accent_hsv = Hsv::from_hex(&self.data.config.accent).unwrap_or_default();
        self.page = if self.return_page == Page::Todos { Page::Todos } else { Page::Notes };
        if reloaded {
            self.finish_ok();
        }
    }

    /// Save changes: write the preview draft's config to `notes.json`, preserving notes/to-dos
    /// written concurrently by the web app, then close the page.
    pub fn save_themes(&mut self) {
        let Some(draft) = self.theme_draft.clone() else {
            return;
        };
        let draft = draft.sanitized();
        let mut fresh = match model::load(&self.data_path) {
            Ok(data) => data,
            Err(_) => {
                self.theme_save_error = true;
                self.status = "Couldn't read notes".into();
                self.save_error = true;
                return;
            }
        };
        fresh.config = draft;
        let fresh = fresh.sanitized();
        match model::save(&self.data_path, &fresh) {
            Ok(()) => {
                self.data = fresh;
                self.theme_draft = None;
                self.accent_picker_open = false;
                self.theme_save_error = false;
                self.page = if self.return_page == Page::Todos { Page::Todos } else { Page::Notes };
                self.reconcile_selection();
                self.custom_css.replace_text(self.data.config.custom_css.clone());
                self.accent_hex.replace_text(self.data.config.accent.clone());
                self.accent_hsv = Hsv::from_hex(&self.data.config.accent).unwrap_or_default();
                self.finish_ok();
            }
            Err(_) => {
                self.theme_save_error = true;
                self.status = "Couldn't save".into();
                self.save_error = true;
            }
        }
    }

    pub fn toggle_accent_picker(&mut self) {
        if self.theme_draft.is_none() {
            return;
        }
        self.accent_picker_open = !self.accent_picker_open;
        if self.accent_picker_open {
            let hex = self.effective_config().accent.clone();
            self.accent_hex.replace_text(hex.clone());
            self.accent_hsv = Hsv::from_hex(&hex).unwrap_or_default();
        }
    }

    pub fn close_accent_picker(&mut self) {
        self.accent_picker_open = false;
    }

    pub fn sync_custom_css(&mut self) {
        if let Some(draft) = &mut self.theme_draft {
            draft.custom_css = self.custom_css.text.clone();
            self.theme_save_error = false;
        }
    }

    pub fn set_mode(&mut self, index: usize, tx: &mut Tx) {
        let page = if index == 1 { Page::Todos } else { Page::Notes };
        self.set_page(page, tx);
    }

    pub fn select_note(&mut self, id: u64) {
        let same = self.selected == Some(id);
        if !same && self.has_pending_edits() {
            self.sync_note_edit();
            if self.has_pending_edits() {
                return;
            }
        }
        if !self.reload() {
            return;
        }
        if self.data.note_index(id).is_some() {
            self.page = Page::Notes;
            self.return_page = Page::Notes;
            if same {
                self.reconcile_selection();
            } else {
                self.load_editors_for(Some(id));
            }
            self.finish_ok();
            self.preview = None;
        } else {
            self.reconcile_selection();
            self.finish_ok();
        }
    }

    // ------------------------------------------------------------------ notes

    pub fn new_note(&mut self, tx: &mut Tx) {
        if self.has_pending_edits() {
            self.sync_note_edit();
            if self.has_pending_edits() {
                return;
            }
        }
        let mut created = None;
        match model::mutate(&self.data_path, |fresh| {
            created = Some(fresh.create_note("", "").id);
        }) {
            Ok(data) => {
                self.data = data;
            }
            Err(_) => {
                self.status = "Couldn't save".into();
                self.save_error = true;
                return;
            }
        }
        if let Some(id) = created {
            self.page = Page::Notes;
            self.return_page = Page::Notes;
            self.load_editors_for(Some(id));
            self.preview = None;
            self.search.replace_text("");
            self.finish_ok();
            tx.focus("note-title", true);
        }
    }

    pub fn request_delete_note(&mut self) {
        if self.selected.is_some() {
            self.confirm_delete = self.selected;
        }
    }

    pub fn cancel_delete_note(&mut self) {
        self.confirm_delete = None;
    }

    pub fn delete_note(&mut self) {
        let Some(id) = self.selected else { return };
        let old_index = self.data.note_index(id).unwrap_or(0);
        match model::mutate(&self.data_path, |fresh| {
            fresh.remove_note(id);
        }) {
            Ok(data) => {
                self.data = data;
                self.confirm_delete = None;
                let next = if self.data.notes.is_empty() {
                    None
                } else {
                    let i = old_index.min(self.data.notes.len() - 1);
                    Some(self.data.notes[i].id)
                };
                self.load_editors_for(next);
                self.finish_ok();
                self.preview = None;
            }
            Err(_) => {
                // Keep the note, its pending edits, and the confirmation sheet open.
                self.status = "Couldn't save".into();
                self.save_error = true;
            }
        }
    }

    /// Called from the title input after every edit: merge only the title so a concurrent web
    /// edit to the body survives.
    pub fn sync_note_title(&mut self) {
        self.sync_note_part(true);
    }

    /// Called from the body input after every edit: merge only the body.
    pub fn sync_note_body(&mut self) {
        self.sync_note_part(false);
    }

    /// Merge both title and body (Ctrl+S / tests), writing only fields that differ from the last
    /// known on-disk note so Ctrl+S while idle never overwrites a concurrent web edit.
    pub fn sync_note_edit(&mut self) {
        let Some(id) = self.selected else {
            self.reload();
            return;
        };
        let title_dirty = self.title.text != self.baseline_title;
        let body_dirty = self.body.text != self.baseline_body;
        if !title_dirty && !body_dirty {
            self.reload();
            return;
        }
        let title = self.title.text.clone();
        let body = self.body.text.clone();
        if let Some(i) = self.data.note_index(id) {
            if title_dirty { self.data.notes[i].title = title.clone(); }
            if body_dirty { self.data.notes[i].body = body.clone(); }
        }
        let result = model::mutate(&self.data_path, |fresh| {
            if let Some(i) = fresh.note_index(id) {
                if title_dirty { fresh.notes[i].title = title.clone(); }
                if body_dirty { fresh.notes[i].body = body.clone(); }
                let note = fresh.notes.remove(i);
                fresh.notes.insert(0, note);
            }
        });
        match result {
            Ok(data) => {
                let missing = data.note_index(id).is_none();
                self.data = data;
                if missing {
                    self.reconcile_selection();
                    self.preview = None;
                } else {
                    self.load_editors_for(Some(id));
                }
                self.finish_ok();
            }
            Err(_) => {
                self.status = "Couldn't save".into();
                self.save_error = true;
            }
        }
    }

    fn sync_note_part(&mut self, title_changed: bool) {
        let Some(id) = self.selected else {
            self.reload();
            return;
        };
        let title = self.title.text.clone();
        let body = self.body.text.clone();
        if let Some(i) = self.data.note_index(id) {
            if title_changed {
                self.data.notes[i].title = title.clone();
            } else {
                self.data.notes[i].body = body.clone();
            }
        }
        let result = model::mutate(&self.data_path, |fresh| {
            if let Some(i) = fresh.note_index(id) {
                if title_changed {
                    fresh.notes[i].title = title.clone();
                } else {
                    fresh.notes[i].body = body.clone();
                }
                let note = fresh.notes.remove(i);
                fresh.notes.insert(0, note);
            }
        });
        match result {
            Ok(data) => {
                let missing = data.note_index(id).is_none();
                self.data = data;
                if missing {
                    self.reconcile_selection();
                    self.preview = None;
                } else if let Some(i) = self.data.note_index(id) {
                    if title_changed {
                        self.baseline_title = self.data.notes[i].title.clone();
                    } else {
                        self.baseline_body = self.data.notes[i].body.clone();
                    }
                    self.reconcile_selection();
                }
                self.finish_ok();
            }
            Err(_) => {
                self.status = "Couldn't save".into();
                self.save_error = true;
            }
        }
    }

    pub fn save_now(&mut self) {
        self.sync_note_edit();
    }

    // ------------------------------------------------------------------ to-dos

    pub fn add_todo(&mut self, tx: &mut Tx) {
        let text = self.todo_draft.text.trim().to_owned();
        if text.is_empty() {
            tx.focus("todo-input", true);
            return;
        }
        let result = model::mutate(&self.data_path, |fresh| {
            fresh.create_todo(text.clone(), false);
        })
        .map_err(|_| ());
        let saved = self.after_mutation(result);
        if saved {
            self.todo_draft.replace_text("");
            self.search.replace_text("");
        }
        tx.focus("todo-input", true);
    }

    pub fn set_todo_done(&mut self, id: u64, done: bool) {
        let result = model::mutate(&self.data_path, |fresh| {
            if let Some(i) = fresh.todo_index(id) {
                fresh.todos[i].done = done;
            }
        })
        .map_err(|_| ());
        let _ = self.after_mutation(result);
    }

    pub fn delete_todo(&mut self, id: u64) {
        let result = model::mutate(&self.data_path, |fresh| {
            fresh.remove_todo(id);
        })
        .map_err(|_| ());
        let _ = self.after_mutation(result);
    }

    pub fn clear_done_todos(&mut self) {
        let result = model::mutate(&self.data_path, |fresh| {
            fresh.clear_done_todos();
        })
        .map_err(|_| ());
        let _ = self.after_mutation(result);
    }

    // ------------------------------------------------------------------ appearance

    /// Applies a draft/editor mutation: while the theme page is open only the in-memory preview
    /// changes; elsewhere (programmatic/test calls) the change is persisted immediately.
    fn mutate_appearance<F>(&mut self, change: F)
    where
        F: FnOnce(&mut Config),
    {
        if let Some(draft) = &mut self.theme_draft {
            change(draft);
            self.theme_save_error = false;
        } else {
            self.mutate_config(change);
        }
    }

    pub fn set_theme(&mut self, id: &str) {
        let id = themes::canonical_theme_id(id);
        let accent = themes::theme_accent(&id);
        self.mutate_appearance(|c| {
            c.theme = id.clone();
            c.accent = accent.clone();
        });
        if self.accent_picker_open {
            let hex = self.effective_config().accent.clone();
            self.accent_hex.replace_text(hex.clone());
            self.accent_hsv = Hsv::from_hex(&hex).unwrap_or_default();
        }
    }

    pub fn set_accent(&mut self, hex: &str) {
        let Some(hex) = model::normalize_hex(hex) else {
            return;
        };
        self.accent_hsv = Hsv::from_hex(&hex).unwrap_or(self.accent_hsv);
        if self.accent_picker_open {
            self.accent_hex.replace_text(hex.clone());
        }
        self.mutate_appearance(|c| c.accent = hex.clone());
    }

    /// Live colour-picker update: keeps the full HSV (hue/saturation survive dragging to black).
    pub fn set_accent_hsv(&mut self, hsv: Hsv) {
        if self.theme_draft.is_none() {
            return;
        }
        self.accent_hsv = hsv;
        let hex = hsv.hex();
        self.mutate_appearance(|c| c.accent = hex.clone());
    }

    pub fn set_font(&mut self, id: &str) {
        if !themes::FONTS.iter().any(|f| f.id == id) {
            return;
        }
        let id = id.to_owned();
        self.mutate_appearance(|c| c.font = id.clone());
    }

    pub fn set_wallpaper(&mut self, notes: bool, id: &str) {
        if !themes::WALLPAPERS.iter().any(|(w, _)| *w == id) {
            return;
        }
        let id = id.to_owned();
        self.mutate_appearance(|c| {
            if notes {
                c.notes_wallpaper = id.clone();
            } else {
                c.todos_wallpaper = id.clone();
            }
        });
    }

    pub fn set_note_size(&mut self, size: f32) {
        let size = (size.round() as i64).clamp(13, 28) as u64;
        self.mutate_appearance(|c| c.note_size = size);
    }

    pub fn set_spacing(&mut self, id: &str) {
        if !matches!(id, "compact" | "normal" | "relaxed") {
            return;
        }
        let id = id.to_owned();
        self.mutate_appearance(|c| c.spacing = id.clone());
    }

    pub fn set_width(&mut self, id: &str) {
        if !matches!(id, "narrow" | "medium" | "wide") {
            return;
        }
        let id = id.to_owned();
        self.mutate_appearance(|c| c.width = id.clone());
    }

    pub fn set_theme_filter(&mut self, filter: ThemeFilter) {
        self.theme_filter = filter;
    }

    pub fn reset_appearance(&mut self) {
        let defaults = Config::default();
        if self.theme_draft.is_some() {
            self.theme_draft = Some(defaults.clone());
            self.custom_css.replace_text(defaults.custom_css.clone());
            self.accent_hex.replace_text(defaults.accent.clone());
            self.accent_hsv = Hsv::from_hex(&defaults.accent).unwrap_or_default();
            self.accent_picker_open = false;
            self.theme_save_error = false;
        } else {
            self.mutate_config(|c| *c = defaults);
        }
    }

    // ------------------------------------------------------------------ derived lists

    pub fn query(&self) -> String {
        self.search.text.trim().to_owned()
    }

    pub fn visible_notes(&self) -> Vec<&Note> {
        let q = self.query();
        self.data
            .notes
            .iter()
            .filter(|n| model::matches_query(&n.title, &q) || model::matches_query(&n.body, &q))
            .collect()
    }

    pub fn visible_todos(&self) -> Vec<&Todo> {
        let q = self.query();
        let mut todos: Vec<&Todo> = self
            .data
            .todos
            .iter()
            .filter(|t| model::matches_query(&t.text, &q))
            .collect();
        // Web sidebar lists open to-dos first, matching the main To-dos list.
        todos.sort_by_key(|t| t.done);
        todos
    }

}

/// Application-level keyboard shortcuts. Rune routes keys the focused field didn't consume here.
pub fn on_key(s: &mut AppState, ev: &KeyEvent, tx: &mut Tx) -> bool {
    // The delete confirmation sheet behaves like a modal dialog.
    if s.confirm_delete.is_some() {
        if ev.key == Key::Escape {
            s.cancel_delete_note();
            return true;
        }
        if ev.is_command('s') || ev.is_command('n') || ev.is_command('k')
            || ev.is_command('1') || ev.is_command('2') || ev.is_command(',')
        {
            return true;
        }
        return false;
    }
    // The theme page behaves like the web dialog: Esc / the close button / Cancel discard the
    // draft, while document shortcuts don't fire underneath it.
    if s.page == Page::Themes {
        if ev.key == Key::Escape {
            if s.accent_picker_open {
                s.close_accent_picker();
            } else {
                s.close_themes();
            }
            return true;
        }
        if ev.is_command('s') || ev.is_command('n') || ev.is_command('k')
            || ev.is_command('1') || ev.is_command('2') || ev.is_command(',')
        {
            return true;
        }
        return false;
    }
    if ev.is_command('n') {
        if s.page == Page::Todos {
            tx.focus("todo-input", true);
        } else {
            s.new_note(tx);
        }
        return true;
    }
    if ev.is_command('k') {
        tx.focus("search-input", true);
        return true;
    }
    if ev.is_command('s') {
        s.save_now();
        return true;
    }
    if ev.is_command(',') {
        s.open_themes(tx);
        return true;
    }
    if ev.is_command('1') {
        s.set_page(Page::Notes, tx);
        return true;
    }
    if ev.is_command('2') {
        s.set_page(Page::Todos, tx);
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::Runtime;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("buarlski-state-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("notes.json")
    }

    #[test]
    fn note_edits_merge_with_external_writes() {
        let path = scratch("merge");
        let mut state = AppState::from_path(&path, Data::default(), false);
        let mut tx = Tx::default();
        state.new_note(&mut tx);
        let id = state.selected.unwrap();
        state.title.replace_text("Desk note");
        state.body.replace_text("hello");
        state.sync_note_edit();

        // The web app adds a note and a to-do behind our back.
        let mut web = model::load(&path).unwrap();
        let web_note = web.create_note("From web", "");
        let web_todo = web.create_todo("Web todo", false);
        model::save(&path, &web).unwrap();

        state.title.replace_text("Desk note edited");
        state.sync_note_edit();
        let disk = model::load(&path).unwrap();
        let saved_note = disk.notes.iter().find(|n| n.id == id).unwrap();
        assert_eq!(saved_note.title, "Desk note edited");
        assert_eq!(saved_note.body, "hello");
        assert!(disk.notes.iter().any(|n| n.id == web_note.id));
        assert!(disk.todos.iter().any(|t| t.id == web_todo.id));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn todos_add_toggle_delete_and_clear() {
        let path = scratch("todos");
        let mut state = AppState::from_path(&path, Data::default(), false);
        let mut tx = Tx::default();
        state.todo_draft.replace_text("Buy milk");
        state.add_todo(&mut tx);
        let disk = model::load(&path).unwrap();
        assert_eq!(disk.todos.len(), 1);
        let todo_id = disk.todos[0].id;
        state.set_todo_done(todo_id, true);
        assert!(model::load(&path).unwrap().todos[0].done);
        state.clear_done_todos();
        assert!(model::load(&path).unwrap().todos.is_empty());
        state.todo_draft.replace_text("Walk");
        state.add_todo(&mut tx);
        let disk = model::load(&path).unwrap();
        state.delete_todo(disk.todos[0].id);
        assert!(model::load(&path).unwrap().todos.is_empty());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn theme_drafts_cancel_save_reset_and_keep_notes() {
        let path = scratch("config");
        let mut data = Data::default();
        data.create_note("Keep me", "body");
        model::save(&path, &data).unwrap();
        let mut state = AppState::from_path(&path, data, true);
        assert_eq!(state.page, Page::Themes);
        assert_eq!(state.config().theme, "dark");

        // Picks preview in memory only until Save changes.
        state.set_theme("tokyo-night");
        assert_eq!(state.effective_config().theme, "tokyo-night");
        assert_eq!(state.effective_config().accent, "#7aa2f7");
        assert_eq!(state.config().theme, "dark");
        state.set_accent("#4fb3a5");
        state.set_font("departure");
        state.set_wallpaper(true, "dots");
        state.set_wallpaper(false, "glow");
        state.set_spacing("relaxed");
        state.set_width("wide");
        state.set_note_size(19.0);
        state.custom_css.replace_text(":root { --accent: #4fb3a5; }");
        state.sync_custom_css();
        assert_eq!(model::load(&path).unwrap().config.theme, "dark");

        // Cancel discards the draft.
        state.close_themes();
        assert_eq!(state.page, Page::Notes);
        assert_eq!(model::load(&path).unwrap().config.theme, "dark");

        // Reopen, mutate, save: everything persists and notes stay.
        state.open_themes(&mut Tx::default());
        state.set_theme("tokyo-night");
        state.set_accent("#4fb3a5");
        state.set_font("departure");
        state.set_wallpaper(true, "dots");
        state.set_wallpaper(false, "glow");
        state.set_spacing("relaxed");
        state.set_width("wide");
        state.set_note_size(19.0);
        state.custom_css.replace_text(":root { --accent: #4fb3a5; }");
        state.sync_custom_css();
        state.save_themes();
        assert_eq!(state.page, Page::Notes);
        let disk = model::load(&path).unwrap();
        assert_eq!(disk.config.theme, "tokyo-night");
        assert_eq!(disk.config.accent, "#4fb3a5");
        assert_eq!(disk.config.font, "departure");
        assert_eq!(disk.config.notes_wallpaper, "dots");
        assert_eq!(disk.config.todos_wallpaper, "glow");
        assert_eq!(disk.config.spacing, "relaxed");
        assert_eq!(disk.config.width, "wide");
        assert_eq!(disk.config.note_size, 19);
        assert_eq!(disk.config.custom_css, ":root { --accent: #4fb3a5; }");
        assert_eq!(disk.notes[0].title, "Keep me");

        // Reset to defaults previews defaults until saved.
        state.open_themes(&mut Tx::default());
        state.reset_appearance();
        assert_eq!(state.effective_config().theme, "dark");
        assert_eq!(state.effective_config().accent, "#e07a5f");
        assert_eq!(state.effective_config().custom_css, "");
        assert_eq!(state.custom_css.text, "");
        assert_eq!(model::load(&path).unwrap().config.theme, "tokyo-night");
        state.save_themes();
        let disk = model::load(&path).unwrap();
        assert_eq!(disk.config.theme, "dark");
        assert_eq!(disk.config.accent, "#e07a5f");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn saving_theme_changes_keeps_concurrent_web_edits() {
        let path = scratch("config-merge");
        let mut data = Data::default();
        data.create_note("Keep me", "body");
        model::save(&path, &data).unwrap();
        let mut state = AppState::from_path(&path, data, false);
        state.open_themes(&mut Tx::default());

        let mut web = model::load(&path).unwrap();
        let web_note = web.create_note("From web", "hello");
        model::save(&path, &web).unwrap();

        state.set_theme("tokyo-night");
        state.save_themes();
        let disk = model::load(&path).unwrap();
        assert_eq!(disk.config.theme, "tokyo-night");
        assert!(disk.notes.iter().any(|n| n.id == web_note.id));
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn reload_refreshes_stale_editors_and_field_sync_preserves_other_field() {
        let path = scratch("stale-editors");
        let mut data = Data::default();
        let note = data.create_note("Title", "body");
        let id = note.id;
        model::save(&path, &data).unwrap();
        let mut state = AppState::from_path(&path, data, false);
        assert_eq!(state.title.text, "Title");

        // Web edits the note while desktop is elsewhere.
        let mut web = model::load(&path).unwrap();
        let i = web.note_index(id).unwrap();
        web.notes[i].title = "Web title".into();
        web.notes[i].body = "Web body".into();
        model::save(&path, &web).unwrap();
        state.open_themes(&mut Tx::default());
        state.close_themes();
        assert_eq!(state.title.text, "Web title");
        assert_eq!(state.body.text, "Web body");

        // Desktop edits only the title while the web concurrently edits the body.
        let mut web = model::load(&path).unwrap();
        let i = web.note_index(id).unwrap();
        web.notes[i].body = "Web body 2".into();
        model::save(&path, &web).unwrap();
        state.title.replace_text("Desk title");
        state.sync_note_title();
        let disk = model::load(&path).unwrap();
        let i = disk.note_index(id).unwrap();
        assert_eq!(disk.notes[i].title, "Desk title");
        assert_eq!(disk.notes[i].body, "Web body 2");
        assert_eq!(state.body.text, "Web body 2");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn failed_note_save_keeps_pending_edit_and_ctrl_s_retries() {
        use std::os::unix::fs::PermissionsExt;
        let path = scratch("retry-save");
        let mut data = Data::default();
        data.create_note("Title", "body");
        data.create_note("Other", "other body");
        model::save(&path, &data).unwrap();
        let mut state = AppState::from_path(&path, data, false);
        let note_id = state.selected.unwrap();
        let dir = path.parent().unwrap();
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o555)).unwrap();
        state.title.replace_text("Unsaved title");
        state.sync_note_title();
        assert!(state.save_error);
        assert!(state.has_pending_edits());
        let selected_before = state.selected;
        let other_id = state.data.notes.iter().find(|n| n.id != state.selected.unwrap()).unwrap().id;
        state.select_note(other_id);
        assert_eq!(state.selected, selected_before, "failed pending edit blocks switching");
        let notes_before = state.data.notes.len();
        state.new_note(&mut Tx::default());
        assert_eq!(state.selected, selected_before, "failed pending edit blocks new note");
        assert_eq!(state.data.notes.len(), notes_before);
        assert_eq!(state.title.text, "Unsaved title");
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        // A reload or re-selecting the same note while pending must not discard the edit.
        state.reload();
        assert_eq!(state.title.text, "Unsaved title");
        assert_eq!(state.current_note().unwrap().title, "Unsaved title");
        let id = state.selected.unwrap();
        state.select_note(id);
        assert_eq!(state.title.text, "Unsaved title");
        // Saving a different field must preserve the still-pending title.
        state.body.replace_text("Unsaved body");
        state.sync_note_body();
        assert_eq!(state.title.text, "Unsaved title");
        assert!(state.has_pending_edits());
        assert!(state.save_error);
        // An unrelated successful mutation must not claim everything is saved.
        let mut tx = Tx::default();
        state.todo_draft.replace_text("unrelated");
        state.add_todo(&mut tx);
        assert!(state.save_error);
        state.save_now();
        assert!(!state.save_error);
        assert!(!state.has_pending_edits());
        let disk = model::load(&path).unwrap();
        let saved = disk.notes.iter().find(|n| n.id == note_id).unwrap();
        assert_eq!(saved.title, "Unsaved title");
        assert_eq!(saved.body, "Unsaved body");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn failed_todo_add_preserves_draft_input() {
        let path = scratch("todo-fail");
        let mut state = AppState::from_path(&path, Data::default(), false);
        let mut tx = Tx::default();
        let missing_parent = path.parent().unwrap().join("file-as-dir");
        std::fs::write(&missing_parent, "x").unwrap();
        state.data_path = missing_parent.join("notes.json");
        state.page = Page::Todos;
        state.todo_draft.replace_text("Keep this draft");
        state.search.replace_text("filter");
        state.add_todo(&mut tx);
        assert!(state.save_error);
        assert_eq!(state.todo_draft.text, "Keep this draft");
        assert_eq!(state.search.text, "filter");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn failed_todo_mutations_keep_previous_state() {
        let path = scratch("todo-mutations-fail");
        let mut data = Data::default();
        let todo = data.create_todo("Keep", false);
        let id = todo.id;
        model::save(&path, &data).unwrap();
        let mut state = AppState::from_path(&path, data, false);
        let blocker = path.parent().unwrap().join("blocker");
        std::fs::write(&blocker, "x").unwrap();
        state.data_path = blocker.join("notes.json");
        state.set_todo_done(id, true);
        assert!(!state.data.todos[0].done);
        assert_eq!(state.data.todos.len(), 1);
        state.delete_todo(id);
        assert_eq!(state.data.todos.len(), 1);
        state.set_todo_done(id, true);
        state.data.todos[0].done = true;
        state.clear_done_todos();
        assert_eq!(state.data.todos.len(), 1);
        assert!(state.save_error);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn failed_note_delete_keeps_note_pending_edit_and_dialog() {
        use std::os::unix::fs::PermissionsExt;
        let path = scratch("delete-fail");
        let mut data = Data::default();
        let note = data.create_note("Keep", "body");
        let id = note.id;
        model::save(&path, &data).unwrap();
        let mut state = AppState::from_path(&path, data, false);
        let dir = path.parent().unwrap();
        state.title.replace_text("Pending title");
        state.request_delete_note();
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o555)).unwrap();
        state.delete_note();
        assert!(state.save_error);
        assert_eq!(state.confirm_delete, Some(id));
        assert_eq!(state.data.notes.len(), 1);
        assert_eq!(state.title.text, "Pending title");
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        state.delete_note();
        assert_eq!(state.confirm_delete, None);
        assert!(state.data.notes.is_empty());
        assert!(!state.save_error);
        assert!(model::load(&path).unwrap().notes.is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn editing_a_note_moves_it_to_the_top() {
        let path = scratch("move-top");
        let mut data = Data::default();
        data.create_note("First", "one");
        let second = data.create_note("Second", "two");
        model::save(&path, &data).unwrap();
        let mut state = AppState::from_path(&path, data, false);
        let first_id = state.data.notes[1].id;
        state.select_note(first_id);
        state.title.replace_text("First edited");
        state.sync_note_title();
        let disk = model::load(&path).unwrap();
        assert_eq!(disk.notes[0].id, first_id);
        assert_ne!(disk.notes[0].id, second.id);
        assert_eq!(disk.notes[0].title, "First edited");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn unreadable_file_is_never_overwritten_by_mutations_or_theme_save() {
        let path = scratch("corrupt");
        let mut data = Data::default();
        data.create_note("Keep", "body");
        model::save(&path, &data).unwrap();
        let mut state = AppState::from_path(&path, data, false);
        std::fs::write(&path, "{ broken json").unwrap();

        state.set_accent("#112233");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ broken json");
        assert!(state.save_error);

        state.open_themes(&mut Tx::default());
        state.set_theme("tokyo-night");
        state.save_themes();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "{ broken json");
        assert!(state.theme_save_error);
        assert_eq!(state.page, Page::Themes);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn theme_page_with_todos_only_returns_to_todos() {
        let path = scratch("themes-todos");
        let mut data = Data::default();
        data.create_todo("Only todo", false);
        model::save(&path, &data).unwrap();
        let mut state = AppState::from_path(&path, data, true);
        assert_eq!(state.page, Page::Themes);
        assert_eq!(state.return_page, Page::Todos);
        state.close_themes();
        assert_eq!(state.page, Page::Todos);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn shortcuts_focus_todo_input_in_todos_mode_and_confirm_delete_blocks_shortcuts() {
        let path = scratch("shortcuts");
        let mut data = Data::default();
        data.create_note("Note", "body");
        data.create_todo("Todo", false);
        model::save(&path, &data).unwrap();
        let mut state = AppState::from_path(&path, data, false);
        let mut tx = Tx::default();
        state.set_page(Page::Todos, &mut tx);
        let before_notes = state.data.notes.len();
        let ev = KeyEvent { key: Key::Command('n'), mods: rune::Mods::NONE };
        assert!(on_key(&mut state, &ev, &mut tx));
        assert_eq!(state.page, Page::Todos);
        assert_eq!(state.data.notes.len(), before_notes);

        state.set_page(Page::Notes, &mut tx);
        state.request_delete_note();
        assert!(state.confirm_delete.is_some());
        let esc = KeyEvent { key: Key::Escape, mods: rune::Mods::NONE };
        assert!(on_key(&mut state, &esc, &mut tx));
        assert!(state.confirm_delete.is_none());
        assert_eq!(state.data.notes.len(), 1);

        // Escape in a non-search field no longer clears the search query globally.
        state.search.replace_text("keep me");
        assert!(!on_key(&mut state, &esc, &mut tx));
        assert_eq!(state.search.text, "keep me");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn idle_save_does_not_overwrite_external_edit_and_preset_accent_syncs_hex() {
        let path = scratch("idle-save");
        let mut data = Data::default();
        let note = data.create_note("Title", "body");
        let id = note.id;
        model::save(&path, &data).unwrap();
        let mut state = AppState::from_path(&path, data, false);
        let mut web = model::load(&path).unwrap();
        let i = web.note_index(id).unwrap();
        web.notes[i].title = "Web title".into();
        web.notes[i].body = "Web body".into();
        model::save(&path, &web).unwrap();
        state.save_now();
        let disk = model::load(&path).unwrap();
        let i = disk.note_index(id).unwrap();
        assert_eq!(disk.notes[i].title, "Web title");
        assert_eq!(disk.notes[i].body, "Web body");

        state.open_themes(&mut Tx::default());
        state.toggle_accent_picker();
        state.set_accent("#4fb3a5");
        assert_eq!(state.accent_hex.text, "#4fb3a5");
        // Leaving the page through set_page discards the draft.
        state.set_accent("#112233");
        state.set_page(Page::Notes, &mut Tx::default());
        assert!(state.theme_draft.is_none());
        assert_eq!(state.effective_config().accent, "#e07a5f");
        assert_eq!(state.page, Page::Notes);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn accent_hsv_keeps_hue_through_black_and_normalizes_short_hex() {
        let path = scratch("accent-hsv");
        let mut state = AppState::from_path(&path, Data::default(), true);
        state.set_accent(" #ABC ");
        assert_eq!(state.effective_config().accent, "#aabbcc");
        state.set_accent_hsv(Hsv { h: 200.0, s: 1.0, v: 0.0 });
        assert_eq!(state.accent_hsv.h, 200.0);
        state.set_accent_hsv(Hsv { h: 200.0, s: 1.0, v: 0.8 });
        assert!(state.effective_config().accent.starts_with('#'));
        assert_ne!(state.effective_config().accent, "#000000");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    #[test]
    fn runtime_constructs_with_the_side_effects_disabled() {
        // Keep `Runtime` imported for UI tests in this module; this also makes sure state is
        // buildable without a display.
        let path = scratch("runtime");
        let state = AppState::from_path(&path, Data::default(), false);
        let mut rt = Runtime::new(state, |_: &AppState, _| rune::col(), (320.0, 200.0), rune::Env::new(true, 1.0));
        rt.frame(0.0);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }
}
