//! The whole desktop UI, built from Rune elements and `rune-kit` controls with the same layout,
//! palette, typography and motion as the web app.

use rune::tok::motion;
use rune::{
    Color, Cx, El, Icon, Key, ScrollSpec, Span, TextStyle, Tx, canvas_with, col, el, icon, row, text, text_input,
};
use rune_kit::{
    Checkbox, ColorPicker, HoverCard, Hsv, IconButton, IconButtonVariant, Kit, Placement, Popover, Progress,
    SegmentedControl, Slider, TextInput, glyphs,
};

use crate::model::{self, Config, Note, Todo};
use crate::state::{AppState, Page, Preview, ThemeFilter};
use crate::themes::{self, Paint, ThemeDef};

// ------------------------------------------------------------------ icons (from the web UI)

pub static ICON_PALETTE: Icon = Icon {
    name: "buarlski-palette",
    view: 24.0,
    body: r#"<path d="M12 3a9 9 0 1 0 0 18h1.6a2.4 2.4 0 0 0 0-4.8h-.8a2.2 2.2 0 0 1 0-4.4h4.2A4 4 0 0 0 21 7.8C21 5 17 3 12 3Z" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none"/><circle cx="7.6" cy="11.2" r="1" fill="currentColor"/><circle cx="10.2" cy="7.6" r="1" fill="currentColor"/><circle cx="14.6" cy="7.6" r="1" fill="currentColor"/>"#,
};

pub static ICON_NOTES: Icon = Icon {
    name: "buarlski-notes",
    view: 24.0,
    body: r#"<path d="M5 4h14v16H5zM8.5 9h7M8.5 13h7M8.5 17h4" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static ICON_TODOS: Icon = Icon {
    name: "buarlski-todos",
    view: 24.0,
    body: r#"<path d="m4 7 2 2 3.5-3.5M4 17l2 2 3.5-3.5M13 7h7M13 17h7" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static ICON_TRASH: Icon = Icon {
    name: "buarlski-trash",
    view: 24.0,
    body: r#"<path d="M4 7h16M9 7V5a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2M6 7l1 12a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1l1-12M10 11v5M14 11v5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub static ICON_SEARCH: Icon = Icon {
    name: "buarlski-search",
    view: 24.0,
    body: r#"<circle cx="11" cy="11" r="7" stroke="currentColor" stroke-width="2" fill="none"/><path d="m20 20-3.2-3.2" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>"#,
};

pub static ICON_CLOSE: Icon = Icon {
    name: "buarlski-close",
    view: 24.0,
    body: r#"<path d="M6 6l12 12M18 6 6 18" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

// ------------------------------------------------------------------ small style helpers

fn ui(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).lh((size * 1.42).round())
}

fn ui_lh(size: f32, weight: f32, lh: f32) -> TextStyle {
    TextStyle::new(size, weight).lh(lh)
}

fn note_style(cfg: &Config, size: f32, weight: f32, line: f32) -> TextStyle {
    TextStyle::new(size, weight).family(themes::note_family(cfg)).lh(line)
}


fn paint_for(cfg: &Config) -> Paint {
    themes::paint_with_css(&cfg.theme, &cfg.accent, &cfg.custom_css)
}

fn hover_tint(p: Paint) -> Color {
    if p.light { Color::BLACK.alpha(0.055) } else { Color::WHITE.alpha(0.06) }
}

fn accent_hover(p: Paint) -> Color {
    if p.light { Color::BLACK.alpha(0.08) } else { Color::WHITE.alpha(0.08) }
}

fn kbd(p: Paint, label: &str, on_accent: bool) -> El {
    let ink = if on_accent { p.accent_fg } else { p.faint };
    let fill = if on_accent { p.accent_fg.alpha(0.15) } else { p.text.alpha(0.08) };
    el()
        .h(18.0)
        .px(5.0)
        .center()
        .radius(5.0)
        .fill(fill)
        .a11y_hidden()
        .child(text(label).font(ui_lh(10.5, 600.0, 12.0)).color(ink))
}

fn dot(_p: Paint, color: Color, size: f32) -> El {
    el().size(size, size).radius(size * 0.5).fill(color).a11y_hidden()
}

fn count_pill(p: Paint, count: usize) -> El {
    el()
        .h(17.0)
        .px(6.0)
        .center()
        .radius(99.0)
        .fill(p.text.alpha(0.08))
        .a11y_hidden()
        .child(text(count.to_string()).font(ui_lh(11.0, 600.0, 13.0)).color(p.muted))
}

// ------------------------------------------------------------------ root

pub fn view(s: &AppState, cx: &mut Cx<AppState>) -> El {
    cx.press_cursor(rune::Cursor::Pointer);
    cx.press_on_return();
    cx.press_on_space_release();
    let cfg = s.effective_config();
    let p = paint_for(cfg);
    let k = themes::kit_with_paint(&p);
    if s.page == Page::Themes {
        return theme_page(s, &p, &k, cx.window_width());
    }
    let mut layer: Vec<El> = Vec::new();
    let sidebar = sidebar(s, &p, &k, &mut layer);
    let main = match s.page {
        Page::Notes => notes_main(s, &p, &k),
        Page::Todos => todos_main(s, &p, &k, &mut layer),
        Page::Themes => unreachable!(),
    };
    if let Some(id) = s.confirm_delete {
        layer.push(confirm_delete_overlay(s, &p, &k, id));
    }
    let body = row()
        .key("app")
        .w_full()
        .h_full()
        .fill(p.bg)
        .child(sidebar)
        .child(el().key("sidebar-rule").w(1.0).h_full().fill(p.border).a11y_hidden())
        .child(main);
    rune_kit::root(body, layer)
}

// ------------------------------------------------------------------ sidebar

fn sidebar(s: &AppState, p: &Paint, k: &Kit, layer: &mut Vec<El>) -> El {
    let p = *p;
    let mode = if s.page == Page::Todos { 1 } else { 0 };
    let mode_control = SegmentedControl::new(&["Notes", "To-dos"], Some(mode))
        .key("mode-tabs")
        .label("Notes or to-dos")
        .icons(&[Some(&ICON_NOTES), Some(&ICON_TODOS)])
        .width(None)
        .on_pick(|s: &mut AppState, i, tx| s.set_mode(i, tx))
        .build(k);

    let placeholder = if s.page == Page::Todos { "Search to-dos" } else { "Search notes" };
    let search = TextInput::new(&s.search)
        .label(placeholder)
        .placeholder(placeholder)
        .leading_icon(&ICON_SEARCH)
        .trailing(kbd(p, "Ctrl K", false))
        .text_style(ui(13.5, 400.0))
        .height(36.0)
        .width(None)
        .on_edit(|s: &mut AppState| &mut s.search)
        .on_key_preview(|s: &mut AppState, ev, _| {
            if ev.key == Key::Escape && !s.search.text.is_empty() {
                s.search.replace_text("");
                true
            } else {
                false
            }
        })
        .build(k)
        .key("search-input");

    let new_btn = if s.page == Page::Todos {
        new_note_button(p, "new-note", "Add to-do", "Ctrl N", false)
    } else {
        new_note_button(p, "new-note", "New note", "Ctrl N", true)
    };

    let list_head = if s.page == Page::Todos {
        let todos = s.visible_todos();
        row()
            .key("list-head")
            .w_full()
            .pt(6.0)
            .pl(8.0)
            .pr(6.0)
            .items_center()
            .justify_between()
            .child(text("TO-DOS").font(ui_lh(11.0, 650.0, 14.0).tracking(1.0)).color(p.faint))
            .child(count_pill(p, todos.len()))
    } else {
        let notes = s.visible_notes();
        row()
            .key("list-head")
            .w_full()
            .pt(6.0)
            .pl(8.0)
            .pr(6.0)
            .items_center()
            .justify_between()
            .child(text("NOTES").font(ui_lh(11.0, 650.0, 14.0).tracking(1.0)).color(p.faint))
            .child(count_pill(p, notes.len()))
    };

    let list_el = if s.page == Page::Todos {
        sidebar_todos(s, p, k, layer)
    } else {
        sidebar_notes(s, p, k, layer)
    };

    let brand = row()
        .key("brand-row")
        .w_full()
        .h(32.0)
        .items_center()
        .justify_between()
        .pl(6.0)
        .pr(4.0)
        .child(
            row()
                .items_center()
                .gap(9.0)
                .child(
                    el()
                        .size(26.0, 26.0)
                        .radius(7.0)
                        .fill(p.accent)
                        .center()
                        .a11y_hidden()
                        .child(text("b").font(ui_lh(16.0, 800.0, 16.0)).color(p.accent_fg)),
                )
                .child(text("buarlski").font(ui_lh(16.0, 700.0, 20.0).tracking(-0.4)).color(p.text)),
        )
        .child(
            IconButton::new(&ICON_PALETTE)
                .variant(IconButtonVariant::GhostMuted)
                .size_px(32.0, 32.0)
                .label("Themes & fonts")
                .on_press(|s: &mut AppState, tx: &mut Tx| s.open_themes(tx))
                .build(k),
        );

    let foot = col()
        .w_full()
        .gap(8.0)
        .child(el().w_full().h(1.0).fill(p.border).a11y_hidden())
        .child(
            row()
                .key("side-foot")
                .w_full()
                .items_center()
                .justify_between()
                .pl(8.0)
                .pr(2.0)
                .child(
                    row()
                        .items_center()
                        .gap(7.0)
                        .child(dot(p, p.accent, 6.0))
                        .child(text("Stored on this PC").font(ui(12.0, 400.0)).color(p.muted)),
                )
                .child(
                    IconButton::new(&ICON_PALETTE)
                        .variant(IconButtonVariant::GhostMuted)
                        .size_px(30.0, 30.0)
                        .label("Themes & fonts")
                        .on_press(|s: &mut AppState, tx: &mut Tx| s.open_themes(tx))
                        .build(k),
                ),
        );

    col()
        .key("sidebar")
        .w(286.0)
        .h_full()
        .fill(p.panel)
        .px(12.0)
        .pt(14.0)
        .pb(10.0)
        .gap(10.0)
        .child(brand)
        .child(mode_control)
        .child(search)
        .child(new_btn)
        .child(list_head)
        .child(list_el)
        .child(foot)
}

