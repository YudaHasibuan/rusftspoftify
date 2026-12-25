//! Built-in Modern Minimal Dark theme presets with one-click switching.
//! Applying a preset updates `css::set_active` immediately and persists the
//! stylesheet to `css::default_css_path()` so it survives restarts and supports
//! live hot-reload edits.
use super::*;

#[derive(Clone, Copy, Debug)]
pub struct ThemePreset {
    pub id: &'static str,
    pub name: &'static str,
    pub tag: &'static str,
    pub bg_top: u32,
    pub bg_bottom: u32,
    pub surface: u32,
    pub accent: u32,
    pub ink: u32,
    pub css: &'static str,
}

pub const PRESETS: [ThemePreset; 4] = [
    ThemePreset {
        id: "emerald",
        name: "Obsidian Emerald",
        tag: "Default",
        bg_top: 0x111514,
        bg_bottom: 0x08090a,
        surface: 0x121615,
        accent: 0x10b981,
        ink: 0x04140e,
        css: r#"/* RustSpotify Theme Preset — Obsidian Emerald */
:root {
  --bg-top: #111514;
  --bg-bottom: #08090a;
  --bg-glow: rgba(16, 185, 129, 0.22);
  --accent: #10b981;
  --text-color: #f4f6f5;
  --muted-color: #9aa5a0;
  --faint-color: #6b7671;
  --ink-color: #04140e;
  --surface-bg: #121615;
  --surface-border: rgba(255, 255, 255, 0.08);
  --button-bg: rgba(255, 255, 255, 0.05);
  --button-hover-bg: rgba(16, 185, 129, 0.16);
  --play-bg: #10b981;
  --play-color: #04140e;
  --glass-tint: 0.14;
  --blur: 24px;
}
"#,
    },
    ThemePreset {
        id: "indigo",
        name: "Carbon Indigo",
        tag: "Sleek",
        bg_top: 0x141826,
        bg_bottom: 0x0a0c12,
        surface: 0x141826,
        accent: 0x818cf8,
        ink: 0x0f1226,
        css: r#"/* RustSpotify Theme Preset — Carbon Indigo */
:root {
  --bg-top: #141826;
  --bg-bottom: #0a0c12;
  --bg-glow: rgba(99, 102, 241, 0.28);
  --accent: #818cf8;
  --text-color: #f3f4f8;
  --muted-color: #9ba3b8;
  --faint-color: #6d7690;
  --ink-color: #0f1226;
  --surface-bg: #141826;
  --surface-border: rgba(148, 163, 184, 0.14);
  --button-bg: rgba(255, 255, 255, 0.05);
  --button-hover-bg: rgba(129, 140, 248, 0.16);
  --play-bg: #818cf8;
  --play-color: #0f1226;
  --glass-tint: 0.18;
  --blur: 28px;
}
"#,
    },
    ThemePreset {
        id: "cyan",
        name: "Graphite Cyan",
        tag: "Studio",
        bg_top: 0x101920,
        bg_bottom: 0x070b0e,
        surface: 0x0e151b,
        accent: 0x22d3ee,
        ink: 0x04161b,
        css: r#"/* RustSpotify Theme Preset — Graphite Cyan */
:root {
  --bg-top: #101920;
  --bg-bottom: #070b0e;
  --bg-glow: rgba(34, 211, 238, 0.20);
  --accent: #22d3ee;
  --text-color: #eff6fa;
  --muted-color: #8ba3b2;
  --faint-color: #5e7685;
  --ink-color: #04161b;
  --surface-bg: #0e151b;
  --surface-border: rgba(56, 189, 248, 0.13);
  --button-bg: rgba(255, 255, 255, 0.045);
  --button-hover-bg: rgba(34, 211, 238, 0.14);
  --play-bg: #22d3ee;
  --play-color: #04161b;
  --glass-tint: 0.12;
  --blur: 20px;
}
"#,
    },
    ThemePreset {
        id: "mono",
        name: "OLED Mono",
        tag: "Minimal",
        bg_top: 0x121212,
        bg_bottom: 0x050505,
        surface: 0x121212,
        accent: 0xd4f765,
        ink: 0x0b0d04,
        css: r#"/* RustSpotify Theme Preset — OLED Mono + Pulse */
:root {
  --bg-top: #121212;
  --bg-bottom: #050505;
  --bg-glow: rgba(255, 255, 255, 0.08);
  --accent: #d4f765;
  --text-color: #fafafa;
  --muted-color: #a1a1aa;
  --faint-color: #71717a;
  --ink-color: #0b0d04;
  --surface-bg: #121212;
  --surface-border: rgba(255, 255, 255, 0.10);
  --button-bg: rgba(255, 255, 255, 0.06);
  --button-hover-bg: rgba(212, 247, 101, 0.16);
  --play-bg: #d4f765;
  --play-color: #0b0d04;
  --glass-tint: 0.10;
  --blur: 18px;
}
"#,
    },
];

