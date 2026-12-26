//! The 25 palettes and eight note fonts shared with the web app, plus the `rune-kit` token bundle
//! derived from them. Keeping one source of truth here makes the desktop window follow the web
//! design instead of inventing its own colours.

use rune::tok::{self, Family};

use crate::model::Config;
use rune::{Color, Shadow, TextStyle};
use rune_kit::{
    CheckboxColors, FieldMetrics, Kit, Palette, PaletteSeed, ProgressMetrics, Radius, SegmentedLook,
    SegmentedMetrics, TextRoles, Type,
};

pub struct ThemeDef {
    pub id: &'static str,
    pub name: &'static str,
    pub light: bool,
    pub accent: &'static str,
    pub bg: &'static str,
    pub bg_soft: &'static str,
    pub panel: &'static str,
    pub panel2: &'static str,
    pub text: &'static str,
    pub muted: &'static str,
    pub faint: &'static str,
    pub border: &'static str,
}

pub const THEMES: &[ThemeDef] = &[
    ThemeDef { id: "dark", name: "Buarlski Dark", light: false, accent: "#e07a5f", bg: "#191817", bg_soft: "#201f1d", panel: "#201f1d", panel2: "#2a2825", text: "#ece9e3", muted: "#9c968c", faint: "#726d65", border: "#312e2a" },
    ThemeDef { id: "tokyo-night", name: "Tokyo Night", light: false, accent: "#7aa2f7", bg: "#1a1b26", bg_soft: "#1f2335", panel: "#16161e", panel2: "#24283b", text: "#c0caf5", muted: "#9aa5ce", faint: "#565f89", border: "#2f3549" },
    ThemeDef { id: "catppuccin-mocha", name: "Catppuccin Mocha", light: false, accent: "#cba6f7", bg: "#1e1e2e", bg_soft: "#181825", panel: "#181825", panel2: "#313244", text: "#cdd6f4", muted: "#a6adc8", faint: "#6c7086", border: "#313244" },
    ThemeDef { id: "nord", name: "Nord", light: false, accent: "#88c0d0", bg: "#2e3440", bg_soft: "#333a46", panel: "#292e39", panel2: "#3b4252", text: "#eceff4", muted: "#9aa5b8", faint: "#616e88", border: "#3f495c" },
    ThemeDef { id: "dracula", name: "Dracula", light: false, accent: "#bd93f9", bg: "#282a36", bg_soft: "#21222c", panel: "#21222c", panel2: "#343746", text: "#f8f8f2", muted: "#a6a8c0", faint: "#6272a4", border: "#3c3f52" },
    ThemeDef { id: "gruvbox", name: "Gruvbox Dark", light: false, accent: "#fabd2f", bg: "#282828", bg_soft: "#32302f", panel: "#1d2021", panel2: "#3c3836", text: "#ebdbb2", muted: "#bdae93", faint: "#928374", border: "#504945" },
    ThemeDef { id: "everforest", name: "Everforest", light: false, accent: "#a7c080", bg: "#272e33", bg_soft: "#232a2e", panel: "#232a2e", panel2: "#2e383c", text: "#d3c6aa", muted: "#9da9a0", faint: "#7a8478", border: "#3d484d" },
    ThemeDef { id: "rose-pine", name: "Rosé Pine", light: false, accent: "#ebbcba", bg: "#191724", bg_soft: "#1f1d2e", panel: "#1f1d2e", panel2: "#26233a", text: "#e0def4", muted: "#908caa", faint: "#6e6a86", border: "#403d52" },
    ThemeDef { id: "light", name: "Buarlski Light", light: true, accent: "#e07a5f", bg: "#ffffff", bg_soft: "#fbfaf8", panel: "#f4f2ee", panel2: "#eae7e1", text: "#292723", muted: "#7a756c", faint: "#a8a299", border: "#e5e1da" },
    ThemeDef { id: "paper", name: "Paper", light: true, accent: "#b5835a", bg: "#f6efe1", bg_soft: "#f3ebdb", panel: "#ece2ce", panel2: "#e2d6bf", text: "#3b2f21", muted: "#82705b", faint: "#a5937b", border: "#dbceb6" },
    ThemeDef { id: "cappuccino", name: "Cappuccino", light: true, accent: "#c08552", bg: "#f6eee3", bg_soft: "#fbf6ee", panel: "#efe3d2", panel2: "#e7d7c1", text: "#3d2c21", muted: "#806a58", faint: "#b09b86", border: "#e0cdb6" },
    ThemeDef { id: "rose-pine-dawn", name: "Rosé Pine Dawn", light: true, accent: "#907aa9", bg: "#faf4ed", bg_soft: "#fffaf3", panel: "#f2e9e1", panel2: "#e9dfd6", text: "#575279", muted: "#797593", faint: "#9893a5", border: "#dfdad9" },
    ThemeDef { id: "solarized-light", name: "Solarized Light", light: true, accent: "#268bd2", bg: "#fdf6e3", bg_soft: "#fbf3df", panel: "#eee8d5", panel2: "#e4ddc8", text: "#586e75", muted: "#7d9198", faint: "#93a1a1", border: "#e0d8c3" },
    ThemeDef { id: "t3-dark", name: "T3 Code Dark", light: false, accent: "#009fff", bg: "#0a0a0a", bg_soft: "#101010", panel: "#171717", panel2: "#1d1d1d", text: "#fafafa", muted: "#a3a3a3", faint: "#737373", border: "#262626" },
    ThemeDef { id: "t3-soft", name: "T3 Code Soft", light: false, accent: "#69b1ff", bg: "#171717", bg_soft: "#1b1b1b", panel: "#101010", panel2: "#262626", text: "#d4d4d4", muted: "#8a8a8a", faint: "#525252", border: "#2c2c2c" },
    ThemeDef { id: "github-dark", name: "GitHub Dark", light: false, accent: "#58a6ff", bg: "#0d1117", bg_soft: "#161b22", panel: "#161b22", panel2: "#21262d", text: "#e6edf3", muted: "#8b949e", faint: "#6e7681", border: "#30363d" },
    ThemeDef { id: "one-dark", name: "One Dark", light: false, accent: "#61afef", bg: "#282c34", bg_soft: "#2c313a", panel: "#21252b", panel2: "#3a3f4b", text: "#abb2bf", muted: "#8f96a3", faint: "#5c6370", border: "#3e4451" },
    ThemeDef { id: "monokai", name: "Monokai", light: false, accent: "#a6e22e", bg: "#272822", bg_soft: "#2e2f28", panel: "#1e1f1c", panel2: "#3e3d32", text: "#f8f8f2", muted: "#bfbfb0", faint: "#75715e", border: "#49483e" },
    ThemeDef { id: "kanagawa", name: "Kanagawa", light: false, accent: "#7e9cd8", bg: "#1f1f28", bg_soft: "#23232d", panel: "#16161d", panel2: "#2a2a37", text: "#dcd7ba", muted: "#b4b2a0", faint: "#727169", border: "#363646" },
    ThemeDef { id: "carbon", name: "Carbon", light: false, accent: "#78a9ff", bg: "#161616", bg_soft: "#1c1c1c", panel: "#262626", panel2: "#393939", text: "#f4f4f4", muted: "#a8a8a8", faint: "#6f6f6f", border: "#393939" },
    ThemeDef { id: "t3-light", name: "T3 Code Light", light: true, accent: "#009fff", bg: "#ffffff", bg_soft: "#fafafa", panel: "#f5f5f5", panel2: "#ededed", text: "#0a0a0a", muted: "#525252", faint: "#8a8a8a", border: "#e5e5e5" },
    ThemeDef { id: "t3-light-soft", name: "T3 Code Soft Light", light: true, accent: "#009fff", bg: "#ffffff", bg_soft: "#fafafa", panel: "#f7f7f7", panel2: "#f0f0f0", text: "#262626", muted: "#6b6b6b", faint: "#a3a3a3", border: "#ededed" },
    ThemeDef { id: "github-light", name: "GitHub Light", light: true, accent: "#0969da", bg: "#ffffff", bg_soft: "#f6f8fa", panel: "#f6f8fa", panel2: "#eaeef2", text: "#1f2328", muted: "#59636e", faint: "#818b98", border: "#d1d9e0" },
    ThemeDef { id: "catppuccin-latte", name: "Catppuccin Latte", light: true, accent: "#8839ef", bg: "#eff1f5", bg_soft: "#e6e9ef", panel: "#e6e9ef", panel2: "#ccd0da", text: "#4c4f69", muted: "#6c6f85", faint: "#8c8fa1", border: "#bcc0cc" },
    ThemeDef { id: "gruvbox-light", name: "Gruvbox Light", light: true, accent: "#d65d0e", bg: "#fbf1c7", bg_soft: "#fdf6d8", panel: "#f2e5bc", panel2: "#ebdbb2", text: "#3c3836", muted: "#665c54", faint: "#928374", border: "#d5c4a1" },
];