fn new_note_button(p: Paint, key: &'static str, label: &str, shortcut: &str, creates_note: bool) -> El {
    let mut b = row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .w_full()
        .h(38.0)
        .px(11.0)
        .gap(8.0)
        .items_center()
        .radius(11.0)
        .fill(p.accent)
        .hover(accent_hover(p))
        .press(Color::BLACK.alpha(0.10))
        .motion(motion::SNAPPY);
    b = if creates_note {
        b.on_press(|s: &mut AppState, tx: &mut Tx| s.new_note(tx))
    } else {
        b.on_press(|_: &mut AppState, tx: &mut Tx| tx.focus("todo-input", true))
    };
    b
        .child(
            el()
                .key("plus-one")
                .h(22.0)
                .px(5.0)
                .center()
                .radius(6.0)
                .fill(p.accent_fg.alpha(0.15))
                .a11y_hidden()
                .child(text("+1").font(ui_lh(12.0, 800.0, 12.0).tracking(-0.3)).color(p.accent_fg)),
        )
        .child(text(label).font(ui_lh(14.0, 600.0, 18.0).tracking(-0.1)).color(p.accent_fg).grow(1.0))
        .child(kbd(p, shortcut, true))
}

fn sidebar_notes(s: &AppState, p: Paint, k: &Kit, layer: &mut Vec<El>) -> El {
    let cfg = s.effective_config();
    let notes = s.visible_notes();
    let mut list = col()
        .key("list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(1.0)
        .scroll(ScrollSpec::default());
    if notes.is_empty() {
        let msg = if s.query().is_empty() {
            "No notes yet. Create one to start writing."
        } else {
            "No notes match your search."
        };
        list = list.child(
            col()
                .key("empty-list")
                .w_full()
                .px(9.0)
                .py(18.0)
                .child(text(msg).font(ui_lh(13.0, 400.0, 20.0)).color(p.faint).wrap()),
        );
        return list;
    }
    for note in notes {
        let id = note.id;
        let selected = s.selected == Some(id);
        let title = model::desktop_title(note);
        let excerpt_raw = model::note_excerpt(note, 64);
        let excerpt = if excerpt_raw.is_empty() { "No text yet".to_owned() } else { excerpt_raw };
        let title_color = p.text;
        let snippet_color = if selected { p.text.mix(p.muted, 0.34) } else { p.muted };
        let base_fill = if selected { p.accent.alpha(0.17) } else { Color::TRANSPARENT };
        let hot_fill = if selected { p.accent.alpha(0.22) } else { p.accent.alpha(0.11) };
        let mut item = col()
            .key(format!("note-{id}"))
            .role("button")
            .label(title.clone())
            .focusable(true)
            .w_full()
            .gap(3.0)
            .px(10.0)
            .py(7.0)
            .radius(8.0)
            .fill(base_fill)
            .hover(hot_fill)
            .press(p.accent.alpha(0.24))
            .motion(motion::SNAPPY)
            .on_press(move |s: &mut AppState| s.select_note(id))
            .on_hover_change(move |s: &mut AppState, inside, _| {
                if inside {
                    s.preview = Some(Preview::Note(id));
                } else if s.preview == Some(Preview::Note(id)) {
                    s.preview = None;
                }
            });
        if selected {
            item = item.child(
                el()
                    .key("active-bar")
                    .pin(Some(0.0), Some(9.0), None, Some(9.0))
                    .w(3.0)
                    .radius(2.0)
                    .fill(p.accent)
                    .a11y_hidden(),
            );
        }
        item = item
            .child(
                text(title)
                    .key("title")
                    .w_full()
                    .truncate()
                    .font(ui_lh(13.5, if selected { 650.0 } else { 500.0 }, 19.0))
                    .color(title_color)
                    .a11y_hidden(),
            )
            .child(
                text(excerpt)
                    .key("snippet")
                    .w_full()
                    .truncate()
                    .font(ui_lh(12.0, 400.0, 17.0))
                    .color(snippet_color)
                    .a11y_hidden(),
            );
        let open = s.preview == Some(Preview::Note(id));
        let card = note_preview(note, &cfg, p);
        let trigger = HoverCard::new(format!("note-preview-{id}"))
            .trigger(item)
            .open(open)
            .placement(Placement::RightStart)
            .gutter(12.0)
            .width(360.0)
            .label("Note preview")
            .child(card)
            .build(k, layer);
        list = list.child(trigger);
    }
    list
}

fn sidebar_todos(s: &AppState, p: Paint, k: &Kit, layer: &mut Vec<El>) -> El {
    let cfg = s.effective_config();
    let todos = s.visible_todos();
    let mut list = col()
        .key("list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(1.0)
        .scroll(ScrollSpec::default());
    if todos.is_empty() {
        let msg = if s.query().is_empty() {
            "No to-dos yet. Add one above."
        } else {
            "No to-dos match your search."
        };
        list = list.child(
            col()
                .key("empty-list")
                .w_full()
                .px(9.0)
                .py(18.0)
                .child(text(msg).font(ui_lh(13.0, 400.0, 20.0)).color(p.faint).wrap()),
        );
        return list;
    }
    for todo in todos {
        let id = todo.id;
        let done = todo.done;
        let text_value = todo.text.clone();
        let item = row()
            .key(format!("side-todo-{id}"))
            .role("checkbox")
            .checked(done)
            .label(text_value.clone())
            .focusable(true)
            .w_full()
            .gap(8.0)
            .px(10.0)
            .py(7.0)
            .radius(8.0)
            .items_center()
            .fill(Color::TRANSPARENT)
            .hover(p.accent.alpha(0.11))
            .press(p.accent.alpha(0.18))
            .motion(motion::SNAPPY)
            .on_press(move |s: &mut AppState| s.set_todo_done(id, !done))
            .on_hover_change(move |s: &mut AppState, inside, _| {
                if inside {
                    s.preview = Some(Preview::SidebarTodo(id));
                } else if s.preview == Some(Preview::SidebarTodo(id)) {
                    s.preview = None;
                }
            })
            
            .child(check_visual(done, 16.0, p))
            .child({
                let mut label = text(text_value.clone())
                    .key("text")
                    .grow(1.0)
                    .min_w(0.0)
                    .truncate()
                    .font(ui_lh(13.0, if done { 400.0 } else { 500.0 }, 19.0))
                    .color(if done { p.muted } else { p.text });
                if done {
                    label = label.strike(0, text_value.len(), None);
                }
                label
            });
        let open = s.preview == Some(Preview::SidebarTodo(id));
        let card = todo_preview(todo, &cfg, p);
        let trigger = HoverCard::new(format!("todo-preview-{id}"))
            .trigger(item)
            .open(open)
            .placement(Placement::RightStart)
            .gutter(12.0)
            .width(360.0)
            .label("To-do preview")
            .child(card)
            .build(k, layer);
        list = list.child(trigger);
    }
    list
}

fn check_visual(done: bool, size: f32, p: Paint) -> El {
    el()
        .size(size, size)
        .radius(size * 0.31)
        .center()
        .fill(if done { p.accent } else { Color::TRANSPARENT })
        .border(1.5, if done { p.accent } else { p.text.alpha(0.32) })
        .a11y_hidden()
        .child(icon(&glyphs::CHECK, size * 0.68).color(if done { p.accent_fg } else { Color::TRANSPARENT }))
}

// ------------------------------------------------------------------ hover preview cards

fn preview_kicker(label: &str, p: Paint) -> El {
    text(label)
        .font(ui_lh(10.5, 700.0, 14.0).tracking(1.1))
        .color(p.faint)
}

fn note_preview(note: &Note, cfg: &Config, p: Paint) -> El {
    let title = model::desktop_title(note);
    let lines = model::note_preview_lines(note, 44, 9);
    let mut body = col().key("preview-body").w_full().gap(2.0);
    if lines.is_empty() {
        body = body.child(
            text("No text yet.")
                .font(note_style(cfg, 14.5, 400.0, 23.0).italic())
                .color(p.faint),
        );
    } else {
        for (i, line) in lines.into_iter().enumerate() {
            body = body.child(
                text(line)
                    .key(format!("preview-line-{i}"))
                    .w_full()
                    .wrap_anywhere()
                    .font(note_style(cfg, 14.5, 400.0, 22.8))
                    .color(p.text.mix(p.muted, 0.22)),
            );
        }
    }
    col()
        .key("note-preview-card")
        .w_full()
        .gap(7.0)
        .padding(10.0)
        .child(preview_kicker("Note", p))
        .child(
            text(title)
                .font(note_style(cfg, 19.0, 700.0, 24.0).tracking(-0.3))
                .color(p.text)
                .wrap_anywhere(),
        )
        .child(body)
}

fn todo_preview(todo: &Todo, cfg: &Config, p: Paint) -> El {
    let mut title = text(todo.text.clone())
        .font(note_style(cfg, 17.0, 700.0, 23.0).tracking(-0.2))
        .color(if todo.done { p.muted } else { p.text })
        .wrap_anywhere();
    if todo.done {
        title = title.strike(0, todo.text.len(), None);
    }
    col()
        .key("todo-preview-card")
        .w_full()
        .gap(7.0)
        .padding(10.0)
        .child(preview_kicker(if todo.done { "To-do · done" } else { "To-do" }, p))
        .child(title)
}

// ------------------------------------------------------------------ main: notes

fn status_indicator(s: &AppState, p: Paint) -> El {
    let (color, label) = if s.save_error {
        (Color::srgb(0xe5484d), s.status.as_str())
    } else if s.status.starts_with("Saving") {
        (p.accent, s.status.as_str())
    } else {
        (Color::srgb(0x5da777), s.status.as_str())
    };
    row()
        .key("status")
        .items_center()
        .gap(7.0)
        .pl(4.0)
        .child(dot(p, color, 6.0))
        .child(text(label).font(ui(12.5, 400.0)).color(if s.save_error { color } else { p.muted }))
}

fn notes_main(s: &AppState, p: &Paint, k: &Kit) -> El {
    let p = *p;
    let cfg = s.effective_config();
    let Some(note) = s.current_note() else {
        return empty_state(s, &p, k);
    };
    let notes_wp = cfg.notes_wallpaper.as_str();
    let words = model::word_count(&s.title.text) + model::word_count(&s.body.text);
    let topbar = row()
        .key("topbar")
        .w_full()
        .h(54.0)
        .pl(24.0)
        .pr(18.0)
        .items_center()
        .justify_between()
        .child(status_indicator(s, p))
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(text(format!("{words} words")).font(ui(12.5, 400.0)).color(p.faint))
                .child(
                    IconButton::new(&ICON_TRASH)
                        .variant(IconButtonVariant::GhostDanger)
                        .size_px(32.0, 32.0)
                        .label("Delete note")
                        .on_press(|s: &mut AppState| s.request_delete_note())
                        .build(k)
                        .key("delete-note"),
                ),
        );

    let css = themes::css_vars(&cfg.custom_css, &cfg.theme);
    let note_size = css.note_size.unwrap_or(cfg.note_size as f32).clamp(8.0, 64.0);
    let line = css.line.unwrap_or_else(|| themes::line_height(&cfg.spacing));
    let doc_width = css.doc_width.unwrap_or_else(|| themes::doc_width(&cfg.width));
    let title_style = note_style(cfg, 40.0, 750.0, 46.0).tracking(-1.1);
    let body_line = note_size * line;
    let body_style = note_style(cfg, note_size, 400.0, body_line);
    let title_input = text_input(&s.title, title_style)
        .key("note-title")
        .label("Note title")
        .placeholder("Untitled", p.faint.alpha(0.55))
        .single_line()
        .w_full()
        .color(p.text)
        .caret_color(p.accent)
        .on_edit(|s: &mut AppState| &mut s.title)
        .on_input_change(|s: &mut AppState, _| s.sync_note_title())
        .on_input_key(|_: &mut AppState, ev, tx| {
            if ev.key == Key::Enter && !ev.mods.shift {
                tx.focus("note-body", true);
                true
            } else {
                false
            }
        });
    let body_input = text_input(&s.body, body_style)
        .key("note-body")
        .label("Note body")
        .placeholder("Start writing…", p.faint.alpha(0.75))
        .return_inserts_newline(true)
        .w_full()
        .min_h(420.0)
        .color(p.text)
        .caret_color(p.accent)
        .on_edit(|s: &mut AppState| &mut s.body)
        .on_input_change(|s: &mut AppState, _| s.sync_note_body());

    let inner = col()
        .key("doc-inner")
        .w_full()
        .max_w((doc_width - 104.0).max(0.0))
        .self_center()
        .gap(14.0)
        .pt(30.0)
        .child(title_input)
        .child(body_input);

    let doc = col()
        .key(format!("doc-{}", note.id))
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .px(52.0)
        .pb(120.0)
        .child(inner);

    let doc_area = el()
        .key("doc-area")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(p.bg)
        .clip_rounded(0.0)
        .child(wallpaper_layer(notes_wp, p))
        .child(doc);

    let _ = note;
    col()
        .key("editor")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .fill(p.bg)
        .child(topbar)
        .child(doc_area)
}

fn empty_state(s: &AppState, p: &Paint, _k: &Kit) -> El {
    let p = *p;
    let notes_wp = s.effective_config().notes_wallpaper.as_str();
    let new_btn = accent_button("empty-new", "Create your first note", true, "empty-new", p, 40.0, |s, tx| s.new_note(tx));
    let content = col()
        .key("empty")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .center()
        .px(24.0)
        .child(
            col()
                .key("empty-inner")
                .max_w(470.0)
                .items_center()
                .child(if s.save_error {
                    status_indicator(s, p)
                } else {
                    el().h(0.0)
                })
                .child(
                    el()
                        .size(62.0, 62.0)
                        .radius(18.0)
                        .fill(p.accent)
                        .center()
                        .a11y_hidden()
                        .child(text("b").font(ui_lh(38.0, 800.0, 42.0)).color(p.accent_fg)),
                )
                .child(
                    col()
                        .items_center()
                        .pt(24.0)
                        .pb(12.0)
                        .child(text("A quieter place").font(ui_lh(34.0, 750.0, 38.0).tracking(-1.0)).color(p.text))
                        .child(text("for your thoughts.").font(ui_lh(34.0, 750.0, 38.0).tracking(-1.0)).color(p.text)),
                )
                .child(
                    col()
                        .items_center()
                        .gap(3.0)
                        .child(text("Simple notes that stay").font(ui_lh(15.5, 400.0, 24.0)).color(p.muted))
                        .child(text("on your computer.").font(ui_lh(15.5, 400.0, 24.0)).color(p.muted)),
                )
                .child(el().h(26.0))
                .child(new_btn)
                .child(el().h(30.0))
                .child(hints_row(p)),
        );
    el()
        .key("empty-area")
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .fill(p.bg)
        .clip_rounded(0.0)
        .child(wallpaper_layer(notes_wp, p))
        .child(content)
}

fn hints_row(p: Paint) -> El {
    row()
        .items_center()
        .gap(18.0)
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(kbd(p, "Ctrl N", false))
                .child(text("new note").font(ui(12.5, 400.0)).color(p.faint)),
        )
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(kbd(p, "Ctrl K", false))
                .child(text("search").font(ui(12.5, 400.0)).color(p.faint)),
        )
        .child(
            row()
                .items_center()
                .gap(6.0)
                .child(kbd(p, "Ctrl S", false))
                .child(text("save now").font(ui(12.5, 400.0)).color(p.faint)),
        )
}

