#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    Back,
    Forward,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ButtonAction {
    Mouse(MouseButton),
    Disabled,
    DpiCycle,
    DpiPlus,
    DpiMinus,
    ProfileCycle,
    Other(Vec<u8>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    MotionSync,
    Ripple,
    AngleSnap,
    ScrollAntiMistouch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairStatus {
    Waiting,
    Paired,
    Failed,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MouseState {
    pub motion_sync: Option<bool>,
    pub ripple: Option<bool>,
    pub angle_snap: Option<bool>,
    pub scroll_anti_mistouch: Option<bool>,
    pub profile: Option<u8>,
    pub profile_count: u8,
    pub dpi_light: Option<u8>,
    pub buttons: Vec<ButtonAction>,
    pub name: String,
    pub family: String,
    pub firmware: Option<String>,
    pub cid_mid: Option<String>,
    pub battery: Option<u8>,
    pub charging: Option<bool>,
    pub connection: Option<String>,
    pub rate_hz: Option<u32>,
    pub rates_hz: Vec<u32>,
    pub dpi_stages: Vec<u32>,
    pub active_stage: Option<usize>,
    pub dpi_min: u32,
    pub dpi_max: u32,
    pub dpi_step: u32,
    pub lod_mm: Option<f32>,
    pub debounce_ms: Option<u32>,
    pub sleep_s: Option<u32>,
    pub sensor_mode: Option<u8>,
}

pub trait MouseDriver {
    fn read_all(&mut self) -> Result<MouseState, String>;
    fn set_rate(&mut self, hz: u32) -> Result<(), String>;
    fn set_dpi_stages(&mut self, stages: &[u32], active: usize) -> Result<(), String>;
    fn set_lod(&mut self, mm: f32) -> Result<(), String>;
    fn set_debounce(&mut self, ms: u32) -> Result<(), String>;
    fn set_sleep(&mut self, seconds: u32) -> Result<(), String>;
    fn set_sensor_mode(&mut self, mode: u8) -> Result<(), String>;
    fn set_toggle(&mut self, _which: Toggle, _on: bool) -> Result<(), String> {
        Err("not supported on this mouse".into())
    }
    fn set_profile(&mut self, _index: u8) -> Result<(), String> {
        Err("not supported on this mouse".into())
    }
    fn set_dpi_light(&mut self, _mode: u8) -> Result<(), String> {
        Err("not supported on this mouse".into())
    }
    fn set_button(&mut self, _index: usize, _action: &ButtonAction) -> Result<(), String> {
        Err("not supported on this mouse".into())
    }
    fn pair_start(&mut self) -> Result<(), String> {
        Err("not supported on this mouse".into())
    }
    fn pair_status(&mut self) -> Result<PairStatus, String> {
        Err("not supported on this mouse".into())
    }
    fn factory_reset(&mut self) -> Result<(), String> {
        Err("not supported on this mouse".into())
    }
}

pub fn connect(hid: Box<dyn crate::hid::Hid>, resolved: &crate::registry::Resolved) -> Result<Box<dyn MouseDriver>, String> {
    match resolved.family {
        crate::registry::Family::Compx => Ok(Box::new(crate::compx::CompxDriver::new(hid, resolved))),
        crate::registry::Family::Bitmouse => Ok(Box::new(crate::bitmouse::BitmouseDriver::new(hid, resolved))),
    }
}