pub const ACCENTS: [(&str, &str); 8] = [
    ("#e07a5f", "Coral"),
    ("#e6b450", "Amber"),
    ("#7fa37a", "Sage"),
    ("#5b9bd5", "Sky"),
    ("#8b7fd6", "Violet"),
    ("#d97a9c", "Rose"),
    ("#4fb3a5", "Teal"),
    ("#a8a29e", "Stone"),
];

pub struct FontDef {
    pub id: &'static str,
    pub name: &'static str,
    pub note: &'static str,
    pub badge: &'static str,
    pub sample: &'static str,
    pub preview_size: f32,
    pub family: Family,
}

const SANS_SYSTEM: &str = "Cantarell, Ubuntu, DejaVu Sans, Liberation Sans, Noto Sans, sans-serif";
const SERIF_SYSTEM: &str = "DejaVu Serif, Liberation Serif, Noto Serif, Georgia, Times New Roman, serif";

pub const FONTS: &[FontDef] = &[
    FontDef { id: "libron", name: "Libron", note: "Bookish reading serif", badge: "Bundled", sample: "Thoughts, kept close", preview_size: 20.0, family: Family::Named("Libron") },
    FontDef { id: "departure", name: "Departure Mono", note: "Crisp pixel monospace", badge: "Bundled", sample: "Pixel-perfect notes", preview_size: 17.0, family: Family::Named("Departure Mono") },
    FontDef { id: "jetbrains", name: "JetBrains Mono", note: "Coding monospace, tall x-height", badge: "Bundled", sample: "Lists, plans, code", preview_size: 15.5, family: Family::Named("JetBrains Mono") },
    FontDef { id: "fraunces", name: "Fraunces", note: "Soft display serif, variable", badge: "Bundled", sample: "Soft serifs, bold ideas", preview_size: 19.0, family: Family::Named("Fraunces") },
    FontDef { id: "atkinson", name: "Atkinson Hyperlegible", note: "High-contrast, easy to read", badge: "Bundled", sample: "Easy on the eyes", preview_size: 18.5, family: Family::Named("Atkinson Hyperlegible") },
    FontDef { id: "sans", name: "System Sans", note: "Plain sans from your OS", badge: "System", sample: "Clean and familiar", preview_size: 19.0, family: Family::Named(SANS_SYSTEM) },
    FontDef { id: "serif", name: "System Serif", note: "Classic serif from your OS", badge: "System", sample: "Timeless and readable", preview_size: 19.0, family: Family::Named(SERIF_SYSTEM) },
    FontDef { id: "mono", name: "System Mono", note: "Monospace from your OS", badge: "System", sample: "Fixed width, focused", preview_size: 16.0, family: Family::SystemMono },
];