pub fn by_id(id: &str) -> Option<&'static ThemePreset> {
    PRESETS.iter().find(|p| p.id == id)
}

/// Applies a preset immediately in-memory and writes it to `custom.css`.
pub fn apply(ctx: &mut Context, preset: &ThemePreset) -> Result<(), String> {
    let path = css::default_css_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = path.with_extension("css.tmp");
    std::fs::write(&tmp, preset.css).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
    let (theme, _) = css::parse_css_with_stats(preset.css);
    css::set_active(theme);
    css::apply_to_context(ctx, Color::hex(preset.accent));
    ctx.request_repaint();
    Ok(())
}

/// Draws a responsive grid of one-click theme swatch cards. Returns the clicked preset.
pub fn picker(ui: &mut Ui, active_id: &str) -> Option<ThemePreset> {
    let avail = ui.available_width();
    let cols = if avail >= 560. { 4 } else { 2 };
    let gap = 10.;
    let card_w = (avail - gap * (cols as f32 - 1.)) / cols as f32;
    let card_h = 84.;
    let mut picked = None;

    for chunk in PRESETS.chunks(cols) {
        let a = row(ui, card_h);
        for (i, preset) in chunk.iter().enumerate() {
            let b = sub(a, i as f32 * (card_w + gap), 0., card_w, card_h);
            let is_on = preset.id == active_id;
            let (resp, h) = hit(ui, ("theme-preset", preset.id), b, preset.name);
            let accent = Color::hex(preset.accent);
            let top = Color::hex(preset.bg_top);
            let bottom = Color::hex(preset.bg_bottom);
            let surface = Color::hex(preset.surface);

            let mut p = ui.painter();
            p.gradient(b, 14., top, bottom, vec2(0.2, 1.));
            p.stroke(
                b,
                14.,
                if is_on { 2. } else { 1. },
                if is_on {
                    accent
                } else {
                    Color::white(0.08 + 0.10 * h)
                },
            );
            // Mini swatch pills at bottom of card
            let sw_y = b.height() - 18.;
            let sw_w = (card_w - 28. - 8.) / 3.;
            p.fill(sub(b, 14., sw_y, sw_w, 7.), Corner::Capsule, bottom);
            p.fill(
                sub(b, 14. + sw_w + 4., sw_y, sw_w, 7.),
                Corner::Capsule,
                surface,
            );
            p.fill(
                sub(b, 14. + (sw_w + 4.) * 2., sw_y, sw_w, 7.),
                Corner::Capsule,
                accent,
            );
            // Accent dot beside title
            p.fill(sub(b, 14., 16., 10., 10.), Corner::Capsule, accent);
            drop(p);

            text(
                ui,
                sub(b, 30., 11., card_w - 42., 20.),
                preset.name,
                13.,
                Weight::Bold,
                Color::hex(0xf4f6f5),
            );
            text(
                ui,
                sub(b, 14., 33., card_w - 28., 18.),
                if is_on { "Active" } else { preset.tag },
                11.5,
                Weight::Medium,
                if is_on { accent } else { Color::hex(0x9aa5a0) },
            );

            if resp.clicked() {
                picked = Some(*preset);
            }
        }
        ui.space(gap);
    }
    picked
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ThemeFile {
    pub name: String,
    pub id: String,
    pub css: String,
}

pub fn themes_dir() -> std::path::PathBuf {
    user_data::data_dir().join("themes")
}

/// Exports the active `custom.css` (or fallback preset) as a shareable JSON bundle.
pub fn export_active(active_id: &str) -> Result<std::path::PathBuf, String> {
    let dir = themes_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("create themes dir: {e}"))?;
    let css_text = std::fs::read_to_string(css::default_css_path())
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            by_id(active_id)
                .unwrap_or(&PRESETS[0])
                .css
                .to_string()
        });
    let name = by_id(active_id)
        .map(|p| p.name.to_string())
        .unwrap_or_else(|| "Custom Theme".into());
    let bundle = ThemeFile {
        name,
        id: active_id.to_string(),
        css: css_text,
    };
    let json = serde_json::to_string_pretty(&bundle).map_err(|e| e.to_string())?;
    let path = dir.join(format!("rustspotify-{}.json", active_id));
    std::fs::write(&path, json).map_err(|e| format!("write theme: {e}"))?;
    Ok(path)
}

