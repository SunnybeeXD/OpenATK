use crate::driver::{ButtonAction, MouseButton, PairStatus};

pub const DEBOUNCE: [(u32, &str); 7] = [(0, "Off"), (1, "1 ms"), (2, "2 ms"), (4, "4 ms"), (8, "8 ms"), (15, "15 ms"), (20, "20 ms")];
pub const SLEEP: [(u32, &str); 8] = [(30, "30 sec"), (60, "1 min"), (120, "2 min"), (180, "3 min"), (300, "5 min"), (1200, "20 min"), (1500, "25 min"), (1800, "30 min")];
pub const SENSOR_MODES: [(u8, &str); 3] = [(0, "Basic"), (4, "Competitive"), (5, "Competitive Max")];

pub const LIGHT_MODES: [(u8, &str); 3] = [(0, "Off"), (1, "Steady"), (2, "Breathing")];
pub const CUSTOM_LABEL: &str = "Custom (kept as is)";

pub fn action_options() -> Vec<(&'static str, ButtonAction)> {
    vec![
        ("Left click", ButtonAction::Mouse(MouseButton::Left)),
        ("Right click", ButtonAction::Mouse(MouseButton::Right)),
        ("Middle click", ButtonAction::Mouse(MouseButton::Middle)),
        ("Back", ButtonAction::Mouse(MouseButton::Back)),
        ("Forward", ButtonAction::Mouse(MouseButton::Forward)),
        ("Disabled", ButtonAction::Disabled),
        ("DPI cycle", ButtonAction::DpiCycle),
        ("DPI +", ButtonAction::DpiPlus),
        ("DPI -", ButtonAction::DpiMinus),
        ("Profile cycle", ButtonAction::ProfileCycle),
    ]
}

pub fn action_label(a: &ButtonAction) -> &'static str {
    action_options().into_iter().find(|(_, o)| o == a).map(|(l, _)| l).unwrap_or(CUSTOM_LABEL)
}

pub fn pair_text(st: PairStatus, secs_left: u32) -> String {
    match st {
        PairStatus::Waiting => format!("Waiting for the mouse, {secs_left} s left"),
        PairStatus::Paired => "Paired.".into(),
        PairStatus::Failed => "No mouse paired. Check it was in pairing mode and try again.".into(),
    }
}

pub const PAIR_REFUSED: &str = "The receiver did not accept the pairing command.";

pub fn rate_label(hz: u32) -> String {
    if hz >= 1000 { format!("{}K", hz / 1000) } else { hz.to_string() }
}

pub fn clamp_dpi(v: u32, min: u32, max: u32, step: u32) -> u32 {
    let step = step.max(1);
    let v = v.clamp(min, max.max(min));
    let r = min + ((v - min) + step / 2) / step * step;
    r.min(max.max(min))
}

pub fn lod_choices(continuous: bool, fixed_07: bool) -> Vec<(f32, &'static str)> {
    if continuous {
        return Vec::new();
    }
    let mut v = Vec::new();
    if fixed_07 {
        v.push((0.7, "0.7 mm"));
    }
    v.push((1.0, "Low · 1 mm"));
    v.push((2.0, "High · 2 mm"));
    v
}

pub fn lod_matches(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

pub fn battery_text(pct: Option<u8>, charging: Option<bool>) -> String {
    match pct {
        Some(p) if charging == Some(true) => format!("{p}% charging"),
        Some(p) => format!("{p}%"),
        None => "Battery unknown".into(),
    }
}

pub fn stages_dirty(edit: &[u32], active: usize, st: &[u32], st_active: Option<usize>) -> bool {
    edit != st || Some(active) != st_active
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions() {
        assert_eq!(action_label(&ButtonAction::DpiPlus), "DPI +");
        assert_eq!(action_label(&ButtonAction::Mouse(MouseButton::Back)), "Back");
        assert_eq!(action_label(&ButtonAction::Other(vec![1])), CUSTOM_LABEL);
        assert_eq!(action_options().len(), 10);
        assert_eq!(pair_text(PairStatus::Waiting, 12), "Waiting for the mouse, 12 s left");
        assert_eq!(pair_text(PairStatus::Paired, 0), "Paired.");
    }

    #[test]
    fn rates() {
        assert_eq!(rate_label(500), "500");
        assert_eq!(rate_label(8000), "8K");
    }

    #[test]
    fn clamp() {
        assert_eq!(clamp_dpi(10, 50, 26000, 50), 50);
        assert_eq!(clamp_dpi(99999, 50, 26000, 50), 26000);
        assert_eq!(clamp_dpi(1210, 50, 26000, 50), 1200);
        assert_eq!(clamp_dpi(1240, 50, 26000, 100), 1250);
        assert_eq!(clamp_dpi(5, 0, 0, 0), 0);
    }

    #[test]
    fn lod() {
        assert!(lod_choices(true, true).is_empty());
        assert_eq!(lod_choices(false, false).len(), 2);
        assert_eq!(lod_choices(false, true)[0].1, "0.7 mm");
        assert!(lod_matches(1.0, 1.02));
    }

    #[test]
    fn diff_and_battery() {
        assert!(!stages_dirty(&[800, 1600], 1, &[800, 1600], Some(1)));
        assert!(stages_dirty(&[800, 1700], 1, &[800, 1600], Some(1)));
        assert!(stages_dirty(&[800], 0, &[800], None));
        assert_eq!(battery_text(Some(80), Some(true)), "80% charging");
        assert_eq!(battery_text(None, None), "Battery unknown");
    }
}