fn accent_button<F>(
    key: &'static str,
    label: &str,
    show_plus: bool,
    label_key: &'static str,
    p: Paint,
    height: f32,
    on_press: F,
) -> El
where
    F: Fn(&mut AppState, &mut Tx) + 'static,
{
    let mut b = row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .h(height)
        .px(if height > 38.0 { 16.0 } else { 14.0 })
        .gap(8.0)
        .items_center()
        .radius(if height > 38.0 { 12.0 } else { 11.0 })
        .fill(p.accent)
        .hover(accent_hover(p))
        .press(Color::BLACK.alpha(0.10))
        .motion(motion::SNAPPY)
        .on_press(on_press);
    if show_plus {
        b = b.child(
            el()
                .key("plus-one")
                .h(22.0)
                .px(5.0)
                .center()
                .radius(6.0)
                .fill(p.accent_fg.alpha(0.15))
                .child(text("+1").font(ui_lh(12.0, 800.0, 12.0)).color(p.accent_fg)),
        );
    }
    b.child(text(label).key(label_key).font(ui_lh(14.0, 600.0, 18.0)).color(p.accent_fg))
}

// ------------------------------------------------------------------ main: to-dos

fn todos_main(s: &AppState, p: &Paint, k: &Kit, layer: &mut Vec<El>) -> El {
    let p = *p;
    let cfg = s.effective_config();
    let doc_width = themes::css_vars(&cfg.custom_css, &cfg.theme)
        .doc_width
        .unwrap_or_else(|| themes::doc_width(&cfg.width));
    let visible = s.visible_todos();
    let done_total = s.data.todos.iter().filter(|t| t.done).count();
    let left_total = s.data.todos.len() - done_total;
    let total = s.data.todos.len();
    let frac = if total == 0 { 0.0 } else { done_total as f32 / total as f32 };
    let summary = if total == 0 {
        "Nothing on your list yet.".to_owned()
    } else if left_total == 0 {
        format!("All done — {done_total} completed.")
    } else {
        format!("{left_total} left · {done_total} done")
    };
    let heading_style = note_style(cfg, 32.0, 750.0, 37.0).tracking(-0.9);
    let sub_style = note_style(cfg, 14.0, 400.0, 21.0);
    let clear_disabled = done_total == 0;

    let head = row()
        .key("todos-head")
        .w_full()
        .items_end()
        .justify_between()
        .gap(16.0)
        .child(
            col()
                .items_start()
                .gap(4.0)
                .child(text("To-dos").font(heading_style).color(p.text))
                .child(text(summary).font(sub_style).color(p.muted)),
        )
        .child({
            let mut right = row().items_center().gap(12.0);
            if s.save_error {
                right = right.child(status_indicator(s, p));
            }
            right.child(clear_button(p, clear_disabled).key("clear-done"))
        });

    let input_style = note_style(cfg, 15.5, 400.0, 22.0);
    let todo_input = text_input(&s.todo_draft, input_style)
        .key("todo-input")
        .label("New to-do")
        .placeholder("Add a to-do and press Enter", p.faint)
        .single_line()
        .grow(1.0)
        .min_w(0.0)
        .color(p.text)
        .caret_color(p.accent)
        .on_edit(|s: &mut AppState| &mut s.todo_draft)
        .on_submit(|s: &mut AppState, tx| s.add_todo(tx));
    let form = row()
        .key("todo-form")
        .w_full()
        .gap(8.0)
        .pb(16.0)
        .child(
            row()
                .key("todo-input-shell")
                .grow(1.0)
                .min_w(0.0)
                .h(42.0)
                .px(14.0)
                .items_center()
                .radius(11.0)
                .fill(p.bg_soft)
                .border(1.0, p.border)
                .child(todo_input),
        )
        .child(accent_button("add-todo", "Add", false, "add-label", p, 42.0, |s, tx| s.add_todo(tx)));

    let progress = Progress::new(Some(frac))
        .color(p.accent)
        .track_color(p.text.alpha(0.08))
        .height(5.0)
        .build(k)
        .key("todo-progress");

    let open: Vec<&Todo> = visible.iter().copied().filter(|t| !t.done).collect();
    let done: Vec<&Todo> = visible.iter().copied().filter(|t| t.done).collect();
    let mut list = col()
        .key("todos")
        .w_full()
        .gap(7.0)
        .pt(18.0);
    if visible.is_empty() {
        let msg = if s.query().is_empty() {
            "Nothing here yet. Type above and press Enter to add your first to-do."
        } else {
            "No to-dos match your search."
        };
        list = list.child(
            text(msg)
                .key("todo-empty")
                .w_full()
                .py(28.0)
                .font(note_style(cfg, 14.5, 400.0, 21.0))
                .color(p.faint)
                .align(rune::Align::Center),
        );
    } else {
        for todo in open.into_iter().chain(done.into_iter()) {
            let id = todo.id;
            let open_preview = s.preview == Some(Preview::Todo(id));
            let card = todo_preview(todo, cfg, p);
            let trigger = HoverCard::new(format!("todo-preview-row-{id}"))
                .trigger(todo_row(todo, cfg, p, k))
                .open(open_preview)
                .placement(Placement::RightStart)
                .gutter(12.0)
                .width(360.0)
                .label("To-do preview")
                .child(card)
                .build(k, layer);
            list = list.child(trigger);
        }
    }
    let _ = total;

    let inner = col()
        .key("todos-inner")
        .w_full()
        .max_w((doc_width - 104.0).max(0.0))
        .self_center()
        .pt(34.0)
        .child(head)
        .child(form)
        .child(progress)
        .child(list);
    let scroll = col()
        .key("todos-scroll")
        .w_full()
        .h_full()
        .scroll(ScrollSpec::default())
        .px(52.0)
        .pb(120.0)
        .child(inner);

    el()
        .key("todos-view")
        .w_full()
        .h_full()
        .grow(1.0)
        .min_h(0.0)
        .fill(p.bg)
        .clip_rounded(0.0)
        .child(wallpaper_layer(&cfg.todos_wallpaper, p))
        .child(scroll)
}

