use crate::hid::{DeviceInfo, Hid};
use std::collections::VecDeque;

pub struct MockHid {
    pub info: DeviceInfo,
    pub sent: Vec<Vec<u8>>,
    pub replies: VecDeque<Vec<u8>>,
    pub responder: Option<Box<dyn FnMut(&[u8]) -> Option<Vec<u8>> + Send>>,
}

impl MockHid {
    pub fn new(report_id: u8, len: usize) -> Self {
        MockHid {
            info: DeviceInfo {
                path: "mock".into(),
                vid: 0x373B,
                pid: 0x0000,
                usage_page: 0xFF05,
                usage: 1,
                product: "mock".into(),
                report_id,
                in_len: len,
                out_len: len,
            },
            sent: Vec::new(),
            replies: VecDeque::new(),
            responder: None,
        }
    }
}

impl Hid for MockHid {
    fn info(&self) -> &DeviceInfo {
        &self.info
    }

    fn write(&mut self, report: &[u8]) -> Result<(), String> {
        self.sent.push(report.to_vec());
        if let Some(f) = self.responder.as_mut() {
            if let Some(r) = f(report) {
                self.replies.push_back(r);
            }
        }
        Ok(())
    }

    fn read(&mut self, _timeout_ms: u32) -> Result<Option<Vec<u8>>, String> {
        Ok(self.replies.pop_front())
    }
}
