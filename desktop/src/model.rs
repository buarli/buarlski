//! The on-disk data model shared with the web app (`notes.json`) and the small, defensive
//! reads/writes around it. The web app and the desktop app can edit the same file at the same
//! time: every mutation re-reads the file first, applies only its own change, and writes the
//! merged result back atomically.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::themes;

/// One note. The list in [`Data::notes`] is kept newest-first.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Note {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
}

/// One to-do. Items are kept in the order they were added (newest first).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Todo {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

/// Appearance and reading-comfort settings. Unknown values fall back to the defaults so a file
/// coming from a newer release keeps loading.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Config {
    pub theme: String,
    pub accent: String,
    pub font: String,
    pub notes_wallpaper: String,
    pub todos_wallpaper: String,
    pub note_size: u64,
    pub spacing: String,
    pub width: String,
    pub custom_css: String,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            theme: "dark".into(),
            accent: "#e07a5f".into(),
            font: "libron".into(),
            notes_wallpaper: "none".into(),
            todos_wallpaper: "none".into(),
            note_size: 17,
            spacing: "normal".into(),
            width: "medium".into(),
            custom_css: String::new(),
        }
    }
}

/// The whole database stored as pretty-printed JSON in `notes.json`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Data {
    pub next_id: u64,
    pub notes: Vec<Note>,
    pub todos: Vec<Todo>,
    pub config: Config,
}

impl Default for Data {
    fn default() -> Self {
        Data { next_id: 1, notes: Vec::new(), todos: Vec::new(), config: Config::default() }
    }
}

impl Config {
    /// Replace unknown theme/font/wallpaper values with defaults and clamp numeric settings.
    pub fn sanitized(self) -> Config {
        let theme = themes::canonical_theme_id(&self.theme);
        let accent = normalize_hex(&self.accent).unwrap_or_else(|| "#e07a5f".into());
        let font = if themes::FONTS.iter().any(|f| f.id == self.font) { self.font } else { "libron".into() };
        let notes_wallpaper = sanitize_wallpaper(self.notes_wallpaper);
        let todos_wallpaper = sanitize_wallpaper(self.todos_wallpaper);
        let note_size = self.note_size.clamp(13, 28);
        let spacing = match self.spacing.as_str() {
            "compact" | "relaxed" => self.spacing,
            _ => "normal".into(),
        };
        let width = match self.width.as_str() {
            "narrow" | "wide" => self.width,
            _ => "medium".into(),
        };
        Config {
            theme,
            accent,
            font,
            notes_wallpaper,
            todos_wallpaper,
            note_size,
            spacing,
            width,
            custom_css: self.custom_css,
        }
    }
}

impl Data {
    pub fn sanitized(mut self) -> Data {
        self.config = self.config.sanitized();
        self
    }

    pub fn note_index(&self, id: u64) -> Option<usize> {
        self.notes.iter().position(|n| n.id == id)
    }

    pub fn todo_index(&self, id: u64) -> Option<usize> {
        self.todos.iter().position(|t| t.id == id)
    }

    /// Adds a note at the top of the list and returns it.
    pub fn create_note(&mut self, title: impl Into<String>, body: impl Into<String>) -> Note {
        let note = Note { id: self.next_id, title: title.into(), body: body.into() };
        self.next_id = self.next_id.saturating_add(1);
        self.notes.insert(0, note.clone());
        note
    }

    /// Removes a note, returning whether it existed.
    pub fn remove_note(&mut self, id: u64) -> bool {
        if let Some(i) = self.note_index(id) {
            self.notes.remove(i);
            true
        } else {
            false
        }
    }

    /// Adds a to-do at the top of the list and returns it.
    pub fn create_todo(&mut self, text: impl Into<String>, done: bool) -> Todo {
        let todo = Todo { id: self.next_id, text: text.into(), done };
        self.next_id = self.next_id.saturating_add(1);
        self.todos.insert(0, todo.clone());
        todo
    }

    pub fn remove_todo(&mut self, id: u64) -> bool {
        if let Some(i) = self.todo_index(id) {
            self.todos.remove(i);
            true
        } else {
            false
        }
    }

    pub fn clear_done_todos(&mut self) -> usize {
        let before = self.todos.len();
        self.todos.retain(|t| !t.done);
        before - self.todos.len()
    }
}

/// Trim, validate and canonicalise a CSS hex colour (`#abc` -> `#aabbcc`, lowercase), matching
/// the web app's `normalizeAccent`.
pub fn normalize_hex(s: &str) -> Option<String> {
    let s = s.trim();
    let bytes = s.as_bytes();
    let lower = s.to_ascii_lowercase();
    if bytes.len() == 4 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit()) {
        let b = lower.as_bytes();
        return Some(format!("#{0}{0}{1}{1}{2}{2}", b[1] as char, b[2] as char, b[3] as char));
    }
    if bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit()) {
        return Some(lower);
    }
    None
}


