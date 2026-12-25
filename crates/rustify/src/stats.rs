//! Local, private listening analytics ("Live Wrapped") stored at
//! `%LOCALAPPDATA%\rustspotify\stats.json` (no network telemetry).
use super::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const MAX_TICK_MS: u64 = 5_000;
const PLAY_COUNT_THRESHOLD_MS: u64 = 30_000;
const SAVE_INTERVAL_SECS: u64 = 20;

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct TrackStat {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub listened_ms: u64,
    pub plays: u64,
    pub last_played_sec: u64,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ListeningStats {
    pub total_ms: u64,
    pub total_plays: u64,
    pub hourly_ms: [u64; 24],
    pub active_days: Vec<u64>,
    pub tracks: HashMap<String, TrackStat>,
}

pub struct StatsTracker {
    data: ListeningStats,
    last_tick: Option<Instant>,
    last_save: Instant,
    active_uri: String,
    session_ms: u64,
    counted_this_session: bool,
    dirty: bool,
}

fn stats_path() -> PathBuf {
    user_data::data_dir().join("stats.json")
}

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn day_index(unix_secs: u64) -> u64 {
    unix_secs / 86_400
}

fn hour_bucket(unix_secs: u64) -> usize {
    ((unix_secs % 86_400) / 3_600) as usize
}

fn load_from(path: &Path) -> ListeningStats {
    std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

fn save_to(path: &Path, data: &ListeningStats) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(bytes) = serde_json::to_vec_pretty(data) {
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, bytes).is_ok() {
            let _ = std::fs::rename(&tmp, path);
        }
    }
}

impl ListeningStats {
    pub fn record_delta(
        &mut self,
        uri: &str,
        title: &str,
        artist: &str,
        album: &str,
        delta_ms: u64,
        unix_secs: u64,
    ) {
        if delta_ms == 0 || uri.is_empty() {
            return;
        }
        let clamped = delta_ms.min(MAX_TICK_MS);
        self.total_ms = self.total_ms.saturating_add(clamped);
        let hour = hour_bucket(unix_secs);
        self.hourly_ms[hour] = self.hourly_ms[hour].saturating_add(clamped);
        let day = day_index(unix_secs);
        if self.active_days.last().copied() != Some(day) && !self.active_days.contains(&day) {
            self.active_days.push(day);
            self.active_days.sort_unstable();
            if self.active_days.len() > 730 {
                let drop_n = self.active_days.len() - 730;
                self.active_days.drain(..drop_n);
            }
        }
        let entry = self.tracks.entry(uri.to_string()).or_default();
        if !title.is_empty() {
            entry.title = title.to_string();
        }
        if !artist.is_empty() {
            entry.artist = artist.to_string();
        }
        if !album.is_empty() {
            entry.album = album.to_string();
        }
        entry.listened_ms = entry.listened_ms.saturating_add(clamped);
        entry.last_played_sec = unix_secs;
    }

    pub fn record_play(&mut self, uri: &str) {
        self.total_plays = self.total_plays.saturating_add(1);
        if let Some(entry) = self.tracks.get_mut(uri) {
            entry.plays = entry.plays.saturating_add(1);
        }
    }

    pub fn current_streak(&self, today: u64) -> u64 {
        if self.active_days.is_empty() {
            return 0;
        }
        let mut set: Vec<u64> = self.active_days.clone();
        set.sort_unstable();
        set.dedup();
        let last = *set.last().unwrap_or(&0);
        if today > last + 1 {
            return 0;
        }
        let mut streak = 0u64;
        let mut expected = last;
        for &d in set.iter().rev() {
            if d == expected {
                streak += 1;
                if expected == 0 {
                    break;
                }
                expected -= 1;
            } else {
                break;
            }
        }
        streak
    }

    pub fn top_tracks(&self, limit: usize) -> Vec<(&TrackStat, u64)> {
        let mut list: Vec<(&TrackStat, u64)> = self
            .tracks
            .values()
            .filter(|t| !t.title.is_empty() && t.listened_ms > 0)
            .map(|t| (t, t.listened_ms))
            .collect();
        list.sort_by(|a, b| b.1.cmp(&a.1));
        list.truncate(limit);
        list
    }

