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

pub struct WrappedRequest {
    pub total_time: String,
    pub total_plays: u64,
    pub streak_days: u64,
    pub unique_artists: usize,
    pub top_tracks: Vec<(String, String, String)>,
    pub top_artists: Vec<(String, String)>,
    pub bg_top: Color,
    pub bg_bottom: Color,
    pub accent: Color,
    pub text_color: Color,
    pub muted_color: Color,
}

struct WrappedScene(WrappedRequest);

impl App for WrappedScene {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let r = &self.0;
        let s = ctx.screen;
        let bg = ctx.layer(Id::new("wrap-bg"), Order::Background);
        let mut p = ctx.painter(bg, s);
        p.gradient(s, 0., r.bg_top, r.bg_bottom, vec2(0.25, 1.));
        p.fill(
            rect(s.width() * 0.35, -180., 840., 840.),
            Corner::Capsule,
            r.accent.fade(0.16),
        );
        let frame = rect(72., 72., s.width() - 144., s.height() - 144.);
        p.fill(frame, 44., Color::white(0.05));
        p.stroke(frame, 44., 2., Color::white(0.10));

        // 4 stat boxes (2x2 grid)
        let inner_x = frame.left() + 64.;
        let inner_w = frame.width() - 128.;
        let bw = (inner_w - 24.) * 0.5;
        let bh = 128.;
        let grid_y = frame.top() + 206.;
        for idx in 0..4 {
            let cx = inner_x + (idx % 2) as f32 * (bw + 24.);
            let cy = grid_y + (idx / 2) as f32 * (bh + 20.);
            let box_r = rect(cx, cy, bw, bh);
            p.fill(box_r, 24., Color::white(0.055));
            p.stroke(box_r, 24., 1.5, Color::white(0.09));
        }

        // Footer divider & brand dot
        let footer_y = frame.bottom() - 118.;
        p.fill(
            rect(inner_x, footer_y, inner_w, 2.),
            Corner::Capsule,
            Color::white(0.10),
        );
        p.fill(
            rect(inner_x + 31., footer_y + 58., 10., 10.),
            Corner::Capsule,
            r.accent,
        );
        drop(p);

        let fg = ctx.layer(Id::new("wrap-fg"), Order::Content);
        let mut ui = Ui::new(ctx, fg, Id::new("wrap-fg"), s);

        let tag_s = TextStyle::new(22.).weight(Weight::Bold);
        let tag_l = ui.layout_text("LIVE WRAPPED  ·  LOCAL STATS", &tag_s);
        ui.painter().text(vec2(inner_x, frame.top() + 68.), &tag_l, r.accent);
        let head_s = TextStyle::new(58.).weight(Weight::Bold);
        let head_l = ui.layout_text("Your Listening Pulse", &head_s);
        ui.painter().text(vec2(inner_x, frame.top() + 108.), &head_l, r.text_color);

        let stats_items = [
            ("TOTAL TIME", r.total_time.clone()),
            ("TOTAL PLAYS", r.total_plays.to_string()),
            ("STREAK", format!("{} days", r.streak_days)),
            ("ARTISTS", r.unique_artists.to_string()),
        ];
        for (idx, (lbl, val)) in stats_items.iter().enumerate() {
            let cx = inner_x + (idx % 2) as f32 * (bw + 24.) + 28.;
            let cy = grid_y + (idx / 2) as f32 * (bh + 20.) + 24.;
            let ls = TextStyle::new(18.).weight(Weight::Medium);
            let ll = ui.layout_text(lbl, &ls);
            ui.painter().text(vec2(cx, cy), &ll, r.muted_color);
            let vs = TextStyle::new(42.).weight(Weight::Bold);
            let vl = ui.layout_text(val, &vs);
            ui.painter().text(vec2(cx, cy + 30.), &vl, r.text_color);
        }

        // Top Tracks
        let mut y = grid_y + bh * 2. + 66.;
        let sec_s = TextStyle::new(22.).weight(Weight::Bold);
        let tl_h = ui.layout_text("TOP TRACKS", &sec_s);
        ui.painter().text(vec2(inner_x, y), &tl_h, r.accent);
        y += 42.;
        for (i, (title, artist, mins)) in r.top_tracks.iter().take(5).enumerate() {
            let num = format!("{}.", i + 1);
            let ns = TextStyle::new(26.).weight(Weight::Bold);
            let nl = ui.layout_text(&num, &ns);
            ui.painter().text(vec2(inner_x, y), &nl, r.accent);
            let label = format!("{title}  —  {artist}");
            let ts = TextStyle::new(26.).weight(Weight::Medium).wrap(inner_w - 148.);
            let tl = ui.layout_text(&label, &ts);
            ui.painter().text(vec2(inner_x + 42., y), &tl, r.text_color);
            let ms = TextStyle::new(22.).weight(Weight::Regular);
            let ml = ui.layout_text(mins, &ms);
            ui.painter().text(vec2(inner_x + inner_w - ml.size.x, y + 4.), &ml, r.muted_color);
            y += 48.;
        }

        // Top Artists
        y += 28.;
        if !r.top_artists.is_empty() && y + 120. < footer_y {
            let al_h = ui.layout_text("TOP ARTISTS", &sec_s);
            ui.painter().text(vec2(inner_x, y), &al_h, r.accent);
            y += 40.;
            for (i, (name, mins)) in r.top_artists.iter().take(3).enumerate() {
                let row_txt = format!("{}.  {}", i + 1, name);
                let ts = TextStyle::new(25.).weight(Weight::Medium).wrap(inner_w - 120.);
                let tl = ui.layout_text(&row_txt, &ts);
                ui.painter().text(vec2(inner_x, y), &tl, r.text_color);
                let ms = TextStyle::new(22.).weight(Weight::Regular);
                let ml = ui.layout_text(mins, &ms);
                ui.painter().text(vec2(inner_x + inner_w - ml.size.x, y + 3.), &ml, r.muted_color);
                y += 42.;
            }
        }

        // Brand footer
        let r_style = TextStyle::new(40.).weight(Weight::Bold);
        let r_layout = ui.layout_text("R", &r_style);
        ui.painter().text(vec2(inner_x, footer_y + 38.), &r_layout, r.text_color);
        let rest_style = TextStyle::new(30.).weight(Weight::Medium);
        let rest_layout = ui.layout_text("ustspotify", &rest_style);
        ui.painter().text(vec2(inner_x + 48., footer_y + 46.), &rest_layout, r.muted_color);
    }
}

pub fn render_wrapped_to_file(req: WrappedRequest) -> Result<PathBuf, String> {
    let dir = output_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("create lyric-cards dir: {e}"))?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = dir.join(format!("live-wrapped-{stamp}.png"));
    let mut host = Headless::new(CARD_W, CARD_H, 1.0)?;
    host.ctx.theme.dark = true;
    let mut scene = WrappedScene(req);
    host.step(&mut scene, 1.0 / 60.0, &[]);
    let pixels = host.pixels();
    let img = image::RgbaImage::from_raw(CARD_W, CARD_H, pixels)
        .ok_or_else(|| "invalid wrapped image buffer".to_string())?;
    img.save(&path).map_err(|e| format!("save PNG: {e}"))?;
    Ok(path)
}

pub fn spawn_wrapped_export(req: WrappedRequest) -> mpsc::Receiver<Result<PathBuf, String>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = tx.send(render_wrapped_to_file(req));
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