fn clear_button(p: Paint, disabled: bool) -> El {
    let ink = if disabled { p.faint.alpha(0.55) } else { p.muted };
    let mut b = el()
        .role("button")
        .label("Clear completed")
        .focusable(!disabled)
        .h(36.0)
        .px(14.0)
        .center()
        .radius(9.0)
        .fill(Color::TRANSPARENT)
        .motion(motion::SNAPPY)
        .child(text("Clear completed").font(ui_lh(13.5, 600.0, 18.0)).color(ink).a11y_hidden());
    if disabled {
        b = b.disabled(true);
    } else {
        b = b.hover(hover_tint(p)).press(p.text.alpha(0.10)).on_press(|s: &mut AppState| s.clear_done_todos());
    }
    b
}

fn todo_row(todo: &Todo, cfg: &Config, p: Paint, k: &Kit) -> El {
    let id = todo.id;
    let done = todo.done;
    let check = Checkbox::new(done)
        .hide_label()
        .label(todo.text.clone())
        .on_toggle(move |s: &mut AppState| s.set_todo_done(id, !done))
        .build(k)
        .key(format!("todo-check-{id}"));
    let mut label = text(todo.text.clone())
        .key("todo-text")
        .w_full()
        .wrap_anywhere()
        .font(note_style(cfg, 16.0, 400.0, 23.2))
        .color(if done { p.muted } else { p.text });
    if done {
        label = label.strike(0, todo.text.len(), None);
    }
    let text_wrap = el()
        .key(format!("todo-text-wrap-{id}"))
        .grow(1.0)
        .min_w(0.0)
        .on_press(move |s: &mut AppState| s.set_todo_done(id, !done))
        .child(label);
    row()
        .key(format!("todo-row-{id}"))
        .w_full()
        .items_center()
        .gap(11.0)
        .py(10.0)
        .pl(13.0)
        .pr(9.0)
        .radius(12.0)
        .fill(p.bg_soft)
        .border(1.0, p.border)
        .on_hover_change(move |s: &mut AppState, inside, _| {
            if inside {
                s.preview = Some(Preview::Todo(id));
            } else if s.preview == Some(Preview::Todo(id)) {
                s.preview = None;
            }
        })
        .child(check)
        .child(text_wrap)
        .child(
            IconButton::new(&ICON_TRASH)
                .variant(IconButtonVariant::GhostDanger)
                .size_px(30.0, 30.0)
                .label("Delete to-do")
                .on_press(move |s: &mut AppState| s.delete_todo(id))
                .build(k)
                .key(format!("todo-delete-{id}")),
        )
}

// ------------------------------------------------------------------ wallpapers