pub const WALLPAPERS: [(&str, &str); 5] = [
    ("none", "None"),
    ("dots", "Dots"),
    ("grid", "Grid"),
    ("lines", "Lines"),
    ("glow", "Glow"),
];

pub const SPACINGS: [(&str, &str, f32); 3] = [("compact", "Compact", 1.5), ("normal", "Normal", 1.75), ("relaxed", "Relaxed", 2.0)];
pub const WIDTHS: [(&str, &str, f32); 3] = [("narrow", "Narrow", 620.0), ("medium", "Medium", 800.0), ("wide", "Wide", 1040.0)];

/// Maps the alias and unknown values used by older files to a canonical theme id.
pub fn canonical_theme_id(id: &str) -> String {
    let id = if id == "capuccino" { "cappuccino" } else { id };
    if THEMES.iter().any(|t| t.id == id) { id.to_owned() } else { "dark".into() }
}

pub fn theme(id: &str) -> &'static ThemeDef {
    let id = if id == "capuccino" { "cappuccino" } else { id };
    THEMES.iter().find(|t| t.id == id).unwrap_or(&THEMES[0])
}

pub fn font(id: &str) -> &'static FontDef {
    FONTS.iter().find(|f| f.id == id).unwrap_or(&FONTS[0])
}

pub fn line_height(spacing: &str) -> f32 {
    SPACINGS.iter().find(|(id, _, _)| *id == spacing).map(|(_, _, lh)| *lh).unwrap_or(1.75)
}

pub fn doc_width(width: &str) -> f32 {
    WIDTHS.iter().find(|(id, _, _)| *id == width).map(|(_, _, w)| *w).unwrap_or(800.0)
}

pub fn parse_hex(s: &str) -> Option<Color> {
    rune::hex(s.trim())
}

/// Readable ink on top of the accent fill. Mirrors `accentForeground` in `web.blood`.
pub fn accent_fg(accent: Color) -> Color {
    if accent.luminance() > 0.2 { Color::srgb(0x1c1917) } else { Color::WHITE }
}

/// Resolved palette colours used by our hand-built Rune elements (sidebar, editor, cards).
#[derive(Clone, Copy)]
pub struct Paint {
    pub bg: Color,
    pub bg_soft: Color,
    pub panel: Color,
    pub panel2: Color,
    pub border: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub accent: Color,
    pub accent_fg: Color,
    pub light: bool,
    pub radius_override: Option<f32>,
}

pub fn paint(theme_id: &str, accent_hex: &str) -> Paint {
    let t = theme(theme_id);
    let parse = |s: &str, fallback: &str| parse_hex(s).or_else(|| parse_hex(fallback)).unwrap_or(Color::WHITE);
    let accent = parse_hex(accent_hex).unwrap_or_else(|| parse(t.accent, "#e07a5f"));
    Paint {
        bg: parse(t.bg, "#191817"),
        bg_soft: parse(t.bg_soft, "#201f1d"),
        panel: parse(t.panel, "#201f1d"),
        panel2: parse(t.panel2, "#2a2825"),
        border: parse(t.border, "#312e2a"),
        text: parse(t.text, "#ece9e3"),
        muted: parse(t.muted, "#9c968c"),
        faint: parse(t.faint, "#726d65"),
        accent,
        accent_fg: accent_fg(accent),
        light: t.light,
        radius_override: None,
    }
}

pub fn theme_accent(id: &str) -> String {
    theme(id).accent.to_owned()
}

/// A small subset of the web app's Custom CSS variables that can be mapped onto native Rune
/// tokens and note-reading metrics. Root selectors (`:root`, `html`, `[data-theme="<id>"]`, and
/// combinations such as `:root[data-theme="<id>"]`) matching the active theme apply in source
/// order; other selectors remain web-only.
#[derive(Clone, Debug, Default)]
pub struct CssVars {
    pub bg: Option<Color>,
    pub bg_soft: Option<Color>,
    pub panel: Option<Color>,
    pub panel2: Option<Color>,
    pub text: Option<Color>,
    pub muted: Option<Color>,
    pub faint: Option<Color>,
    pub border: Option<Color>,
    pub accent: Option<Color>,
    pub accent_fg: Option<Color>,
    pub note_size: Option<f32>,
    pub line: Option<f32>,
    pub doc_width: Option<f32>,
    pub font_note: Option<Family>,
    pub radius: Option<f32>,
}

