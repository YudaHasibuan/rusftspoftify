//! Instant Lyric Card Studio: renders the active lyric excerpt as a crisp
//! 1080×1350 PNG poster using the active theme colors, cached cover art,
//! anti-aliased `cosmic-text` typography via `rust_glass::headless::Headless`,
//! and minimalist `R•ustspotify` branding.
use super::*;
use rust_glass::headless::Headless;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const CARD_W: u32 = 1080;
const CARD_H: u32 = 1350;

pub struct CardRequest {
    pub title: String,
    pub artist: String,
    pub lines: Vec<String>,
    pub cover_url: Option<String>,
    pub bg_top: Color,
    pub bg_bottom: Color,
    pub accent: Color,
    pub text_color: Color,
    pub muted_color: Color,
}

/// Picks up to 3 consecutive non-empty lyric lines centered on `active`.
pub fn pick_lines(lyrics: &lyrics::Lyrics, active: Option<usize>) -> Vec<String> {
    let idx = active.unwrap_or(0).min(lyrics.lines.len().saturating_sub(1));
    let mut chosen = Vec::new();
    let start = idx.saturating_sub(1);
    for line in lyrics.lines.iter().skip(start) {
        let trimmed = line.words.trim();
        if !trimmed.is_empty() {
            chosen.push(trimmed.to_string());
        }
        if chosen.len() >= 3 {
            break;
        }
    }
    if chosen.is_empty() {
        chosen.push("Music speaks where words end.".into());
    }
    chosen
}

pub fn output_dir() -> PathBuf {
    user_data::data_dir().join("lyric-cards")
}

fn safe_filename(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if (ch.is_whitespace() || ch == '-' || ch == '_') && !out.ends_with('-') {
            out.push('-');
        }
        if out.len() >= 40 {
            break;
        }
    }
    let trimmed = out.trim_matches('-');
    if trimmed.is_empty() {
        "lyric-card".into()
    } else {
        trimmed.into()
    }
}

struct CardScene {
    req: CardRequest,
    cover_rgba: Option<(u32, u32, Vec<u8>)>,
    cover_id: Option<ImageId>,
}

impl App for CardScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        if self.cover_id.is_none() {
            if let Some((w, h, rgba)) = self.cover_rgba.take() {
                self.cover_id = Some(ctx.add_image(w, h, rgba));
            }
        }
        let s = ctx.screen;
        let bg = ctx.layer(Id::new("card-bg"), Order::Background);
        let mut p = ctx.painter(bg, s);
        p.gradient(s, 0., self.req.bg_top, self.req.bg_bottom, vec2(0.25, 1.));
        // Subtle ambient accent halo behind the card
        p.fill(
            rect(s.width() * 0.42, -140., 780., 780.),
            Corner::Capsule,
            self.req.accent.fade(0.14),
        );
        // Inner poster surface
        let frame = rect(76., 76., s.width() - 152., s.height() - 152.);
        p.fill(frame, 44., Color::white(0.05));
        p.stroke(frame, 44., 2., Color::white(0.10));

        // Album cover header
        let art = rect(frame.left() + 68., frame.top() + 72., 136., 136.);
        if let Some(id) = self.cover_id {
            p.image(art, 22., id, rect(0., 0., 1., 1.), Color::WHITE);
            p.stroke(art, 22., 1.5, Color::white(0.16));
        } else {
            p.fill(art, 22., self.req.accent.fade(0.24));
            p.icon(art.center(), 56., Icon::Music, self.req.accent);
        }

        // Accent hairline divider above footer
        let footer_y = frame.bottom() - 122.;
        p.fill(
            rect(frame.left() + 68., footer_y, frame.width() - 136., 2.),
            Corner::Capsule,
            Color::white(0.10),
        );
        // Small emerald accent dot between R and ustspotify
        p.fill(
            rect(frame.left() + 99., footer_y + 58., 10., 10.),
            Corner::Capsule,
            self.req.accent,
        );
        drop(p);

        let fg = ctx.layer(Id::new("card-fg"), Order::Content);
        let mut ui = Ui::new(ctx, fg, Id::new("card-fg"), s);

        let meta_x = art.right() + 34.;
        let meta_w = frame.right() - 68. - meta_x;
        let title_style = TextStyle::new(36.).weight(Weight::Bold).wrap(meta_w);
        let title_layout = ui.layout_text(&self.req.title, &title_style);
        ui.painter().text(
            vec2(meta_x, art.top() + 20.),
            &title_layout,
            self.req.text_color,
        );
        let artist_style = TextStyle::new(26.).weight(Weight::Medium).wrap(meta_w);
        let artist_layout = ui.layout_text(&self.req.artist, &artist_style);
        ui.painter().text(
            vec2(meta_x, art.top() + 72.),
            &artist_layout,
            self.req.muted_color,
        );

        // Centered lyric quote
        let quote = self.req.lines.join("\n\n");
        let lyric_size = if quote.len() > 140 { 42. } else if quote.len() > 80 { 50. } else { 58. };
        let lyric_w = frame.width() - 136.;
        let lyric_style = TextStyle::new(lyric_size)
            .weight(Weight::Bold)
            .wrap(lyric_w)
            .align(TextAlign::Left);
        let lyric_layout = ui.layout_text(&quote, &lyric_style);
        let quote_zone_top = art.bottom() + 64.;
        let quote_zone_h = (footer_y - 48.) - quote_zone_top;
        let quote_y = quote_zone_top + ((quote_zone_h - lyric_layout.size.y) * 0.5).max(0.);
        ui.painter().text(
            vec2(frame.left() + 68., quote_y),
            &lyric_layout,
            self.req.text_color,
        );

        // Wordmark footer: R • ustspotify
        let r_style = TextStyle::new(40.).weight(Weight::Bold);
        let r_layout = ui.layout_text("R", &r_style);
        ui.painter().text(
            vec2(frame.left() + 68., footer_y + 38.),
            &r_layout,
            self.req.text_color,
        );
        let rest_style = TextStyle::new(30.).weight(Weight::Medium);
        let rest_layout = ui.layout_text("ustspotify", &rest_style);
        ui.painter().text(
            vec2(frame.left() + 116., footer_y + 46.),
            &rest_layout,
            self.req.muted_color,
        );
    }
}

