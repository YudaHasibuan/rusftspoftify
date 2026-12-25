//! Smart Focus Timer (Pomodoro + gentle audio auto-fade).
//! Pure local timer with zero external dependencies.
use super::*;
use std::time::{Duration, Instant};

const FADE_SECS: f32 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Phase {
    #[default]
    Idle,
    Focus,
    Break,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Preset {
    pub label: &'static str,
    pub focus_mins: u64,
    pub break_mins: u64,
}

pub const PRESETS: [Preset; 3] = [
    Preset { label: "15 / 3", focus_mins: 15, break_mins: 3 },
    Preset { label: "25 / 5", focus_mins: 25, break_mins: 5 },
    Preset { label: "50 / 10", focus_mins: 50, break_mins: 10 },
];

pub struct FocusTimer {
    pub preset_idx: usize,
    pub phase: Phase,
    pub phase_total_secs: u64,
    ends_at: Option<Instant>,
    saved_volume: Option<f32>,
    pub completed_sessions: u32,
}

impl Default for FocusTimer {
    fn default() -> Self {
        Self {
            preset_idx: 1, // 25 / 5 default
            phase: Phase::Idle,
            phase_total_secs: 25 * 60,
            ends_at: None,
            saved_volume: None,
            completed_sessions: 0,
        }
    }
}

pub enum FocusEvent {
    FadeTo(f32),
    FocusEnded { restore_volume: Option<f32> },
    BreakEnded,
}

pub fn fade_factor(remaining_secs: f32) -> f32 {
    if remaining_secs <= 0.0 {
        0.0
    } else if remaining_secs >= FADE_SECS {
        1.0
    } else {
        (remaining_secs / FADE_SECS).clamp(0.0, 1.0)
    }
}

pub fn format_mm_ss(total_secs: u64) -> String {
    format!("{:02}:{:02}", total_secs / 60, total_secs % 60)
}

impl FocusTimer {
    pub fn preset(&self) -> Preset {
        PRESETS[self.preset_idx.min(PRESETS.len() - 1)]
    }

    pub fn start_focus(&mut self, current_volume: f32) {
        let p = self.preset();
        let secs = p.focus_mins * 60;
        self.phase = Phase::Focus;
        self.phase_total_secs = secs;
        self.ends_at = Some(Instant::now() + Duration::from_secs(secs));
        self.saved_volume = Some(current_volume);
    }

    pub fn stop(&mut self) -> Option<f32> {
        self.phase = Phase::Idle;
        self.ends_at = None;
        self.saved_volume.take()
    }

    pub fn remaining_secs(&self) -> u64 {
        let Some(end) = self.ends_at else {
            return self.preset().focus_mins * 60;
        };
        end.saturating_duration_since(Instant::now()).as_secs()
    }

    pub fn progress(&self) -> f32 {
        if self.phase == Phase::Idle || self.phase_total_secs == 0 {
            return 0.0;
        }
        let rem = self.remaining_secs() as f32;
        (1.0 - rem / self.phase_total_secs as f32).clamp(0.0, 1.0)
    }

    pub fn poll(&mut self) -> Option<FocusEvent> {
        let end = self.ends_at?;
        let now = Instant::now();
        if now >= end {
            match self.phase {
                Phase::Focus => {
                    self.completed_sessions = self.completed_sessions.saturating_add(1);
                    let restore = self.saved_volume.take();
                    let break_secs = self.preset().break_mins * 60;
                    self.phase = Phase::Break;
                    self.phase_total_secs = break_secs;
                    self.ends_at = Some(now + Duration::from_secs(break_secs));
                    return Some(FocusEvent::FocusEnded { restore_volume: restore });
                }
                Phase::Break => {
                    self.phase = Phase::Idle;
                    self.ends_at = None;
                    return Some(FocusEvent::BreakEnded);
                }
                Phase::Idle => {}
            }
        } else if self.phase == Phase::Focus {
            let rem = end.saturating_duration_since(now).as_secs_f32();
            if rem <= FADE_SECS {
                if let Some(base) = self.saved_volume {
                    return Some(FocusEvent::FadeTo(base * fade_factor(rem)));
                }
            }
        }
        None
    }
}

/// Renders the compact Smart Focus Timer panel inside Settings.
pub fn panel(ui: &mut Ui, timer: &mut FocusTimer, current_volume: f32) -> Option<FocusAction> {
    let mut act = None;
    let accent = accent_color();
    let muted = muted_color();

    let labels = PRESETS.map(|p| p.label);
    let sel_row = row(ui, 36.);
    let mut idx = timer.preset_idx.min(PRESETS.len() - 1);
    let changed = ui
        .in_rect("focus-preset", sub(sel_row, 0., 0., sel_row.width().min(300.), 36.), |ui| {
            ui.add(Segmented::new(&mut idx, &labels).width(sel_row.width().min(300.)))
        })
        .changed();
    if changed {
        timer.preset_idx = idx;
        if timer.phase == Phase::Idle {
            timer.phase_total_secs = timer.preset().focus_mins * 60;
        }
    }
    ui.space(8.);

    let box_r = row(ui, 78.);
    let mut p = ui.painter();
    p.fill(box_r, 14., Color::white(0.045));
    p.stroke(box_r, 14., 1., Color::white(0.08));
    let bar = rect(box_r.left() + 16., box_r.bottom() - 16., box_r.width() - 32., 6.);
    p.fill(bar, Corner::Capsule, Color::white(0.10));
    let prog = timer.progress();
    if prog > 0.0 {
        p.fill(
            rect(bar.left(), bar.top(), (bar.width() * prog).max(6.), 6.),
            Corner::Capsule,
            accent,
        );
    }
    drop(p);

    let phase_label = match timer.phase {
        Phase::Idle => "Ready",
        Phase::Focus => "Focusing (auto-fade enabled)",
        Phase::Break => "Break time",
    };
    text(
        ui,
        sub(box_r, 16., 12., box_r.width() - 140., 18.),
        &format!("{}  ·  {} done", phase_label, timer.completed_sessions),
        12.,
        Weight::Medium,
        if timer.phase == Phase::Focus { accent } else { muted },
    );
    text(
        ui,
        sub(box_r, 16., 28., box_r.width() - 140., 30.),
        &format_mm_ss(timer.remaining_secs()),
        26.,
        Weight::Bold,
        WHITE,
    );
    let btn_r = sub(box_r, box_r.width() - 116., 14., 100., 34.);
    if timer.phase == Phase::Idle {
        if pill(ui, "focus-start", btn_r, "Start", Some(Icon::Play), true) {
            timer.start_focus(current_volume);
            act = Some(FocusAction::Started);
        }
    } else if pill(ui, "focus-stop", btn_r, "Stop", Some(Icon::Close), false) {
        let restore = timer.stop();
        act = Some(FocusAction::Stopped(restore));
    }
    act
}

pub enum FocusAction {
    Started,
    Stopped(Option<f32>),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fade_factor_and_format() {
        assert_eq!(fade_factor(0.0), 0.0);
        assert_eq!(fade_factor(4.0), 0.5);
        assert_eq!(fade_factor(12.0), 1.0);
        assert_eq!(format_mm_ss(1500), "25:00");
        assert_eq!(format_mm_ss(65), "01:05");
    }

    #[test]
    fn start_and_stop_restores_volume() {
        let mut t = FocusTimer::default();
        t.start_focus(0.75);
        assert_eq!(t.phase, Phase::Focus);
        assert_eq!(t.stop(), Some(0.75));
        assert_eq!(t.phase, Phase::Idle);
    }
}