fn strip_css_comments(css: &str) -> String {
    let mut out = String::with_capacity(css.len());
    let bytes = css.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
        } else {
            let ch = css[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

fn compound_selector_applies(selector: &str, theme_id: &str) -> bool {
    let mut rest = selector.trim();
    let mut consumed_root = false;
    loop {
        if let Some(after) = rest.strip_prefix(":root") {
            if consumed_root {
                return false;
            }
            consumed_root = true;
            rest = after.trim_start();
        } else if let Some(after) = rest.strip_prefix("html") {
            if consumed_root {
                return false;
            }
            consumed_root = true;
            rest = after.trim_start();
        } else {
            break;
        }
    }
    let mut consumed_theme = false;
    while rest.starts_with('[') {
        let Some(end) = rest.find(']') else {
            return false;
        };
        let inside = &rest[1..end];
        let Some((name, value)) = inside.split_once('=') else {
            return false;
        };
        if name.trim() != "data-theme" {
            return false;
        }
        let value = value.trim().trim_matches('"').trim_matches('\'').trim();
        if value != theme_id {
            return false;
        }
        consumed_theme = true;
        rest = rest[end + 1..].trim_start();
    }
    if !rest.is_empty() {
        return false;
    }
    consumed_root || consumed_theme
}

fn selector_applies(selector: &str, theme_id: &str) -> bool {
    selector
        .split(',')
        .any(|part| compound_selector_applies(part, theme_id))
}

fn rgb_color(r: u8, g: u8, b: u8) -> Color {
    Color::srgb((u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b))
}

fn parse_css_color(value: &str) -> Option<Color> {
    let value = value.trim();
    let lower = value.to_ascii_lowercase();
    if value.starts_with('#') {
        let bytes = value.as_bytes();
        if !bytes[1..].iter().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let b = lower.as_bytes();
        let expand = |idx: usize| -> u8 { u8::from_str_radix(&format!("{0}{0}", b[idx] as char), 16).ok().unwrap() };
        match bytes.len() {
            4 => return parse_hex(&format!("#{0}{0}{1}{1}{2}{2}", b[1] as char, b[2] as char, b[3] as char)),
            5 => {
                let rgb = rgb_color(expand(1), expand(2), expand(3));
                let a = expand(4) as f32 / 255.0;
                return Some(rgb.alpha(a));
            }
            7 => return parse_hex(&lower),
            9 => {
                let r = u8::from_str_radix(&lower[1..3], 16).ok()?;
                let g = u8::from_str_radix(&lower[3..5], 16).ok()?;
                let bl = u8::from_str_radix(&lower[5..7], 16).ok()?;
                let a = u8::from_str_radix(&lower[7..9], 16).ok()?;
                return Some(rgb_color(r, g, bl).alpha(a as f32 / 255.0));
            }
            _ => return None,
        }
    }
    if let Some(args) = lower
        .strip_prefix("rgb(")
        .or_else(|| lower.strip_prefix("rgba("))
        .and_then(|s| s.strip_suffix(')'))
    {
        let mut parts = args.split([',', ' ', '/']).filter(|p| !p.trim().is_empty());
        let parse_channel = |p: &str| -> Option<u8> {
            let p = p.trim();
            if let Some(pct) = p.strip_suffix('%') {
                let v: f32 = pct.trim().parse().ok()?;
                if !(0.0..=100.0).contains(&v) { return None; }
                return Some((v * 2.55).round() as u8);
            }
            let v: i32 = p.parse().ok()?;
            (0..=255).contains(&v).then_some(v as u8)
        };
        let r = parse_channel(parts.next()?)?;
        let g = parse_channel(parts.next()?)?;
        let b = parse_channel(parts.next()?)?;
        let mut color = rgb_color(r, g, b);
        if let Some(alpha_part) = parts.next() {
            let alpha_part = alpha_part.trim();
            let alpha = if let Some(pct) = alpha_part.strip_suffix('%') {
                pct.trim().parse::<f32>().ok()? / 100.0
            } else {
                alpha_part.parse::<f32>().ok()?
            };
            if !alpha.is_finite() || !(0.0..=1.0).contains(&alpha) {
                return None;
            }
            color = color.alpha(alpha);
        }
        return Some(color);
    }
    match lower.as_str() {
        "white" => Some(Color::WHITE),
        "black" => Some(Color::BLACK),
        "red" => Some(rgb_color(255, 0, 0)),
        "green" => Some(rgb_color(0, 128, 0)),
        "blue" => Some(rgb_color(0, 0, 255)),
        "gray" | "grey" => Some(rgb_color(128, 128, 128)),
        "orange" => Some(rgb_color(255, 165, 0)),
        "yellow" => Some(rgb_color(255, 255, 0)),
        "purple" => Some(rgb_color(128, 0, 128)),
        "teal" => Some(rgb_color(0, 128, 128)),
        _ => None,
    }
}

fn parse_css_number_min(value: &str, allow_zero: bool) -> Option<f32> {
    let v = value.trim();
    if v.is_empty() || !v.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+')) {
        return None;
    }
    v.parse::<f32>()
        .ok()
        .filter(|n| n.is_finite() && (if allow_zero { *n >= 0.0 } else { *n > 0.0 }))
}

fn parse_css_length(value: &str) -> Option<f32> {
    let v = value.trim();
    let lower = v.to_ascii_lowercase();
    let (number, scale) = if let Some(n) = lower.strip_suffix("px") {
        (n, 1.0)
    } else if let Some(n) = lower.strip_suffix("rem").or_else(|| lower.strip_suffix("em")) {
        (n, 16.0)
    } else if let Some(n) = lower.strip_suffix("pt") {
        (n, 4.0 / 3.0)
    } else {
        (lower.as_str(), 1.0)
    };
    parse_css_number_min(number, true).map(|n| n * scale)
}

/// Find the close of a `{` block, skipping strings and nested blocks (`@media` etc.).
fn find_css_block_end(css: &str, open: usize) -> Option<usize> {
    let bytes = css.as_bytes();
    let mut depth = 0usize;
    let mut quote: u8 = 0;
    let mut i = open;
    while i < bytes.len() {
        let b = bytes[i];
        if quote != 0 {
            if b == b'\\' {
                i += 2;
                continue;
            }
            if b == quote {
                quote = 0;
            }
        } else {
            match b {
                b'"' | b'\'' => quote = b,
                b'{' => depth += 1,
                b'}' => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some(i);
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    None
}

fn split_css_families(value: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0usize;
    let mut depth = 0i32;
    let mut quote: Option<char> = None;
    for (idx, ch) in value.char_indices() {
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                }
            }
            None => match ch {
                '"' | '\'' => quote = Some(ch),
                '(' => depth += 1,
                ')' => depth = (depth - 1).max(0),
                ',' if depth == 0 => {
                    out.push(value[start..idx].trim());
                    start = idx + 1;
                }
                _ => {}
            },
        }
    }
    out.push(value[start..].trim());
    out
}

fn resolve_css_font_var(name: &str) -> Option<Family> {
    match name.trim() {
        "--font-ui" => Some(Family::Named("Libron")),
        "--font-system" => Some(Family::Named(SANS_SYSTEM)),
        "--font-mono" => Some(Family::SystemMono),
        "--font-libron" => Some(Family::Named("Libron")),
        "--font-departure" => Some(Family::Named("Departure Mono")),
        "--font-jetbrains" => Some(Family::Named("JetBrains Mono")),
        "--font-fraunces" => Some(Family::Named("Fraunces")),
        "--font-atkinson" => Some(Family::Named("Atkinson Hyperlegible")),
        _ => None,
    }
}

fn parse_css_font(value: &str) -> Option<Family> {
    let v = value.trim();
    if v.is_empty() {
        return None;
    }
    match v.to_ascii_lowercase().as_str() {
        "serif" => return Some(Family::Named(SERIF_SYSTEM)),
        "sans-serif" | "system-ui" => return Some(Family::Named(SANS_SYSTEM)),
        "monospace" => return Some(Family::SystemMono),
        _ => {}
    }
    if !v.to_ascii_lowercase().contains("var(") {
        return Family::try_intern(v);
    }
    for part in split_css_families(v) {
        let trimmed = part.trim().trim_matches('"').trim_matches('\'').trim();
        if trimmed.is_empty() {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("var(") && lower.ends_with(')') {
            let inner = &trimmed[4..trimmed.len() - 1];
            let (name, fallback) = match inner.split_once(',') {
                Some((name, fallback)) => (name.trim(), Some(fallback.trim())),
                None => (inner.trim(), None),
            };
            if let Some(family) = resolve_css_font_var(&name.to_ascii_lowercase()) {
                return Some(family);
            }
            if let Some(fallback) = fallback {
                if let Some(family) = parse_css_font(fallback) {
                    return Some(family);
                }
            }
            continue;
        }
        match lower.as_str() {
            "serif" => return Some(Family::Named(SERIF_SYSTEM)),
            "sans-serif" | "system-ui" => return Some(Family::Named(SANS_SYSTEM)),
            "monospace" => return Some(Family::SystemMono),
            _ => return Family::try_intern(trimmed),
        }
    }
    None
}

pub fn css_vars(css: &str, theme_id: &str) -> CssVars {
    let mut vars = CssVars::default();
    if css.trim().is_empty() {
        return vars;
    }
    let stripped;
    let css = if css.contains("/*") {
        stripped = strip_css_comments(css);
        stripped.as_str()
    } else {
        css
    };
    let mut i = 0usize;
    while let Some(rel_open) = css[i..].find('{') {
        let open = i + rel_open;
        let Some(close) = find_css_block_end(css, open) else {
            break;
        };
        let raw_selector = &css[i..open];
        let selector = raw_selector.rsplit(['}', ';']).next().unwrap_or(raw_selector).trim();
        if selector_applies(selector, theme_id) {
            for decl in css[open + 1..close].split(';') {
                let Some((name, raw_value)) = decl.split_once(':') else {
                    continue;
                };
                let name = name.trim();
                let value = raw_value.trim().trim_end_matches("!important").trim();
                match name {
                    "--bg" => if let Some(c) = parse_css_color(value) { vars.bg = Some(c); },
                    "--bg-soft" => if let Some(c) = parse_css_color(value) { vars.bg_soft = Some(c); },
                    "--panel" => if let Some(c) = parse_css_color(value) { vars.panel = Some(c); },
                    "--panel-2" => if let Some(c) = parse_css_color(value) { vars.panel2 = Some(c); },
                    "--text" => if let Some(c) = parse_css_color(value) { vars.text = Some(c); },
                    "--muted" => if let Some(c) = parse_css_color(value) { vars.muted = Some(c); },
                    "--faint" => if let Some(c) = parse_css_color(value) { vars.faint = Some(c); },
                    "--border" => if let Some(c) = parse_css_color(value) { vars.border = Some(c); },
                    "--accent" => if let Some(c) = parse_css_color(value) { vars.accent = Some(c); },
                    "--accent-fg" => if let Some(c) = parse_css_color(value) { vars.accent_fg = Some(c); },
                    "--note-size" => if let Some(v) = parse_css_length(value).filter(|v| *v > 0.0) { vars.note_size = Some(v); },
                    "--line" => if let Some(v) = parse_css_number_min(value, false) { vars.line = Some(v); },
                    "--doc-width" => if let Some(v) = parse_css_length(value).filter(|v| *v > 0.0) { vars.doc_width = Some(v); },
                    "--font-note" => if let Some(f) = parse_css_font(value) { vars.font_note = Some(f); },
                    "--radius" => if let Some(v) = parse_css_length(value) { vars.radius = Some(v); },
                    _ => {}
                }
            }
        }
        i = close + 1;
    }
    if vars.accent_fg.is_none() {
        if let Some(accent) = vars.accent {
            vars.accent_fg = Some(accent_fg(accent));
        }
    }
    vars
}

/// Palette with the active Custom CSS colour variables applied (for live preview).
pub fn paint_with_css(theme_id: &str, accent_hex: &str, css: &str) -> Paint {
    let mut p = paint(theme_id, accent_hex);
    if css.trim().is_empty() {
        return p;
    }
    let vars = css_vars(css, theme_id);
    if let Some(c) = vars.bg { p.bg = c; }
    if let Some(c) = vars.bg_soft { p.bg_soft = c; }
    if let Some(c) = vars.panel { p.panel = c; }
    if let Some(c) = vars.panel2 { p.panel2 = c; }
    if let Some(c) = vars.text { p.text = c; }
    if let Some(c) = vars.muted { p.muted = c; }
    if let Some(c) = vars.faint { p.faint = c; }
    if let Some(c) = vars.border { p.border = c; }
    if let Some(c) = vars.accent {
        p.accent = c;
        p.accent_fg = accent_fg(c);
    }
    if let Some(c) = vars.accent_fg { p.accent_fg = c; }
    p.light = p.bg.luminance() > 0.35;
    p.radius_override = vars.radius;
    p
}

/// Note/title/To-dos family, with Custom CSS `--font-note` taking precedence over the chosen font.
pub fn note_family(cfg: &Config) -> Family {
    if cfg.custom_css.trim().is_empty() || !cfg.custom_css.contains("--font-note") {
        return font(&cfg.font).family;
    }
    let vars = css_vars(&cfg.custom_css, &cfg.theme);
    vars.font_note.unwrap_or_else(|| font(&cfg.font).family)
}

fn shadow(y: f32, blur: f32, color: Color) -> Shadow {
    Shadow { y, blur, color, ..Shadow::default() }
}

fn ring(color: Color) -> Shadow {
    Shadow { spread: 0.5, color, ..Shadow::default() }
}

/// Builds the `rune-kit` token bundle from an already-resolved [`Paint`] (including Custom CSS).
pub fn kit_with_paint(p: &Paint) -> Kit {
    let bg = p.bg;
    let bg_soft = p.bg_soft;
    let panel = p.panel;
    let panel2 = p.panel2;
    let text = p.text;
    let muted = p.muted;
    let faint = p.faint;
    let border = p.border;
    let accent = p.accent;
    let accent_fg_color = p.accent_fg;
    let light = p.light;

    let mut k = Kit::from_palette(PaletteSeed { bg, fg: text, accent });
    let hover = text.alpha(if light { 0.055 } else { 0.06 });
    let pressed = text.alpha(if light { 0.09 } else { 0.10 });
    let shadow_c = Color::BLACK.alpha(if light { 0.16 } else { 0.45 });
    let state = |role: rune_kit::StateColors| rune_kit::StateColors {
        bg: role.bg,
        border: role.border,
        ..role
    };
    // Keep status colours readable against this palette while inheriting the kit defaults.
    let success = state(k.c.success);
    let warning = state(k.c.warning);
    let danger = state(k.c.danger);
    let info = state(k.c.info);

    k.c = Palette {
        page: bg,
        bg_base: bg,
        bg_deep: bg_soft,
        layer_01: panel,
        layer_02: bg_soft,
        layer_03: panel2,
        layer_04: panel2,
        bg_inverse: text,
        bg_contrast: text,
        bg_button_neutral: panel2,
        bg_icon_button_contrast: text,
        bg_accent: accent,
        submit_highlight: Color::WHITE.alpha(0.16),
        submit_hover: bg.alpha(0.12),
        submit_fg: accent_fg_color,
        submit_icon: accent_fg_color,
        text_base: text,
        text_muted: muted,
        text_faint: faint,
        text_inverse: bg,
        text_contrast: bg,
        text_accent: accent,
        icon_base: text,
        icon_muted: muted,
        icon_faint: faint,
        icon_inverse: bg,
        icon_contrast: bg,
        icon_accent: accent,
        border_muted: border,
        border_base: border,
        border_strong: text.alpha(if light { 0.18 } else { 0.22 }),
        border_focus: accent,
        hover,
        pressed,
        contrast_hover: bg.alpha(0.10),
        contrast_pressed: bg.alpha(0.20),
        scrim: Color::BLACK.alpha(0.35),
        depth_top: Color::WHITE,
        depth_bottom: Color::WHITE.alpha(0.0),
        white: Color::WHITE,
        black: Color::BLACK,
        knob: if light { bg } else { text },
        knob_on: accent_fg_color,
        success,
        warning,
        danger,
        info,
        surface_base: bg_soft,
        surface_weak: bg_soft,
        surface_hover: hover,
        surface_raised: panel,
        surface_raised_base: panel,
        surface_raised_hover: panel2,
        surface_float: bg_soft,
        surface_disabled: panel2,
        border_weak: border,
        border_hover: text.alpha(if light { 0.16 } else { 0.20 }),
        border_active: accent,
        border_disabled: panel2,
        text_strong: text,
        text_weak: muted,
        text_invert_strong: bg,
        icon_weaker: faint,
        std_border: border,
        std_icon: muted,
        std_icon_invert: accent_fg_color,
        std_icon_strong: text,
        std_text: text,
    };

    k.elevation.raised = vec![shadow(2.0, 6.0, shadow_c), ring(border)];
    k.elevation.floating = vec![shadow(8.0, 20.0, shadow_c), ring(border)];
    k.elevation.overlay = vec![shadow(20.0, 48.0, shadow_c), ring(border)];
    k.elevation.button_neutral = vec![shadow(1.0, 2.0, shadow_c), ring(border)];
    k.elevation.button_contrast = vec![shadow(1.0, 2.0, shadow_c)];
    k.elevation.elements = vec![shadow(0.5, 1.0, Color::BLACK.alpha(0.2))];
    k.elevation.switch_off = vec![];
    k.elevation.switch_on = vec![];
    k.elevation.md = vec![shadow(8.0, 24.0, shadow_c)];
    k.elevation.knob = vec![shadow(1.0, 3.0, Color::BLACK.alpha(0.30))];

    let ui = TextStyle::new(13.0, 400.0).lh(20.0);
    let ui_medium = TextStyle::new(13.0, 600.0).lh(20.0);
    k.ty = Type {
        ui,
        ui_medium,
        ui_compact: TextStyle::new(13.0, 400.0).lh(16.0),
        small: TextStyle::new(11.0, 400.0).lh(14.0),
        small_medium: TextStyle::new(11.0, 600.0).lh(14.0),
        body: TextStyle::new(14.0, 400.0).lh(21.0),
        body_medium: TextStyle::new(14.0, 600.0).lh(21.0),
        text_small: TextStyle::new(13.0, 400.0).lh(19.0),
        text_small_medium: TextStyle::new(13.0, 600.0).lh(19.0),
        text_xsmall: TextStyle::new(12.0, 400.0).lh(17.0),
        text_xsmall_medium: TextStyle::new(12.0, 600.0).lh(17.0),
        mono: TextStyle::new(12.0, 400.0).lh(18.0).mono(),
    };
    k.radius = if let Some(r) = p.radius_override {
        Radius { xs: r * 0.4, sm: r * 0.6, md: r * 0.8, lg: r, xl: r * 1.4 }
    } else {
        Radius { xs: 4.0, sm: 6.0, md: 8.0, lg: 10.0, xl: 14.0 }
    };
    k.motion = rune_kit::Motion {
        control: tok::motion::SNAPPY,
        overlay: tok::motion::SNAPPY,
        disclosure: tok::motion::DEFAULT,
        hover: None,
        press: None,
    };
    k.roles = TextRoles::default();
    // Match the web app's controls: 36 pt tab switch, 36 pt search fields, accent checkboxes and a
    // slim 5 pt progress bar.
    k.metrics.segmented = Some(SegmentedMetrics { height: 36.0, padding_x: 8.0, radius: 10.0, inset: 3.0, gap: 4.0 });
    k.metrics.segmented_look = Some(SegmentedLook {
        track_fill: bg.mix(panel, 0.38),
        track_border_width: 0.0,
        track_border_color: Color::TRANSPARENT,
        indicator_fill: if light { bg } else { bg.mix(panel, 0.12) },
        indicator_border_width: 0.0,
        indicator_border_color: Color::TRANSPARENT,
        indicator_elevated: false,
        hover_fill: hover,
        active_ink: text,
        inactive_ink: muted,
        flat: true,
    });
    k.metrics.field = Some(FieldMetrics { height: 36.0, large_height: 42.0, padding_x: 10.0, radius: 9.0, focus_width: 1.0, focus_offset: -1.0 });
    k.metrics.progress = Some(ProgressMetrics { height: 5.0, border_width: 0.0, track_radius: 99.0, fill_radius: 99.0 });
    k.metrics.checkbox = Some(CheckboxColors {
        fill: accent,
        border: accent,
        mark: accent_fg_color,
        unchecked_fill: None,
        unchecked_border: Some(text.alpha(0.32)),
        size: 19.0,
        radius: 6.0,
        border_width: 1.5,
    });
    k
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_css_vars_apply_root_and_active_theme_blocks() {
        let css = r#"
            /* comment */
            :root { --accent: #4fb3a5; --note-size: 19px; --line: 1.9; --doc-width: 900px; }
            [data-theme="tokyo-night"] { --bg: #123456; }
            [data-theme="dark"] { --bg: #ffffff; }
        "#;
        let tokyo = css_vars(css, "tokyo-night");
        assert_eq!(tokyo.accent.map(|c| c.hex()), Some("#4fb3a5ff".into()));
        assert_eq!(tokyo.note_size, Some(19.0));
        assert_eq!(tokyo.line, Some(1.9));
        assert_eq!(tokyo.doc_width, Some(900.0));
        assert_eq!(tokyo.bg, parse_hex("#123456"));
        let dark = css_vars(css, "dark");
        assert_eq!(dark.bg, parse_hex("#ffffff"));
    }

    #[test]
    fn custom_css_selector_lists_and_theme_constraints_are_honored() {
        let css = r#"
            :root[data-theme="light"] { --bg: #ffffff; }
            :root[data-theme="dark"] { --accent: #000000; }
            :root .sidebar { --accent: #ff0000; }
            [data-theme="dark"] .btn { --accent: #00ff00; }
            html[data-theme="dark"], :root { --text: #abcdef; }
        "#;
        let dark = css_vars(css, "dark");
        assert_eq!(dark.bg, None);
        assert_eq!(dark.accent.map(|c| c.hex()), Some("#000000ff".into()));
        assert_eq!(dark.text, parse_hex("#abcdef"));
        let light = css_vars(css, "light");
        assert_eq!(light.bg, parse_hex("#ffffff"));
        assert_eq!(light.accent, None);
        assert_eq!(light.text, parse_hex("#abcdef"));
    }

    #[test]
    fn custom_css_ignores_invalid_declarations_and_parses_extra_forms() {
        let css = r#"
            :root {
                --accent: #112233;
                --accent: bogus;
                --line: -2;
                --line: 1.8;
                --note-size: 19foo;
                --doc-width: 700px;
                --font-note: Georgia, serif;
                --radius: 14px;
                --bg: rgb(1, 2, 3);
                --text: white;
            }
        "#;
        let vars = css_vars(css, "dark");
        assert_eq!(vars.accent.map(|c| c.hex()), Some("#112233ff".into()));
        assert_eq!(vars.line, Some(1.8));
        assert_eq!(vars.note_size, None);
        assert_eq!(vars.doc_width, Some(700.0));
        assert!(vars.font_note.is_some());
        assert_eq!(vars.radius, Some(14.0));
        assert_eq!(vars.bg, Some(rgb_color(1, 2, 3)));
        assert_eq!(vars.text, Some(Color::WHITE));
    }

    #[test]
    fn custom_css_color_alpha_units_and_nested_rules() {
        let css = r#"
            :root {
                --border: #0008;
                --muted: #11223380;
                --faint: rgba(10, 20, 30, 0.5);
                --line: 0;
                --radius: 0;
                --note-size: 1.2rem;
                --doc-width: 19PX;
                --bg: rgb(100%, 0%, 0%);
            }
            @media (max-width: 600px) { :root { --accent: #ff0000; } }
            .x::before { content: "}"; }
            :root { --accent: #00ff00; }
        "#;
        let vars = css_vars(css, "dark");
        assert_eq!(vars.border.unwrap().a, 0x88 as f32 / 255.0);
        assert_eq!(vars.muted.unwrap().a, 0x80 as f32 / 255.0);
        assert_eq!(vars.faint.unwrap().a, 0.5);
        assert_eq!(vars.line, None);
        assert_eq!(vars.radius, Some(0.0));
        assert_eq!(vars.note_size, Some(19.2));
        assert_eq!(vars.doc_width, Some(19.0));
        assert_eq!(vars.bg, Some(rgb_color(255, 0, 0)));
        assert_eq!(vars.accent.map(|c| c.hex()), Some("#00ff00ff".into()));

        let modern = css_vars(":root { --bg: rgb(10 20 30 / 50%); --text: rgb(10 20 30 / 0.25); }", "dark");
        assert_eq!(modern.bg.unwrap().a, 0.5);
        assert_eq!(modern.text.unwrap().a, 0.25);
    }

    #[test]
    fn custom_css_font_note_prefers_first_family_and_resolves_to_notes() {
        let vars = css_vars(":root { --font-note: var(--font-libron), var(--font-mono); }", "dark");
        assert_eq!(vars.font_note, Some(Family::Named("Libron")));
        let vars = css_vars(":root { --font-note: Georgia, var(--font-mono); }", "dark");
        assert_eq!(vars.font_note, Family::try_intern("Georgia"));
        let vars = css_vars(":root { --font-note: var(--font-mono, Georgia); }", "dark");
        assert_eq!(vars.font_note, Some(Family::SystemMono));
        let vars = css_vars(":root { --font-note: var(--font-unknown, Georgia); }", "dark");
        assert_eq!(vars.font_note, Family::try_intern("Georgia"));
        let vars = css_vars(":root { --font-note: var(--font-unknown, monospace); }", "dark");
        assert_eq!(vars.font_note, Some(Family::SystemMono));
        let vars = css_vars(":root { --font-note: var(--font-ui, Georgia); }", "dark");
        assert_eq!(vars.font_note, Some(Family::Named("Libron")));
        let cfg = Config {
            font: "libron".into(),
            custom_css: ":root { --font-note: var(--font-jetbrains); }".into(),
            ..Config::default()
        };
        assert_eq!(note_family(&cfg), Family::Named("JetBrains Mono"));
    }

    #[test]
    fn css_accent_fg_and_radius_reach_kit_tokens() {
        let p = paint_with_css(
            "dark",
            "#e07a5f",
            ":root { --accent: #112233; --accent-fg: #abcdef; --radius: 16px; }",
        );
        assert_eq!(p.accent_fg, parse_hex("#abcdef").unwrap());
        let k = kit_with_paint(&p);
        assert_eq!(k.c.submit_fg, p.accent_fg);
        assert_eq!(k.c.knob_on, p.accent_fg);
        assert_eq!(k.radius.lg, 16.0);
    }

    #[test]
    fn paint_with_css_updates_palette_and_lightness() {
        let p = paint_with_css("dark", "#e07a5f", ":root { --bg: #fafafa; --accent: #123456; }");
        assert_eq!(p.bg, parse_hex("#fafafa").unwrap());
        assert_eq!(p.accent, parse_hex("#123456").unwrap());
        assert!(p.light);
    }
}