fn wallpaper_layer(wp: &str, p: Paint) -> El {
    let mut layer = el()
        .key("wallpaper")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .a11y_hidden();
    match wp {
        "dots" => {
            let color = p.text.alpha(0.11);
            layer = layer.child(
                canvas_with(move |[w, h], _| {
                    let mut shape = rune::Shape::new();
                    let mut y = 14.0;
                    while y < h {
                        let mut x = 4.0;
                        while x < w {
                            shape = shape.rect([x, y, 2.0, 2.0], color);
                            x += 22.0;
                        }
                        y += 22.0;
                    }
                    shape
                })
                .w_full()
                .h_full(),
            );
        }
        "grid" => {
            let color = p.text.alpha(0.07);
            layer = layer.child(
                canvas_with(move |[w, h], _| {
                    let mut shape = rune::Shape::new();
                    let mut x = 0.0;
                    while x < w {
                        shape = shape.rect([x, 0.0, 1.0, h], color);
                        x += 36.0;
                    }
                    let mut y = 0.0;
                    while y < h {
                        shape = shape.rect([0.0, y, w, 1.0], color);
                        y += 36.0;
                    }
                    shape
                })
                .w_full()
                .h_full(),
            );
        }
        "lines" => {
            let color = p.text.alpha(0.08);
            layer = layer.child(
                canvas_with(move |[w, h], _| {
                    let mut shape = rune::Shape::new();
                    let mut y = 33.0;
                    while y < h {
                        shape = shape.rect([0.0, y, w, 1.0], color);
                        y += 34.0;
                    }
                    shape
                })
                .w_full()
                .h_full(),
            );
        }
        "glow" => {
            let top = el()
                .pin(None, Some(-170.0), Some(-170.0), None)
                .size(560.0, 560.0)
                .radial_gradient(
                    [0.5, 0.5],
                    280.0,
                    [(0.0, p.accent.alpha(0.22)), (0.72, p.accent.alpha(0.0)), (1.0, p.accent.alpha(0.0))],
                );
            let bottom = el()
                .pin(Some(-150.0), None, None, Some(-150.0))
                .size(470.0, 470.0)
                .radial_gradient(
                    [0.5, 0.5],
                    235.0,
                    [(0.0, p.accent.alpha(0.14)), (0.72, p.accent.alpha(0.0)), (1.0, p.accent.alpha(0.0))],
                );
            layer = layer.child(top).child(bottom);
        }
        _ => {}
    }
    layer
}

// ------------------------------------------------------------------ theme page

fn theme_page(s: &AppState, p: &Paint, k: &Kit, window_width: f32) -> El {
    let p = *p;
    let cfg = s.effective_config();
    let active = themes::theme(&cfg.theme);
    let compact = window_width <= 760.0;
    let pad = (window_width * 0.04).clamp(20.0, 48.0);
    let side_pad = if compact { 16.0 } else { pad };

    let badge = el()
        .key("theme-badge")
        .size(if compact { 38.0 } else { 44.0 }, if compact { 38.0 } else { 44.0 })
        .radius(if compact { 11.0 } else { 13.0 })
        .fill(p.accent.alpha(0.17))
        .center()
        .a11y_hidden()
        .child(icon(&ICON_PALETTE, 22.0).color(p.accent));
    let mut title = col().gap(3.0).child(
        text("Themes & fonts")
            .key("theme-page-title")
            .font(ui_lh(if compact { 18.0 } else { 21.0 }, 700.0, if compact { 23.0 } else { 26.0 }).tracking(-0.5))
            .color(p.text),
    );
    if !compact {
        title = title.child(
            text("Pick a palette, accent and note font. Changes preview live on the whole app.")
                .key("theme-page-subtitle")
                .font(ui_lh(13.0, 400.0, 18.0))
                .color(p.muted),
        );
    }
    let active_label = format!("{} · {}", active.name, if active.light { "light" } else { "dark" });
    let mut actions = row().items_center().gap(10.0);
    if !compact {
        actions = actions.child(
            row()
                .key("theme-now")
                .items_center()
                .gap(7.0)
                .h(28.0)
                .px(11.0)
                .radius(99.0)
                .fill(p.text.alpha(0.06))
                .child(dot(p, p.accent, 7.0))
                .child(
                    text(active_label)
                        .font(ui_lh(12.5, 550.0, 17.0))
                        .color(p.muted)
                        .max_w(184.0)
                        .truncate(),
                ),
        );
    }
    actions = actions.child(
        IconButton::new(&ICON_CLOSE)
            .variant(IconButtonVariant::GhostMuted)
            .size_px(32.0, 32.0)
            .label("Close theme page")
            .on_press(|s: &mut AppState| s.close_themes())
            .build(k)
            .key("theme-close"),
    );
    let header = row()
        .key("theme-header")
        .w_full()
        .px(side_pad)
        .pt(if compact { 14.0 } else { 20.0 })
        .pb(if compact { 12.0 } else { 18.0 })
        .gap(if compact { 10.0 } else { 18.0 })
        .items_center()
        .justify_between()
        .fill(p.bg_soft.mix(p.bg, 0.28))
        .border_sides([0.0, 0.0, 1.0, 0.0], p.border)
        .child(
            row()
                .min_w(0.0)
                .items_center()
                .gap(14.0)
                .child(badge)
                .child(title),
        )
        .child(actions);

    let mut layer: Vec<El> = Vec::new();
    let body_inner = col()
        .key("theme-inner")
        .w_full()
        .max_w(1080.0)
        .self_center()
        .gap(if compact { 28.0 } else { 38.0 })
        .child(themes_section(s, &p, k, compact))
        .child(accent_section(s, &p, k, &mut layer))
        .child(fonts_section(s, &p, compact))
        .child(wallpaper_section(s, &p, compact))
        .child(reading_section(s, &p, k, compact));

    let body = col()
        .key("theme-body")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .px(side_pad)
        .pt(if compact { 20.0 } else { 30.0 })
        .pb(if compact { 36.0 } else { 52.0 })
        .child(body_inner);

    let mut footer = row()
        .key("theme-footer")
        .w_full()
        .items_center()
        .gap(8.0)
        .px(if compact { 14.0 } else { pad })
        .py(if compact { 11.0 } else { 13.0 })
        .fill(p.bg_soft.mix(p.panel, 0.45))
        .border_sides([1.0, 0.0, 0.0, 0.0], p.border)
        .child(ghost_button(p, "Reset to defaults", "theme-reset", |s: &mut AppState| {
            s.reset_appearance()
        }))
        .child(el().grow(1.0));
    if s.theme_save_error {
        footer = footer.child(
            text("Could not save your customization. Try again.")
                .key("theme-foot-note")
                .font(ui_lh(12.0, 550.0, 17.0))
                .color(Color::srgb(0xe5484d))
                .pr(6.0),
        );
    } else if !compact {
        footer = footer.child(
            text("Live preview — save to keep it")
                .key("theme-foot-note")
                .font(ui_lh(12.0, 400.0, 17.0))
                .color(p.faint)
                .pr(6.0),
        );
    }
    footer = footer
        .child(ghost_button(p, "Cancel", "theme-cancel", |s: &mut AppState| s.close_themes()))
        .child(primary_save_button(p));

    let page = col()
        .key("theme-page")
        .w_full()
        .h_full()
        .fill(p.bg)
        .child(header)
        .child(body)
        .child(footer);
    rune_kit::root(page, layer)
}

fn session_section(
    key: &'static str,
    title: &str,
    desc: &str,
    p: Paint,
    content: El,
    trailing: Option<El>,
) -> El {
    let head = if let Some(t) = trailing {
        row()
            .w_full()
            .items_end()
            .justify_between()
            .gap(20.0)
            .child(section_heading(title, desc, p).grow(1.0))
            .child(t)
    } else {
        section_heading(title, desc, p)
    };
    col().key(key).w_full().gap(15.0).child(head).child(content)
}

fn section_heading(title: &str, desc: &str, p: Paint) -> El {
    col()
        .gap(4.0)
        .child(
            text(title)
                .font(ui_lh(17.0, 700.0, 22.0).tracking(-0.34))
                .color(p.text),
        )
        .child(
            text(desc)
                .font(ui_lh(13.0, 400.0, 20.0))
                .color(p.muted)
                .wrap(),
        )
}

fn themes_section(s: &AppState, p: &Paint, k: &Kit, compact: bool) -> El {
    let p = *p;
    let filter_chips = row()
        .role("group")
        .label("Sort themes by light or dark mode")
        .items_center()
        .gap(6.0)
        .child(filter_chip("All", s.theme_filter == ThemeFilter::All, p))
        .child(filter_chip("Light", s.theme_filter == ThemeFilter::Light, p))
        .child(filter_chip("Dark", s.theme_filter == ThemeFilter::Dark, p));

    let show_light = s.theme_filter != ThemeFilter::Dark;
    let show_dark = s.theme_filter != ThemeFilter::Light;
    let columns = if compact {
        let mut col_el = col().key("theme-columns").w_full().gap(14.0).items_start();
        if show_light {
            col_el = col_el.child(theme_group(s, p, k, true, compact).w_full());
        }
        if show_dark {
            col_el = col_el.child(theme_group(s, p, k, false, compact).w_full());
        }
        col_el
    } else {
        let mut row_el = row().key("theme-columns").w_full().gap(18.0).items_start();
        if show_light {
            row_el = row_el.child(theme_group(s, p, k, true, compact).grow(1.0).min_w(0.0));
        }
        if show_dark {
            row_el = row_el.child(theme_group(s, p, k, false, compact).grow(1.0).min_w(0.0));
        }
        row_el
    };

    let desc = "Choose a mood. Every theme works with any accent colour; picking one starts with its signature accent.";
    if compact {
        col()
            .key("themes-section")
            .w_full()
            .gap(15.0)
            .child(section_heading("Themes", desc, p))
            .child(filter_chips)
            .child(columns)
    } else {
        session_section("themes-section", "Themes", desc, p, columns, Some(filter_chips))
    }
}