/// Imports the newest valid `.json` or `.css` theme found in `themes_dir()`.
pub fn import_latest(ctx: &mut Context) -> Result<String, String> {
    let dir = themes_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("create themes dir: {e}"))?;
    let mut candidates: Vec<(std::time::SystemTime, std::path::PathBuf)> = std::fs::read_dir(&dir)
        .map_err(|e| format!("read themes dir: {e}"))?
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            let ext = p.extension()?.to_str()?.to_ascii_lowercase();
            if ext == "json" || ext == "css" {
                let modified = e.metadata().ok()?.modified().unwrap_or(std::time::UNIX_EPOCH);
                Some((modified, p))
            } else {
                None
            }
        })
        .collect();
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    let Some((_, path)) = candidates.into_iter().next() else {
        css::open_folder(&dir);
        return Err("Put a .json or .css theme in the themes folder".into());
    };
    let raw = std::fs::read_to_string(&path).map_err(|e| format!("read theme: {e}"))?;
    let (label, css_text) = if path.extension().and_then(|s| s.to_str()).is_some_and(|e| e.eq_ignore_ascii_case("json")) {
        let parsed: ThemeFile = serde_json::from_str(&raw).map_err(|e| format!("invalid theme JSON: {e}"))?;
        (parsed.name, parsed.css)
    } else {
        let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Imported").to_string();
        (name, raw)
    };
    let (theme, rules) = css::parse_css_with_stats(&css_text);
    if rules == 0 {
        return Err("theme file has no valid CSS rules".into());
    }
    let dst = css::default_css_path();
    if let Some(parent) = dst.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = dst.with_extension("css.tmp");
    std::fs::write(&tmp, &css_text).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &dst).map_err(|e| e.to_string())?;
    css::set_active(theme);
    css::apply_to_context(ctx, theme.accent.unwrap_or(ACCENT));
    ctx.request_repaint();
    Ok(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_presets_parse_with_expected_tokens() {
        for preset in &PRESETS {
            let (theme, rules) = css::parse_css_with_stats(preset.css);
            assert!(rules > 0, "preset {} parsed 0 rules", preset.id);
            assert_eq!(theme.accent, Some(Color::hex(preset.accent)));
            assert_eq!(theme.bg_top, Some(Color::hex(preset.bg_top)));
            assert_eq!(theme.bg_bottom, Some(Color::hex(preset.bg_bottom)));
            assert!(theme.text.is_some());
            assert!(theme.muted.is_some());
            assert_eq!(theme.ink, Some(Color::hex(preset.ink)));
        }
    }

    #[test]
    fn lookup_by_id_finds_known_presets() {
        assert_eq!(by_id("emerald").map(|p| p.name), Some("Obsidian Emerald"));
        assert_eq!(by_id("indigo").map(|p| p.name), Some("Carbon Indigo"));
        assert_eq!(by_id("cyan").map(|p| p.name), Some("Graphite Cyan"));
        assert_eq!(by_id("mono").map(|p| p.name), Some("OLED Mono"));
        assert!(by_id("unknown").is_none());
    }

    #[test]
    fn theme_json_roundtrip_parses_css() {
        let src = ThemeFile {
            name: PRESETS[1].name.into(),
            id: PRESETS[1].id.into(),
            css: PRESETS[1].css.into(),
        };
        let raw = serde_json::to_string(&src).unwrap();
        let back: ThemeFile = serde_json::from_str(&raw).unwrap();
        let (theme, rules) = css::parse_css_with_stats(&back.css);
        assert!(rules > 0);
        assert_eq!(theme.accent, Some(Color::hex(PRESETS[1].accent)));
    }
}