fn decode_cover(url: Option<&str>) -> Option<(u32, u32, Vec<u8>)> {
    let bytes = cover_cache::load(url?)?;
    let img = image::load_from_memory(&bytes).ok()?;
    let resized = img
        .resize_to_fill(272, 272, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    Some((resized.width(), resized.height(), resized.into_raw()))
}

pub fn render_to_file(req: CardRequest) -> Result<PathBuf, String> {
    let dir = output_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("create lyric-cards dir: {e}"))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = dir.join(format!("{}-{stamp}.png", safe_filename(&req.title)));
    let cover_rgba = decode_cover(req.cover_url.as_deref());

    let mut host = Headless::new(CARD_W, CARD_H, 1.0)?;
    host.ctx.theme.dark = true;
    let mut scene = CardScene {
        req,
        cover_rgba,
        cover_id: None,
    };
    host.step(&mut scene, 1.0 / 60.0, &[]);
    let pixels = host.pixels();
    let img = image::RgbaImage::from_raw(CARD_W, CARD_H, pixels)
        .ok_or_else(|| "invalid rendered image buffer".to_string())?;
    img.save(&path).map_err(|e| format!("save PNG: {e}"))?;
    Ok(path)
}

pub fn spawn_export(req: CardRequest) -> mpsc::Receiver<Result<PathBuf, String>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(render_to_file(req));
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pick_lines_and_safe_filename() {
        let l = lyrics::Lyrics {
            lines: vec![
                lyrics::LyricLine { start_ms: 0, end_ms: None, words: "Line 1".into(), syllables: vec![] },
                lyrics::LyricLine { start_ms: 1000, end_ms: None, words: "   ".into(), syllables: vec![] },
                lyrics::LyricLine { start_ms: 2000, end_ms: None, words: "Line 2".into(), syllables: vec![] },
                lyrics::LyricLine { start_ms: 3000, end_ms: None, words: "Line 3".into(), syllables: vec![] },
                lyrics::LyricLine { start_ms: 4000, end_ms: None, words: "Line 4".into(), syllables: vec![] },
            ],
            sync_type: "LINE_SYNCED".into(),
            provider: None,
            provider_display_name: None,
            language: None,
            is_rtl: false,
        };
        let picked = pick_lines(&l, Some(1));
        assert_eq!(picked, vec!["Line 1", "Line 2", "Line 3"]);
        assert_eq!(safe_filename("Hello / World: 2026!"), "hello-world-2026");
        assert_eq!(safe_filename("!!!"), "lyric-card");
    }
}