fn filter_chip(label: &str, selected: bool, p: Paint) -> El {
    let filter = match label {
        "Light" => ThemeFilter::Light,
        "Dark" => ThemeFilter::Dark,
        _ => ThemeFilter::All,
    };
    let fill = if selected { p.accent.alpha(0.13) } else { Color::TRANSPARENT };
    let mut c = el()
        .key(format!("filter-{}", label.to_ascii_lowercase()))
        .role("button")
        .label(label)
        .checked(selected)
        .focusable(true)
        .h(30.0)
        .px(11.0)
        .center()
        .radius(9.0)
        .fill(fill)
        .border(1.0, if selected { p.accent } else { p.border })
        .hover_border(p.border.mix(p.text, 0.28))
        .press_scale(0.98)
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut AppState| s.set_theme_filter(filter))
        .child(
            text(label)
                .font(ui_lh(12.5, 600.0, 16.0))
                .color(if selected { p.text } else { p.muted }),
        );
    if selected {
        c = c.outline(2.0, 2.0, p.accent.alpha(0.24));
    }
    c
}

fn theme_group(s: &AppState, p: Paint, k: &Kit, light: bool, compact: bool) -> El {
    let list: Vec<&ThemeDef> = themes::THEMES.iter().filter(|t| t.light == light).collect();
    let cfg = s.effective_config();
    let group_label = row()
        .items_center()
        .gap(8.0)
        .mt(8.0)
        .mb(9.0)
        .mx(2.0)
        .child(if light {
            el().size(8.0, 8.0).radius(4.0).border(2.0, p.muted).a11y_hidden()
        } else {
            dot(p, p.accent, 8.0)
        })
        .child(
            text(if light { "LIGHT THEMES" } else { "DARK THEMES" })
                .font(ui_lh(11.5, 650.0, 16.0).tracking(1.0))
                .color(p.faint),
        );
    let mut grid = col()
        .key("theme-grid")
        .role("group")
        .label(if light { "Light themes" } else { "Dark themes" })
        .w_full()
        .auto_fill_columns(if compact { 144.0 } else { 172.0 })
        .gap(if compact { 10.0 } else { 12.0 });
    for t in list {
        let selected = t.id == cfg.theme;
        grid = grid.child(theme_card(t, selected, p, k));
    }
    col()
        .key(if light { "theme-col-light" } else { "theme-col-dark" })
        .min_w(0.0)
        .child(group_label)
        .child(grid)
}

fn theme_card(t: &ThemeDef, selected: bool, p: Paint, _k: &Kit) -> El {
    let tbg = themes::parse_hex(t.bg).unwrap_or(p.bg);
    let tpanel = themes::parse_hex(t.panel).unwrap_or(p.panel);
    let ttext = themes::parse_hex(t.text).unwrap_or(p.text);
    let tmuted = themes::parse_hex(t.muted).unwrap_or(p.muted);
    let tborder = themes::parse_hex(t.border).unwrap_or(p.border);
    let taccent = themes::parse_hex(t.accent).unwrap_or(p.accent);

    let nav_line = |width: f32| el().w_frac(width).h(4.0).radius(2.0).fill(tmuted.alpha(0.55)).a11y_hidden();
    let side = col()
        .w_frac(0.34)
        .h_full()
        .px(7.0)
        .py(9.0)
        .gap(6.0)
        .fill(tpanel)
        .border_sides([0.0, 1.0, 0.0, 0.0], tborder)
        .child(el().size(13.0, 13.0).radius(4.0).fill(taccent).a11y_hidden())
        .child(nav_line(0.70))
        .child(nav_line(0.55))
        .child(el().grow(1.0))
        .child(el().w_full().h(11.0).radius(4.0).fill(taccent.alpha(0.92)).a11y_hidden());
    let dotrow = row()
        .gap(4.0)
        .child(dot(p, taccent, 5.0))
        .child(dot(p, tmuted.alpha(0.5), 5.0))
        .child(dot(p, tmuted.alpha(0.5), 5.0));
    let main = col()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .px(9.0)
        .pt(9.0)
        .pb(10.0)
        .gap(6.0)
        .fill(tbg)
        .child(dotrow)
        .child(el().w_frac(0.64).h(7.0).radius(4.0).fill(ttext.alpha(0.86)).a11y_hidden())
        .child(nav_line(0.90))
        .child(nav_line(0.75))
        .child(nav_line(0.60));
    let preview = row()
        .w_full()
        .h(86.0)
        .radius(9.0)
        .fill(tbg)
        .border(1.0, tborder)
        .clip_rounded(8.0)
        .group_scale(1.015)
        .child(side)
        .child(main);

    let id = t.id.to_owned();
    let mut card = col()
        .key(format!("theme-{}", t.id))
        .role("button")
        .label(format!("{} theme", t.name))
        .checked(selected)
        .focusable(true)
        .hover_group()
        .hover_scale(1.008)
        .min_w(0.0)
        .gap(9.0)
        .px(8.0)
        .pt(8.0)
        .pb(9.0)
        .radius(14.0)
        .fill(p.bg_soft)
        .border(1.0, if selected { p.accent } else { p.border })
        .motion(motion::SNAPPY)
        .on_press(move |s: &mut AppState| s.set_theme(&id))
        .child(preview)
        .child(
            row()
                .w_full()
                .items_baseline()
                .justify_between()
                .gap(8.0)
                .px(3.0)
                .pb(1.0)
                .child(
                    text(t.name)
                        .grow(1.0)
                        .min_w(0.0)
                        .truncate()
                        .font(ui_lh(13.0, 650.0, 17.0).tracking(-0.13))
                        .color(p.text),
                )
                .child(
                    text(if t.light { "LIGHT" } else { "DARK" })
                        .font(ui_lh(10.0, 650.0, 13.0).tracking(0.6))
                        .color(p.faint)
                        .a11y_hidden(),
                ),
        );
    if selected {
        card = card.outline(2.0, 2.0, p.accent.alpha(0.34)).child(
            el()
                .key("theme-check")
                .pin(None, Some(4.0), Some(4.0), None)
                .size(22.0, 22.0)
                .radius(11.0)
                .fill(p.accent)
                .center()
                .shadow(2.0, 6.0, Color::BLACK.alpha(0.30))
                .a11y_hidden()
                .child(icon(&glyphs::CHECK, 12.0).color(p.accent_fg)),
        );
    } else {
        card = card.hover_border(p.border.mix(p.text, 0.26));
    }
    card
}