fn sanitize_wallpaper(s: String) -> String {
    if matches!(s.as_str(), "none" | "dots" | "grid" | "lines" | "glow") { s } else { "none".into() }
}

/// `$BUARLSKI_DATA`, else `$XDG_DATA_HOME/buarlski`, else `$HOME/.local/share/buarlski`.
pub fn data_dir() -> Option<PathBuf> {
    if let Some(dir) = env_non_empty("BUARLSKI_DATA") {
        return Some(PathBuf::from(dir));
    }
    if let Some(dir) = env_non_empty("XDG_DATA_HOME") {
        return Some(PathBuf::from(dir).join("buarlski"));
    }
    env_non_empty("HOME").map(|home| PathBuf::from(home).join(".local/share/buarlski"))
}

fn env_non_empty(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

/// Reads `notes.json`; a missing or blank file starts a fresh database.
pub fn load(path: &Path) -> Result<Data, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Data::default()),
        Err(err) => return Err(format!("could not read {}: {err}", path.display())),
    };
    if text.trim().is_empty() {
        return Ok(Data::default());
    }
    match serde_json::from_str::<Data>(&text) {
        Ok(data) => Ok(data.sanitized()),
        Err(err) => Err(format!("could not parse {}: {err}", path.display())),
    }
}

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Atomically replaces `notes.json` (write to a unique sibling temp file with restrictive
/// permissions, then rename), so a crash never leaves a half-written file behind and concurrent
/// writers never share a temp path. Existing file permissions are preserved when replacing.
pub fn save(path: &Path, data: &Data) -> Result<(), String> {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    if !parent.as_os_str().is_empty() {
        fs::create_dir_all(parent).map_err(|e| format!("could not create {}: {e}", parent.display()))?;
    }
    let text = serde_json::to_string_pretty(data).map_err(|e| format!("could not encode notes: {e}"))?;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("notes.json");
    let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp = parent.join(format!(".{name}.{}.{}.tmp", std::process::id(), seq));
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let write_result = (|| -> Result<(), String> {
        let mut file = options
            .open(&tmp)
            .map_err(|e| format!("could not write {}: {e}", tmp.display()))?;
        file.write_all(text.as_bytes())
            .map_err(|e| format!("could not write {}: {e}", tmp.display()))?;
        if let Ok(meta) = fs::metadata(path) {
            let _ = fs::set_permissions(&tmp, meta.permissions());
        }
        fs::rename(&tmp, path).map_err(|e| format!("could not replace {}: {e}", path.display()))
    })();
    if write_result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    write_result
}

/// Reloads the latest file from disk (when it exists and parses), applies `change`, saves it and
/// returns the merged data. This keeps edits made in the web app while both are open.
pub fn mutate<F>(path: &Path, change: F) -> Result<Data, String>
where
    F: FnOnce(&mut Data),
{
    let mut fresh = load(path)?;
    change(&mut fresh);
    fresh = fresh.sanitized();
    save(path, &fresh)?;
    Ok(fresh)
}

pub fn desktop_title(note: &Note) -> String {
    let title = note.title.trim();
    if title.is_empty() { "Untitled".into() } else { title.to_owned() }
}

/// A one-line preview of the note body for the sidebar and the hover card.
pub fn note_excerpt(note: &Note, max_chars: usize) -> String {
    let line = note
        .body
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    truncate_chars(line, max_chars)
}

pub fn note_preview_lines(note: &Note, max_chars: usize, max_lines: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut truncated = false;
    for raw in note.body.lines() {
        let line = raw.trim();
        if line.is_empty() {
            if !out.is_empty() && out.last().is_some_and(|l: &String| !l.is_empty()) && out.len() < max_lines {
                out.push(String::new());
            }
            continue;
        }
        if out.len() >= max_lines {
            truncated = true;
            break;
        }
        // Wrap long lines into word-aware chunks so the card stays readable.
        let mut rest = line;
        while !rest.is_empty() {
            if out.len() >= max_lines {
                truncated = true;
                break;
            }
            let (chunk, tail) = split_chars(rest, max_chars);
            out.push(chunk.to_owned());
            rest = tail.trim_start();
        }
        if truncated {
            break;
        }
    }
    if out.len() > max_lines {
        out.truncate(max_lines);
        truncated = true;
    }
    if truncated {
        if let Some(last) = out.last_mut() {
            if !last.ends_with('…') {
                last.push('…');
            }
        }
    }
    out
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut out: String = s.chars().take(max_chars).collect();
    if s.chars().count() > max_chars {
        out.push('…');
    }
    out
}

fn split_chars(s: &str, max_chars: usize) -> (&str, &str) {
    if s.chars().count() <= max_chars {
        return (s, "");
    }
    let mut end = s.len();
    let mut count = 0usize;
    for (idx, _) in s.char_indices() {
        if count == max_chars {
            end = idx;
            break;
        }
        count += 1;
    }
    // Prefer breaking at a space if one is reasonably close to the limit.
    if let Some(space) = s[..end].rfind(' ') {
        if space > end / 2 {
            return (&s[..space], &s[space..]);
        }
    }
    (&s[..end], &s[end..])
}

pub fn word_count(text: &str) -> usize {
    text.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).count()
}

