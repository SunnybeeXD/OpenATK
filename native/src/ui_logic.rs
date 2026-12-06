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

pub const KB_EFFECTS: [(u8, &str); 23] = [
    (0, "Close"),
    (1, "Customization"),
    (2, "Single Color Constant"),
    (3, "Focus"),
    (4, "Up-Down Rainbow"),
    (5, "Left-Right Rainbow"),
    (6, "Monochrome Breath"),
    (7, "Fluttering Ribbons"),
    (8, "Laser"),
    (9, "Pinwheel"),
    (11, "Vortex"),
    (13, "Spectral Cycle"),
    (14, "Streamer"),
    (19, "Colorful Swirls"),
    (23, "Double Vortex"),
    (25, "Christmas"),
    (26, "Spectrum Breathing"),
    (28, "Spectrum Float"),
    (30, "Digital Rain"),
    (31, "Single Light Up"),
    (36, "Crucifix"),
    (39, "Fingertip Ripple"),
    (41, "Fingertip Rainbow"),
];
pub const KB_SLEEP: [(u8, &str); 6] = [(1, "1min"), (3, "3min"), (5, "5min"), (10, "10min"), (30, "30min"), (0, "Never")];
pub const KB_USAGE_PAGE: u16 = 0xFF60;
pub const KB_NAME_MAX: usize = 16;

pub fn is_keyboard(usage_page: u16) -> bool {
    usage_page == KB_USAGE_PAGE
}

pub fn device_tag(usage_page: u16) -> &'static str {
    if is_keyboard(usage_page) { "KEYBOARD" } else { "MOUSE" }
}

pub fn effect_label(id: u8) -> String {
    KB_EFFECTS.iter().find(|e| e.0 == id).map(|e| e.1.to_string()).unwrap_or_else(|| format!("Effect {id}"))
}

pub fn effect_choices(current: u8) -> Vec<(u8, String)> {
    let mut v: Vec<_> = KB_EFFECTS.iter().map(|&(i, l)| (i, l.to_string())).collect();
    if !KB_EFFECTS.iter().any(|e| e.0 == current) {
        v.push((current, effect_label(current)));
    }
    v
}

pub fn clamp_mm(v: f32, min: f32, max: f32, step: f32) -> f32 {
    let max = max.max(min);
    let v = v.clamp(min, max);
    let r = if step > 0.0 { min + ((v - min) / step).round() * step } else { v };
    ((r.min(max)) * 1000.0).round() / 1000.0
}

pub fn profile_label(index: usize, name: Option<&str>) -> String {
    match name.map(str::trim).filter(|n| !n.is_empty()) {
        Some(n) => format!("Profile {}: {}", index + 1, n),
        None => format!("Profile {}", index + 1),
    }
}

pub fn keycode_label(code: u16) -> String {
    if (0x51..=0x5F).contains(&(code >> 8)) {
        return "Win Fn".into();
    }
    if code >> 8 != 0 {
        return "Key".into();
    }
    let l = |s: &str| s.to_string();
    match code as u8 {
        c @ 0x04..=0x1D => ((b'A' + c - 4) as char).to_string(),
        c @ 0x1E..=0x26 => ((b'1' + c - 0x1E) as char).to_string(),
        0x27 => l("0"),
        0x28 => l("Enter"),
        0x29 => l("Esc"),
        0x2A => l("Back Space"),
        0x2B => l("Tab"),
        0x2C => l("Space"),
        0x2D => l("-"),
        0x2E => l("="),
        0x2F => l("["),
        0x30 => l("]"),
        0x31 | 0x32 => l("\\"),
        0x33 => l(";"),
        0x34 => l("'"),
        0x35 => l("`"),
        0x36 => l(","),
        0x37 => l("."),
        0x38 => l("/"),
        0x39 => l("Caps Lock"),
        c @ 0x3A..=0x45 => format!("F{}", c - 0x39),
        0x46 => l("PrtSc"),
        0x47 => l("ScrLk"),
        0x48 => l("Pause"),
        0x49 => l("Ins"),
        0x4A => l("Home"),
        0x4B => l("PgUp"),
        0x4C => l("Del"),
        0x4D => l("End"),
        0x4E => l("PgDn"),
        0x4F => l("Right"),
        0x50 => l("Left"),
        0x51 => l("Down"),
        0x52 => l("Up"),
        0xE0 | 0xE4 => l("Ctrl"),
        0xE1 | 0xE5 => l("Shift"),
        0xE2 | 0xE6 => l("Alt"),
        0xE3 | 0xE7 => l("Win"),
        _ => l("Key"),
    }
}

pub fn clamp_name(s: &str) -> String {
    s.chars().take(KB_NAME_MAX).collect()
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

    #[test]
    fn key_labels() {
        assert_eq!(keycode_label(0x04), "A");
        assert_eq!(keycode_label(0x1D), "Z");
        assert_eq!(keycode_label(0x1E), "1");
        assert_eq!(keycode_label(0x26), "9");
        assert_eq!(keycode_label(0x27), "0");
        assert_eq!(keycode_label(0x29), "Esc");
        assert_eq!(keycode_label(0x2A), "Back Space");
        assert_eq!(keycode_label(0x39), "Caps Lock");
        assert_eq!(keycode_label(0x3A), "F1");
        assert_eq!(keycode_label(0x45), "F12");
        assert_eq!(keycode_label(0x52), "Up");
        assert_eq!(keycode_label(0xE1), "Shift");
        assert_eq!(keycode_label(0xE3), "Win");
        assert_eq!(keycode_label(0x5100), "Win Fn");
        assert_eq!(keycode_label(0x5F04), "Win Fn");
        assert_eq!(keycode_label(0x0104), "Key");
        assert_eq!(keycode_label(0xFE), "Key");
    }

    #[test]
    fn keyboard_logic() {
        assert_eq!(KB_EFFECTS.len(), 23);
        assert_eq!(effect_label(6), "Monochrome Breath");
        assert_eq!(effect_label(10), "Effect 10");
        assert_eq!(effect_choices(6).len(), 23);
        assert_eq!(effect_choices(10).len(), 24);
        assert_eq!(KB_SLEEP[5], (0, "Never"));
        assert_eq!(device_tag(0xFF60), "KEYBOARD");
        assert_eq!(device_tag(0xFF05), "MOUSE");
        assert_eq!(clamp_mm(0.0, 0.1, 3.4, 0.01), 0.1);
        assert_eq!(clamp_mm(9.0, 0.1, 3.4, 0.01), 3.4);
        assert_eq!(clamp_mm(1.504, 0.1, 3.4, 0.01), 1.5);
        assert_eq!(clamp_mm(0.7, 0.0, 0.0, 0.0), 0.0);
        assert_eq!(profile_label(0, Some("Work")), "Profile 1: Work");
        assert_eq!(profile_label(2, Some("  ")), "Profile 3");
        assert_eq!(profile_label(1, None), "Profile 2");
        assert_eq!(clamp_name("abcdefghijklmnopqrs").chars().count(), 16);
    }
}