fn accent_section(s: &AppState, p: &Paint, k: &Kit, layer: &mut Vec<El>) -> El {
    let p = *p;
    let cfg = s.effective_config();
    let current = cfg.accent.to_ascii_lowercase();
    let dot_matches = themes::ACCENTS.iter().any(|(hex, _)| *hex == current);
    let mut row_el = row()
        .key("accents")
        .items_center()
        .gap(12.0)
        .px(2.0)
        .py(3.0)
        .flex_wrap();
    for (hex, name) in themes::ACCENTS {
        let selected = current == hex;
        let color = themes::parse_hex(hex).unwrap_or(p.accent);
        let mut sw = el()
            .key(format!("accent-{hex}"))
            .role("radio")
            .checked(selected)
            .label(name)
            .focusable(true)
            .size(26.0, 26.0)
            .radius(13.0)
            .fill(color)
            .outline(1.0, 1.0, p.text.alpha(0.22))
            .hover_scale(1.14)
            .press_scale(0.96)
            .motion(motion::SNAPPY)
            .on_press(move |s: &mut AppState| s.set_accent(hex));
        if selected {
            sw = sw.outline(2.0, 3.0, p.text);
        }
        row_el = row_el.child(sw);
    }

    let pick_color = themes::parse_hex(&current).unwrap_or(p.accent);
    let mut pick = el()
        .key("accent-custom")
        .role("button")
        .label("Custom accent colour")
        .checked(!dot_matches)
        .focusable(true)
        .ml(4.0)
        .size(31.0, 31.0)
        .radius(15.5)
        .center()
        .fill(Color::TRANSPARENT)
        .border(1.0, p.text.alpha(0.35))
        .hover_scale(1.08)
        .motion(motion::SNAPPY)
        .on_press(|s: &mut AppState| s.toggle_accent_picker())
        .child(el().size(25.0, 25.0).radius(12.5).fill(pick_color).a11y_hidden());
    if !dot_matches {
        pick = pick.border(2.0, p.accent);
    } else {
        pick = pick.border_dash(3.0, 2.5);
    }

    let hsv = if s.accent_picker_open {
        s.accent_hsv
    } else {
        Hsv::from_hex(&cfg.accent).unwrap_or(Hsv::new(0.0, 0.0, 0.0))
    };
    let picker = Popover::new("accent-picker")
        .trigger(pick)
        .open(s.accent_picker_open)
        .label("Custom accent colour")
        .padding(12.0)
        .on_close(|s: &mut AppState| s.close_accent_picker())
        .on_key(|s: &mut AppState, ev, _| {
            if ev.key == Key::Escape {
                if s.accent_picker_open {
                    s.close_accent_picker();
                } else {
                    s.close_themes();
                }
                true
            } else {
                false
            }
        })
        .child(
            ColorPicker::new(hsv)
                .label("Accent colour")
                .size(240.0, 150.0)
                .on_change(|s: &mut AppState, hsv, _| s.set_accent_hsv(hsv))
                .hex_field(&s.accent_hex, |s: &mut AppState| &mut s.accent_hex)
                .build(k),
        )
        .build(k, layer);
    row_el = row_el.child(picker);

    session_section(
        "accent-section",
        "Accent colour",
        "Used for buttons, checkboxes, highlights and focus rings.",
        p,
        row_el,
        None,
    )
}

fn fonts_section(s: &AppState, p: &Paint, compact: bool) -> El {
    let p = *p;
    let current = s.effective_config().font.as_str();
    let mut grid = col()
        .key("fonts-grid")
        .role("group")
        .label("Note font")
        .w_full();
    grid = if compact {
        grid.gap(12.0)
    } else {
        grid.auto_fill_columns(238.0).gap(12.0)
    };
    for f in themes::FONTS {
        let selected = f.id == current;
        let preview_line = (f.preview_size * 1.4).round();
        let mut card = col()
            .key(format!("font-{}", f.id))
            .role("button")
            .label(format!("{} font", f.name))
            .checked(selected)
            .focusable(true)
            .hover_group()
            .hover_scale(1.008)
            .min_w(0.0)
            .gap(10.0)
            .px(15.0)
            .pt(14.0)
            .pb(12.0)
            .radius(14.0)
            .fill(if selected { p.bg_soft.mix(p.accent, 0.09) } else { p.bg_soft })
            .border(1.0, if selected { p.accent } else { p.border })
            .motion(motion::SNAPPY)
            .child(
                text(f.sample)
                    .font(TextStyle::new(f.preview_size, 400.0).family(f.family).lh(preview_line))
                    .color(p.text)
                    .w_full()
                    .min_h(30.0)
                    .truncate(),
            )
            .child(
                col()
                    .w_full()
                    .gap(3.0)
                    .child(
                        row()
                            .w_full()
                            .items_center()
                            .justify_between()
                            .gap(8.0)
                            .child(
                                text(f.name)
                                    .grow(1.0)
                                    .min_w(0.0)
                                    .truncate()
                                    .font(ui_lh(13.0, 650.0, 17.0).tracking(-0.13))
                                    .color(p.text),
                            )
                            .child(
                                el()
                                    .h(17.0)
                                    .px(7.0)
                                    .center()
                                    .radius(99.0)
                                    .fill(if selected { p.accent.alpha(0.20) } else { p.text.alpha(0.07) })
                                    .a11y_hidden()
                                    .child(
                                        text(f.badge.to_uppercase())
                                            .font(ui_lh(9.5, 650.0, 12.0).tracking(0.66))
                                            .color(if selected { p.text } else { p.faint }),
                                    ),
                            ),
                    )
                    .child(
                        text(f.note)
                            .font(ui_lh(11.5, 400.0, 16.0))
                            .color(p.muted)
                            .w_full()
                            .truncate(),
                    ),
            );
        let id = f.id.to_owned();
        card = card.on_press(move |s: &mut AppState| s.set_font(&id));
        if selected {
            card = card.outline(2.0, 2.0, p.accent.alpha(0.32));
        } else {
            card = card.hover_border(p.border.mix(p.text, 0.26));
        }
        grid = grid.child(card);
    }
    session_section(
        "fonts-section",
        "Note font",
        "Used for note titles, body text and the To-dos page. The bundled fonts are embedded in the app, so they work offline in the web and desktop versions.",
        p,
        grid,
        None,
    )
}

fn wallpaper_section(s: &AppState, p: &Paint, compact: bool) -> El {
    let p = *p;
    let cfg = s.effective_config();
    let notes = wallpaper_field("Notes wallpaper", &cfg.notes_wallpaper, true, p);
    let todos = wallpaper_field("To-dos wallpaper", &cfg.todos_wallpaper, false, p);
    let grid = if compact {
        col()
            .key("wallpapers")
            .w_full()
            .gap(18.0)
            .items_start()
            .child(notes.w_full())
            .child(todos.w_full())
    } else {
        row()
            .key("wallpapers")
            .w_full()
            .gap(22.0)
            .items_start()
            .child(notes.grow(1.0).min_w(0.0))
            .child(todos.grow(1.0).min_w(0.0))
    };
    session_section(
        "wallpaper-section",
        "Wallpaper",
        "Pick a subtle background for the Notes editor and the To-dos page. Each pattern follows the active theme and accent.",
        p,
        grid,
        None,
    )
}

fn wallpaper_field(label: &str, current: &str, notes: bool, p: Paint) -> El {
    let mut chips = row()
        .role("group")
        .label(label)
        .items_center()
        .gap(6.0)
        .flex_wrap();
    for (id, name) in themes::WALLPAPERS {
        let selected = current == id;
        let target = id.to_owned();
        chips = chips.child(filter_chip_for(
            name,
            selected,
            p,
            format!("wp-{}-{id}", if notes { "notes" } else { "todos" }),
            move |s: &mut AppState| s.set_wallpaper(notes, &target),
        ));
    }
    col()
        .key(if notes { "wp-notes-row" } else { "wp-todos-row" })
        .gap(9.0)
        .child(text(label).font(ui_lh(12.5, 650.0, 17.0)).color(p.text))
        .child(chips)
}

fn filter_chip_for<F>(label: &str, selected: bool, p: Paint, key: String, on_press: F) -> El
where
    F: Fn(&mut AppState) + 'static,
{
    let mut c = el()
        .key(key)
        .role("button")
        .label(label)
        .checked(selected)
        .focusable(true)
        .h(33.0)
        .px(12.0)
        .center()
        .radius(9.0)
        .fill(if selected { p.accent.alpha(0.13) } else { Color::TRANSPARENT })
        .border(1.0, if selected { p.accent } else { p.border })
        .hover_border(p.border.mix(p.text, 0.28))
        .press_scale(0.98)
        .motion(motion::SNAPPY)
        .on_press(on_press);
    if selected {
        c = c.outline(2.0, 2.0, p.accent.alpha(0.24));
    }
    c.child(
        text(label)
            .font(ui_lh(12.5, 600.0, 16.0))
            .color(if selected { p.text } else { p.muted }),
    )
}

