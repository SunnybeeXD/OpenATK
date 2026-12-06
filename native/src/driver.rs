#[derive(Clone, Debug, Default, PartialEq)]
pub struct MouseState {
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
}

pub fn connect(hid: Box<dyn crate::hid::Hid>, resolved: &crate::registry::Resolved) -> Result<Box<dyn MouseDriver>, String> {
    match resolved.family {
        crate::registry::Family::Compx => Ok(Box::new(crate::compx::CompxDriver::new(hid, resolved))),
        crate::registry::Family::Bitmouse => Ok(Box::new(crate::bitmouse::BitmouseDriver::new(hid, resolved))),
    }
}