    pub fn top_artists(&self, limit: usize) -> Vec<(String, u64)> {
        let mut map: HashMap<String, u64> = HashMap::new();
        for t in self.tracks.values() {
            let primary = t
                .artist
                .split(',')
                .next()
                .map(str::trim)
                .filter(|s| !s.is_empty());
            if let Some(name) = primary {
                *map.entry(name.to_string()).or_insert(0) += t.listened_ms;
            }
        }
        let mut list: Vec<(String, u64)> = map.into_iter().collect();
        list.sort_by(|a, b| b.1.cmp(&a.1));
        list.truncate(limit);
        list
    }

    pub fn unique_artists(&self) -> usize {
        self.tracks
            .values()
            .filter_map(|t| t.artist.split(',').next().map(str::trim))
            .filter(|s| !s.is_empty())
            .collect::<std::collections::HashSet<_>>()
            .len()
    }
}

impl Default for StatsTracker {
    fn default() -> Self {
        Self {
            data: ListeningStats::default(),
            last_tick: None,
            last_save: Instant::now(),
            active_uri: String::new(),
            session_ms: 0,
            counted_this_session: false,
            dirty: false,
        }
    }
}

impl StatsTracker {
    pub fn load() -> Self {
        Self {
            data: load_from(&stats_path()),
            last_tick: None,
            last_save: Instant::now(),
            active_uri: String::new(),
            session_ms: 0,
            counted_this_session: false,
            dirty: false,
        }
    }

    pub fn tick(&mut self, state: &PlayerState) {
        let now = Instant::now();
        let dt_ms = self
            .last_tick
            .replace(now)
            .map(|prev| now.duration_since(prev).as_millis() as u64)
            .unwrap_or(0);

        let Some(track) = state.now_playing.as_ref().filter(|t| t.narration.is_none()) else {
            self.active_uri.clear();
            self.session_ms = 0;
            self.counted_this_session = false;
            return;
        };
        if !state.is_playing() {
            return;
        }
        if self.active_uri != track.uri {
            self.active_uri = track.uri.clone();
            self.session_ms = 0;
            self.counted_this_session = false;
        }
        if dt_ms == 0 {
            return;
        }
        let clamped = dt_ms.min(MAX_TICK_MS);
        let album = track
            .album
            .as_ref()
            .map(|a| a.name.as_str())
            .unwrap_or("");
        self.data.record_delta(
            &track.uri,
            &track.title,
            &track.artist_names,
            album,
            clamped,
            now_unix_secs(),
        );
        self.session_ms = self.session_ms.saturating_add(clamped);
        let threshold = if track.duration_ms > 0 {
            PLAY_COUNT_THRESHOLD_MS.min(track.duration_ms / 2).max(1_000)
        } else {
            PLAY_COUNT_THRESHOLD_MS
        };
        if !self.counted_this_session && self.session_ms >= threshold {
            self.data.record_play(&track.uri);
            self.counted_this_session = true;
        }
        self.dirty = true;
        if self.last_save.elapsed().as_secs() >= SAVE_INTERVAL_SECS {
            self.save();
        }
    }

    pub fn save(&mut self) {
        if self.dirty {
            save_to(&stats_path(), &self.data);
            self.dirty = false;
            self.last_save = Instant::now();
        }
    }

    pub fn reset(&mut self) {
        self.data = ListeningStats::default();
        self.session_ms = 0;
        self.counted_this_session = false;
        self.dirty = false;
        save_to(&stats_path(), &self.data);
        self.last_save = Instant::now();
    }

    pub fn snapshot(&self) -> &ListeningStats {
        &self.data
    }
}

fn format_minutes(ms: u64) -> String {
    let total_mins = ms / 60_000;
    if total_mins >= 60 {
        format!("{}h {}m", total_mins / 60, total_mins % 60)
    } else {
        format!("{total_mins}m")
    }
}