fn reading_section(s: &AppState, p: &Paint, k: &Kit, compact: bool) -> El {
    let p = *p;
    let cfg = s.effective_config();
    let size_label = row()
        .items_center()
        .gap(8.0)
        .child(text("Text size").font(ui_lh(12.5, 650.0, 17.0)).color(p.text))
        .child(text(format!("{} px", cfg.note_size)).font(ui_lh(12.0, 450.0, 16.0)).color(p.faint));
    let slider = Slider::new("note-size", cfg.note_size as f32)
        .range(13.0..=28.0)
        .step(1.0)
        .hide_label()
        .label("Text size")
        .value_text(format!("{} px", cfg.note_size))
        .fill()
        .on_change(|s: &mut AppState, v, _done| s.set_note_size(v))
        .build(k)
        .key("note-size");
    let size_field = col().gap(9.0).child(size_label).child(slider);

    let spacing = row()
        .role("group")
        .label("Line spacing")
        .items_center()
        .gap(6.0)
        .flex_wrap()
        .children(themes::SPACINGS.iter().map(|(id, label, _)| {
            let selected = cfg.spacing == *id;
            let id = id.to_string();
            filter_chip_for(
                label,
                selected,
                p,
                format!("spacing-{id}"),
                move |s: &mut AppState| s.set_spacing(&id),
            )
        }));
    let spacing_field = col()
        .gap(9.0)
        .child(text("Line spacing").font(ui_lh(12.5, 650.0, 17.0)).color(p.text))
        .child(spacing);

    let widths = row()
        .role("group")
        .label("Page width")
        .items_center()
        .gap(6.0)
        .flex_wrap()
        .children(themes::WIDTHS.iter().map(|(id, label, _)| {
            let selected = cfg.width == *id;
            let id = id.to_string();
            filter_chip_for(
                label,
                selected,
                p,
                format!("width-{id}"),
                move |s: &mut AppState| s.set_width(&id),
            )
        }));
    let width_field = col()
        .gap(9.0)
        .child(text("Page width").font(ui_lh(12.5, 650.0, 17.0)).color(p.text))
        .child(widths);

    let prefs = if compact {
        col()
            .key("reading-prefs")
            .w_full()
            .gap(18.0)
            .items_start()
            .child(size_field.w_full())
            .child(spacing_field.w_full())
            .child(width_field.w_full())
    } else {
        row()
            .key("reading-prefs")
            .w_full()
            .gap(22.0)
            .items_start()
            .child(size_field.grow(1.0).min_w(0.0))
            .child(spacing_field.grow(1.0).min_w(0.0))
            .child(width_field.grow(1.0).min_w(0.0))
    };

    let css_label = row()
        .items_center()
        .gap(8.0)
        .child(text("Custom CSS").font(ui_lh(12.5, 650.0, 17.0)).color(p.text))
        .child(text("optional").font(ui_lh(12.0, 450.0, 16.0)).color(p.faint));
    let placeholder = ":root {\n  --font-note: Georgia, serif;\n  --note-size: 19px;\n}";
    let css_input = text_input(&s.custom_css, ui_lh(12.5, 400.0, 20.0))
        .key("custom-css")
        .label("Custom CSS")
        .placeholder(placeholder, p.faint.alpha(0.75))
        .return_inserts_newline(true)
        .indent_with_tab(false)
        .reveal_caret_on_focus(true)
        .w_full()
        .min_h(122.0)
        .px(12.0)
        .py(11.0)
        .fill(Color::TRANSPARENT)
        .color(p.text)
        .caret_color(p.accent)
        .on_edit(|s: &mut AppState| &mut s.custom_css)
        .on_input_change(|s: &mut AppState, _| s.sync_custom_css())
        .on_input_key(|s: &mut AppState, ev, _tx| {
            if ev.key == Key::Escape {
                s.close_themes();
                true
            } else {
                false
            }
        });
    let css_shell = col()
        .key("custom-css-shell")
        .w_full()
        .h(122.0)
        .radius(10.0)
        .fill(p.bg)
        .border(1.0, p.border)
        .scroll(ScrollSpec::default())
        .child(css_input);
    let css_field = col()
        .key("custom-css-field")
        .w_full()
        .gap(9.0)
        .mt(2.0)
        .child(css_label)
        .child(css_shell)
        .child(css_hint(p));

    let content = col().w_full().gap(17.0).child(prefs).child(css_field);
    session_section(
        "reading-section",
        "Reading comfort",
        "Size, line spacing, page width and your own CSS.",
        p,
        content,
        None,
    )
}

fn css_hint(p: Paint) -> El {
    const HINT: &str = "Fine-tune anything with CSS. Handy variables: --font-note, --note-size, --line, --doc-width, --accent, --bg, --panel, --text. Root and theme blocks such as [data-theme=\"tokyo-night\"] are available too.";
    const TOKENS: [&str; 9] = [
        "--font-note",
        "--note-size",
        "--line",
        "--doc-width",
        "--accent",
        "--bg",
        "--panel",
        "--text",
        "[data-theme=\"tokyo-night\"]",
    ];
    let mut spans = Vec::new();
    let mut cursor = 0usize;
    for token in TOKENS {
        if let Some(rel) = HINT[cursor..].find(token) {
            let start = cursor + rel;
            let end = start + token.len();
            spans.push(
                Span::new(start, end)
                    .size(11.5)
                    .color(p.text)
                    .bg(p.text.alpha(0.07), 1.5),
            );
            cursor = end;
        }
    }
    text(HINT)
        .key("custom-css-hint")
        .font(ui_lh(12.5, 400.0, 20.0))
        .color(p.muted)
        .wrap()
        .w_full()
        .spans(spans)
}

fn confirm_delete_overlay(s: &AppState, p: &Paint, _k: &Kit, id: u64) -> El {
    let p = *p;
    let note_title = s
        .data
        .notes
        .iter()
        .find(|n| n.id == id)
        .map(model::desktop_title)
        .unwrap_or_else(|| "Untitled".into());
    let badge = el()
        .size(44.0, 44.0)
        .radius(22.0)
        .fill(Color::srgb(0xe5484d).alpha(0.14))
        .center()
        .a11y_hidden()
        .child(icon(&ICON_TRASH, 20.0).color(Color::srgb(0xe5484d)));
    let cancel = el()
        .key("confirm-cancel")
        .role("button")
        .label("Cancel")
        .focusable(true)
        .h(36.0)
        .px(14.0)
        .center()
        .radius(9.0)
        .fill(Color::TRANSPARENT)
        .hover_fill(hover_tint(p))
        .press(p.text.alpha(0.10))
        .motion(motion::SNAPPY)
        .on_press(|s: &mut AppState| s.cancel_delete_note())
        .child(text("Cancel").font(ui_lh(13.5, 600.0, 18.0)).color(p.muted));
    let delete = el()
        .key("confirm-delete")
        .role("button")
        .label("Delete note")
        .focusable(true)
        .h(36.0)
        .px(16.0)
        .center()
        .radius(9.0)
        .fill(Color::srgb(0xe5484d))
        .hover_brightness(1.08)
        .press_scale(0.985)
        .press_offset(0.0, 1.0)
        .motion(motion::SNAPPY)
        .on_press(|s: &mut AppState| s.delete_note())
        .child(text("Delete note").font(ui_lh(13.5, 600.0, 18.0)).color(Color::WHITE));
    let card = col()
        .key("confirm-card")
        .w(400.0)
        .radius(18.0)
        .fill(p.bg_soft)
        .border(1.0, p.border)
        .shadow(24.0, 60.0, Color::BLACK.alpha(0.45))
        .cursor(rune::Cursor::Default)
        .items_center()
        .px(26.0)
        .pt(26.0)
        .pb(22.0)
        .on_press(|_: &mut AppState| {})
        .child(badge)
        .child(el().h(14.0))
        .child(
            text("Delete this note?")
                .key("confirm-title")
                .font(ui_lh(19.0, 700.0, 24.0).tracking(-0.38))
                .color(p.text),
        )
        .child(el().h(8.0))
        .child(
            text(format!("“{note_title}” will be permanently deleted. This can’t be undone."))
                .key("confirm-text")
                .font(ui_lh(13.5, 400.0, 21.0))
                .color(p.muted)
                .max_w(348.0)
                .wrap()
                .align(rune::Align::Center),
        )
        .child(el().h(20.0))
        .child(row().w_full().justify_center().gap(8.0).child(cancel).child(delete));
    el()
        .key("confirm-delete-scrim")
        .pin_frac(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .w_full()
        .h_full()
        .role("dialog")
        .label("Delete this note?")
        .fill(Color::srgb(0x0a0908).alpha(0.55))
        .cursor(rune::Cursor::Default)
        .center()
        .modal(true, |s: &mut AppState| s.cancel_delete_note())
        .on_press(|s: &mut AppState| s.cancel_delete_note())
        .child(card)
}

fn primary_save_button(p: Paint) -> El {
    el()
        .key("theme-save")
        .role("button")
        .label("Save changes")
        .focusable(true)
        .h(36.0)
        .px(16.0)
        .center()
        .corners([18.0, 10.0, 18.0, 10.0])
        .fill(p.accent)
        .hover_brightness(1.06)
        .press_scale(0.985)
        .press_offset(0.0, 1.0)
        .shadow(6.0, 18.0, p.accent.alpha(0.36))
        .motion(motion::SNAPPY)
        .on_press(|s: &mut AppState| s.save_themes())
        .child(text("Save changes").font(ui_lh(13.5, 600.0, 18.0)).color(p.accent_fg))
}

fn ghost_button<F>(p: Paint, label: &str, key: &'static str, on_press: F) -> El
where
    F: Fn(&mut AppState) + 'static,
{
    el()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .h(36.0)
        .px(14.0)
        .center()
        .radius(9.0)
        .fill(Color::TRANSPARENT)
        .hover_fill(hover_tint(p))
        .press(p.text.alpha(0.10))
        .press_scale(0.985)
        .press_offset(0.0, 1.0)
        .motion(motion::SNAPPY)
        .on_press(on_press)
        .child(text(label).font(ui_lh(13.5, 600.0, 18.0)).color(p.muted))
}