pub fn matches_query(haystack: &str, query: &str) -> bool {
    let query = query.trim();
    if query.is_empty() {
        return true;
    }
    let haystack = haystack.to_lowercase();
    query
        .to_lowercase()
        .split_whitespace()
        .all(|term| haystack.contains(term))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_file_loads_with_defaults() {
        let dir = std::env::temp_dir().join(format!("buarlski-model-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("notes.json");
        fs::write(
            &path,
            r##"{"next_id":5,"notes":[{"id":4,"title":"Old note","body":"old body"}],"config":{"theme":"dark","accent":"#8b7fd6","custom_font":"x"}}"##,
        )
        .unwrap();
        let data = load(&path).unwrap();
        assert_eq!(data.notes.len(), 1);
        assert!(data.todos.is_empty());
        assert_eq!(data.config.accent, "#8b7fd6");
        assert_eq!(data.config.font, "libron");
        assert_eq!(data.config.note_size, 17);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn hex_normalization_matches_web() {
        assert_eq!(normalize_hex(" #ABC ").as_deref(), Some("#aabbcc"));
        assert_eq!(normalize_hex("#A1B2C3").as_deref(), Some("#a1b2c3"));
        assert_eq!(normalize_hex("red"), None);
        let c = Config { accent: " #4FB ".into(), ..Config::default() }.sanitized();
        assert_eq!(c.accent, "#44ffbb");
    }

    #[test]
    fn config_sanitizes_unknown_values() {
        let c = Config {
            theme: "capuccino".into(),
            accent: "nope".into(),
            font: "missing".into(),
            notes_wallpaper: "stars".into(),
            todos_wallpaper: "glow".into(),
            note_size: 99,
            spacing: "wide".into(),
            width: "tiny".into(),
            custom_css: "x".into(),
        }
        .sanitized();
        assert_eq!(c.theme, "cappuccino");
        assert_eq!(c.accent, "#e07a5f");
        assert_eq!(c.font, "libron");
        assert_eq!(c.notes_wallpaper, "none");
        assert_eq!(c.todos_wallpaper, "glow");
        assert_eq!(c.note_size, 28);
        assert_eq!(c.spacing, "normal");
        assert_eq!(c.width, "medium");
        assert_eq!(c.custom_css, "x");
    }

    #[test]
    fn note_preview_truncation_signals_more_text() {
        let note = Note {
            id: 1,
            title: "Long".into(),
            body: "one\ntwo\nthree\nfour".into(),
        };
        let lines = note_preview_lines(&note, 20, 2);
        assert_eq!(lines, vec!["one".to_string(), "two…".to_string()]);
        let short = Note { body: "one\ntwo".into(), ..note };
        assert_eq!(note_preview_lines(&short, 20, 2), vec!["one".to_string(), "two".to_string()]);
    }

    #[test]
    fn mutations_merge_with_external_writes() {
        let dir = std::env::temp_dir().join(format!("buarlski-merge-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("notes.json");
        save(&path, &Data::default()).unwrap();

        // The web app adds a note and a to-do.
        let mut web = load(&path).unwrap();
        let web_note = web.create_note("From web", "");
        let web_todo = web.create_todo("Web todo", false);
        save(&path, &web).unwrap();

        // The desktop app adds its own to-do after reloading, keeping the web rows.
        let merged = mutate(&path, |d| {
            d.create_todo("Typed after web", false);
        })
        .unwrap();
        assert_eq!(merged.todos.len(), 2);
        assert_eq!(merged.todos[0].text, "Typed after web");
        assert!(merged.notes.iter().any(|n| n.id == web_note.id));
        assert!(merged.todos.iter().any(|t| t.id == web_todo.id));
        let _ = fs::remove_dir_all(&dir);
    }
}