/// Builds a snapshot request for exporting the Live Wrapped share card PNG.
pub fn wrapped_request(tracker: &StatsTracker) -> lyric_card::WrappedRequest {
    let s = tracker.snapshot();
    let theme = css::active();
    lyric_card::WrappedRequest {
        total_time: format_minutes(s.total_ms),
        total_plays: s.total_plays,
        streak_days: s.current_streak(day_index(now_unix_secs())),
        unique_artists: s.unique_artists(),
        top_tracks: s
            .top_tracks(5)
            .into_iter()
            .map(|(t, ms)| (t.title.clone(), t.artist.clone(), format_minutes(ms)))
            .collect(),
        top_artists: s
            .top_artists(3)
            .into_iter()
            .map(|(name, ms)| (name, format_minutes(ms)))
            .collect(),
        bg_top: theme.bg_top.unwrap_or(Color::hex(0x111514)),
        bg_bottom: theme.bg_bottom.unwrap_or(Color::hex(0x08090a)),
        accent: accent_color(),
        text_color: text_color(),
        muted_color: muted_color(),
    }
}

/// Renders the Live Wrapped panel inside Settings. Returns `true` when Export Card is clicked.
pub fn panel(ui: &mut Ui, tracker: &mut StatsTracker, exporting: bool) -> bool {
    let mut export_clicked = false;
    let accent = accent_color();
    let muted = muted_color();
    let w = ui.available_width();
    let stats = tracker.snapshot();

    // Summary stat cards (4 columns on wide screens, 2 on narrow)
    let cols = if w >= 540. { 4 } else { 2 };
    let gap = 10.;
    let cw = (w - gap * (cols as f32 - 1.)) / cols as f32;
    let streak = stats.current_streak(day_index(now_unix_secs()));
    let cards = [
        ("Listening", format_minutes(stats.total_ms)),
        ("Plays", stats.total_plays.to_string()),
        ("Streak", format!("{streak}d")),
        ("Artists", stats.unique_artists().to_string()),
    ];
    for chunk in cards.chunks(cols) {
        let a = row(ui, 68.);
        for (i, (lbl, val)) in chunk.iter().enumerate() {
            let b = sub(a, i as f32 * (cw + gap), 0., cw, 68.);
            let mut p = ui.painter();
            p.fill(b, 14., Color::white(0.05));
            p.stroke(b, 14., 1., Color::white(0.08));
            drop(p);
            text(ui, sub(b, 14., 12., cw - 28., 16.), lbl, 11.5, Weight::Medium, muted);
            text(ui, sub(b, 14., 30., cw - 28., 28.), val, 22., Weight::Bold, WHITE);
        }
        ui.space(gap);
    }

    // 24-hour activity heatmap (UTC)
    let max_h = stats.hourly_ms.iter().copied().max().unwrap_or(0).max(1);
    let chart = row(ui, 76.);
    let mut p = ui.painter();
    p.fill(chart, 14., Color::white(0.04));
    p.stroke(chart, 14., 1., Color::white(0.07));
    let inner_w = chart.width() - 28.;
    let step = inner_w / 24.;
    let bar_w = (step - 3.).max(3.);
    for h in 0..24 {
        let frac = (stats.hourly_ms[h] as f32 / max_h as f32).clamp(0., 1.);
        let bh = (frac * 38.).max(if stats.hourly_ms[h] > 0 { 4. } else { 2. });
        let x = chart.left() + 14. + h as f32 * step;
        let y = chart.bottom() - 22. - bh;
        let col = if stats.hourly_ms[h] > 0 {
            accent.fade(0.32 + 0.68 * frac)
        } else {
            Color::white(0.10)
        };
        p.fill(rect(x, y, bar_w, bh), Corner::Capsule, col);
    }
    drop(p);
    text(ui, sub(chart, 14., 54., 60., 16.), "00:00", 10.5, Weight::Regular, muted);
    center(ui, sub(chart, 0., 54., chart.width(), 16.), "24h Activity (UTC)", 10.5, Weight::Medium, muted);
    text(ui, sub(chart, chart.width() - 56., 54., 42., 16.), "23:00", 10.5, Weight::Regular, muted);
    ui.space(10.);

    // Top tracks & top artists
    let tracks = stats.top_tracks(5);
    let artists = stats.top_artists(5);
    if !tracks.is_empty() {
        let top_ms = tracks[0].1.max(1);
        para(ui, tr("Top tracks"));
        for (i, (t, ms)) in tracks.iter().enumerate() {
            let r = row(ui, 34.);
            let frac = (*ms as f32 / top_ms as f32).clamp(0.02, 1.);
            let mut p = ui.painter();
            p.fill(sub(r, 0., 3., r.width() * frac, 28.), 8., accent.fade(0.13));
            drop(p);
            text(
                ui,
                sub(r, 10., 0., 22., 34.),
                &format!("{}", i + 1),
                12.5,
                Weight::Bold,
                accent,
            );
            text(
                ui,
                sub(r, 34., 0., (r.width() - 120.).max(60.), 34.),
                &format!("{} — {}", t.title, t.artist),
                13.,
                Weight::Medium,
                WHITE,
            );
            text(
                ui,
                sub(r, r.width() - 78., 0., 68., 34.),
                &format_minutes(*ms),
                12.,
                Weight::Regular,
                muted,
            );
        }
        ui.space(6.);
    }
    if !artists.is_empty() {
        let top_ms = artists[0].1.max(1);
        para(ui, tr("Top artists"));
        for (i, (name, ms)) in artists.iter().enumerate() {
            let r = row(ui, 32.);
            let frac = (*ms as f32 / top_ms as f32).clamp(0.02, 1.);
            let mut p = ui.painter();
            p.fill(sub(r, 0., 3., r.width() * frac, 26.), 8., Color::white(0.07));
            drop(p);
            text(
                ui,
                sub(r, 10., 0., 22., 32.),
                &format!("{}", i + 1),
                12.5,
                Weight::Bold,
                muted,
            );
            text(
                ui,
                sub(r, 34., 0., (r.width() - 120.).max(60.), 32.),
                name,
                13.,
                Weight::Medium,
                WHITE,
            );
            text(
                ui,
                sub(r, r.width() - 78., 0., 68., 32.),
                &format_minutes(*ms),
                12.,
                Weight::Regular,
                muted,
            );
        }
        ui.space(8.);
    }
    let has_tracks = !tracks.is_empty();
    drop(artists);
    drop(tracks);
    if !has_tracks {
        para(ui, "Play a track to start building your local Live Wrapped stats.");
    } else {
        ui.horizontal(|ui| {
            if action(
                ui,
                if exporting { "Saving card…" } else { "Export Wrapped PNG" },
                Icon::Photo,
                true,
            ) && !exporting
            {
                export_clicked = true;
            }
            if action(ui, "Reset local stats", Icon::Trash, false) {
                tracker.reset();
            }
        });
    }
    export_clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_clamp_play_and_ranking() {
        let mut s = ListeningStats::default();
        let day10 = 10 * 86_400 + 3_600 * 14;
        // Large spike should be clamped to MAX_TICK_MS (5000ms)
        s.record_delta("spotify:track:a", "Song A", "Artist One, Feat", "Album X", 99_999, day10);
        assert_eq!(s.total_ms, MAX_TICK_MS);
        assert_eq!(s.hourly_ms[14], MAX_TICK_MS);

        s.record_delta("spotify:track:b", "Song B", "Artist Two", "Album Y", 4_000, day10 + 86_400);
        s.record_delta("spotify:track:b", "Song B", "Artist Two", "Album Y", 4_000, day10 + 86_400);
        s.record_play("spotify:track:b");

        assert_eq!(s.total_plays, 1);
        assert_eq!(s.unique_artists(), 2);
        assert_eq!(s.current_streak(11), 2);
        assert_eq!(s.current_streak(15), 0);
        assert_eq!(s.top_tracks(1)[0].0.title, "Song B");
        assert_eq!(s.top_artists(1)[0].0, "Artist Two");

        let json = serde_json::to_string(&s).unwrap();
        let back: ListeningStats = serde_json::from_str(&json).unwrap();
        assert_eq!(back.total_ms, s.total_ms);
        assert_eq!(back.total_plays, 1);
    }
}
