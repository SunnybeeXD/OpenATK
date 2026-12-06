#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceInfo {
    pub path: String,
    pub vid: u16,
    pub pid: u16,
    pub usage_page: u16,
    pub usage: u16,
    pub product: String,
    pub report_id: u8,
    pub in_len: usize,
    pub out_len: usize,
}

pub trait Hid: Send {
    fn info(&self) -> &DeviceInfo;
    fn write(&mut self, report: &[u8]) -> Result<(), String>;
    fn read(&mut self, timeout_ms: u32) -> Result<Option<Vec<u8>>, String>;
}

#[cfg(windows)]
pub use crate::hid_windows::{enumerate, open};

#[cfg(not(windows))]
pub fn enumerate() -> Vec<DeviceInfo> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn open(_: &DeviceInfo) -> Result<Box<dyn Hid>, String> {
    Err("HID access is only implemented on Windows".into())
}
