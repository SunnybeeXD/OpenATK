use crate::hid::Hid;
use crate::kb_registry::KbModel;
use std::time::{Duration, Instant};

const SIZE: usize = 32;
const CUSTOM: u8 = 0x96;
const TIMEOUT: Duration = Duration::from_millis(1200);
const TRIES: usize = 3;
const CMD_PROTOCOL: u8 = 0x01;
const CMD_GET: u8 = 0x02;
const CMD_SET: u8 = 0x03;
const CMD_RESET_KEYMAP: u8 = 0x06;
const CMD_LIGHT_SET: u8 = 0x07;
const CMD_LIGHT_GET: u8 = 0x08;
const CMD_KEYMAP: u8 = 0x12;
const CH_FIRMWARE: u8 = 0x00;
const CH_TRAVEL_KEY: u8 = 0x03;
const CH_RT_KEY: u8 = 0x07;
const CH_DEAD_ZONE: u8 = 0x0B;
const CH_RESET_ALL: u8 = 0x15;
const CH_CAL_START: u8 = 0x18;
const CH_CAL_FINISH: u8 = 0x19;
const CH_PROFILE: u8 = 0x23;
const CH_TRAVEL_INFO: u8 = 0x24;
const CH_SLEEP: u8 = 0x26;
const CH_CAL_AUTO: u8 = 0x29;
const CH_STORAGE: u8 = 0x49;
const LIGHT_INFO: u8 = 0x41;
const STORAGE_GLOBAL: u8 = 0x21;
const NAME_BASE: u16 = 22;
const NAME_LEN: usize = 64;
const NAME_SLOTS: u8 = 4;
const NAME_MAX_CHARS: usize = 16;
const STORAGE_WRITE_CHUNK: usize = 24;
const STORAGE_READ_CHUNK: usize = 23;
const STORAGE_ERRORS: [u8; 4] = [1, 2, 3, 16];
const KEYMAP_CHUNK: usize = 28;
const THREE_SLOT_MODELS: [&str; 4] = ["ATK68 RX", "ATK x QK Hex80", "Hex80 V2", "ATK x QK Hex80 Babysbreath"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyboardState {
    pub name: String,
    pub rows: u8,
    pub cols: u8,
    pub key_count: usize,
    pub protocol: Option<u16>,
    pub firmware: Option<String>,
    pub travel_min: Option<f32>,
    pub travel_max: Option<f32>,
    pub travel_step: Option<f32>,
    pub rt_min: Option<f32>,
    pub rt_max: Option<f32>,
    pub rt_step: Option<f32>,
    pub dead_zone_top: Option<f32>,
    pub dead_zone_bottom: Option<f32>,
    pub light_effect: Option<u8>,
    pub light_speed: Option<u8>,
    pub light_rgb: Option<[u8; 3]>,
    pub light_brightness: Option<u8>,
    pub light_colorful: Option<bool>,
    pub sleep_minutes: Option<u8>,
    pub profile: Option<u8>,
    pub profile_count: u8,
    pub sample_actuation_mm: Option<f32>,
    pub sample_rt_on: Option<bool>,
    pub sample_rt_press_mm: Option<f32>,
    pub sample_rt_release_mm: Option<f32>,
    pub auto_calibration: Option<bool>,
    pub read_errors: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyInfo {
    pub row: u8,
    pub col: u8,
    pub keycode: u16,
    pub travel_mm: f32,
    pub rt_on: bool,
    pub press_mm: f32,
    pub release_mm: f32,
}

pub trait KeyboardDriver {
    fn read_all(&mut self) -> Result<KeyboardState, String>;
    fn set_back_light(&mut self, effect: u8, speed: u8, rgb: [u8; 3], brightness: u8) -> Result<(), String>;
    fn set_sleep_minutes(&mut self, minutes: u8) -> Result<(), String>;
    fn set_profile(&mut self, index: u8) -> Result<(), String>;
    fn read_profile_name(&mut self, index: u8) -> Result<String, String>;
    fn rename_profile(&mut self, index: u8, name: &str) -> Result<(), String>;
    fn set_actuation_all(&mut self, mm: f32) -> Result<usize, String>;
    fn set_rapid_trigger_all(&mut self, on: bool, press_mm: f32, release_mm: f32) -> Result<usize, String>;
    fn read_keys(&mut self) -> Result<Vec<KeyInfo>, String>;
    fn set_keys(&mut self, keys: &[(u8, u8)], travel_mm: Option<f32>, rt: Option<(bool, f32, f32)>) -> Result<usize, String>;
    fn set_dead_zone(&mut self, mm_top: f32, mm_bottom: f32) -> Result<(), String>;
    fn calibration_start(&mut self) -> Result<(), String>;
    fn calibration_finish(&mut self) -> Result<(), String>;
    fn set_auto_calibration(&mut self, on: bool) -> Result<(), String>;
    fn reset_keymap(&mut self) -> Result<(), String>;
    fn reset_device(&mut self) -> Result<(), String>;
}

pub fn frame(cmd: u8, args: &[u8]) -> Vec<u8> {
    let mut b = vec![0u8; SIZE];
    b[0] = cmd;
    for (i, v) in args.iter().take(SIZE - 1).enumerate() {
        b[1 + i] = *v;
    }
    b
}

pub fn matches(sent: &[u8], got: &[u8]) -> bool {
    if got.is_empty() || sent[0] != got[0] {
        return false;
    }
    if sent[0] != CMD_GET && sent[0] != CMD_SET {
        return true;
    }
    if got.len() < 2 || sent[1] != got[1] {
        return false;
    }
    if sent[1] != CUSTOM {
        return true;
    }
    got.len() > 2 && sent[2] == got[2]
}

fn at(r: &[u8], i: usize) -> u8 {
    r.get(i).copied().unwrap_or(0)
}

fn be(r: &[u8], i: usize) -> u16 {
    (at(r, i) as u16) << 8 | at(r, i + 1) as u16
}

fn mm_of(r: &[u8], i: usize) -> f32 {
    be(r, i) as f32 / 1000.0
}

fn wire_mm(v: f32) -> [u8; 2] {
    let n = (v * 1000.0).round() as u16;
    [(n >> 8) as u8, (n & 0xFF) as u8]
}

fn in_range(v: f32, lo: f32, hi: f32, what: &str) -> Result<(), String> {
    if v.is_finite() && v >= lo - 1e-4 && v <= hi + 1e-4 {
        Ok(())
    } else {
        Err(format!("{} must be between {} and {} mm", what, lo, hi))
    }
}

pub struct Keyboard {
    hid: Box<dyn Hid>,
    model: KbModel,
    colorful: u8,
    travel_range: (f32, f32),
    rt_range: (f32, f32),
    live: Option<Vec<(u8, u8)>>,
    keymap: Option<Vec<u8>>,
}

impl Keyboard {
    pub fn new(hid: Box<dyn Hid>, model: KbModel) -> Self {
        Keyboard { hid, model, colorful: 0, travel_range: (0.1, 3.4), rt_range: (0.001, 3.4), live: None, keymap: None }
    }

    fn xfer(&mut self, req: &[u8]) -> Result<Vec<u8>, String> {
        let mut last = "timeout".to_string();
        for _ in 0..TRIES {
            if let Err(e) = self.hid.write(req) {
                last = e;
                continue;
            }
            let start = Instant::now();
            loop {
                let left = TIMEOUT.saturating_sub(start.elapsed());
                if left.is_zero() {
                    last = "timeout".into();
                    break;
                }
                match self.hid.read(left.as_millis().max(1) as u32) {
                    Ok(Some(r)) if matches(req, &r) => return Ok(r),
                    Ok(Some(_)) => {}
                    Ok(None) => {
                        last = "timeout".into();
                        break;
                    }
                    Err(e) => {
                        last = e;
                        break;
                    }
                }
            }
        }
        Err(last)
    }

    fn get(&mut self, ch: u8, extra: &[u8]) -> Result<Vec<u8>, String> {
        let mut a = vec![CUSTOM, ch];
        a.extend_from_slice(extra);
        self.xfer(&frame(CMD_GET, &a))
    }

    fn set(&mut self, ch: u8, data: &[u8]) -> Result<Vec<u8>, String> {
        let mut a = vec![CUSTOM, ch];
        a.extend_from_slice(data);
        self.xfer(&frame(CMD_SET, &a))
    }

    fn keymap(&mut self) -> Result<Vec<u8>, String> {
        if let Some(k) = &self.keymap {
            return Ok(k.clone());
        }
        let total = self.model.rows as usize * self.model.cols as usize * 2;
        let mut buf = Vec::with_capacity(total);
        let mut off = 0;
        while off < total {
            let len = KEYMAP_CHUNK.min(total - off);
            let r = self.xfer(&frame(CMD_KEYMAP, &[(off >> 8) as u8, (off & 0xFF) as u8, len as u8]))?;
            if r.len() < 4 + len {
                return Err("short keymap reply".into());
            }
            buf.extend_from_slice(&r[4..4 + len]);
            off += len;
        }
        self.keymap = Some(buf.clone());
        Ok(buf)
    }

    fn live_keys(&mut self) -> Result<Vec<(u8, u8)>, String> {
        if let Some(k) = &self.live {
            return Ok(k.clone());
        }
        let buf = self.keymap()?;
        let (rows, cols) = (self.model.rows as usize, self.model.cols as usize);
        let all: Vec<(u8, u8)> = (0..rows * cols).map(|i| ((i / cols) as u8, (i % cols) as u8)).collect();
        let live: Vec<(u8, u8)> = all
            .iter()
            .enumerate()
            .filter(|(i, _)| buf[2 * i] != 0 || buf[2 * i + 1] != 0)
            .map(|(_, p)| *p)
            .collect();
        let keys = if live.is_empty() { all } else { live };
        self.live = Some(keys.clone());
        Ok(keys)
    }

    fn storage_args(op: u8, off: u16, len: usize) -> Vec<u8> {
        vec![CUSTOM, CH_STORAGE, op, (off >> 8) as u8, (off & 0xFF) as u8, len as u8, 0]
    }

    fn name_offset(index: u8) -> Result<u16, String> {
        if index >= NAME_SLOTS {
            return Err(format!("profile index must be 0 to {}", NAME_SLOTS - 1));
        }
        Ok(NAME_BASE + NAME_LEN as u16 * index as u16)
    }

    pub fn profile_count(&self) -> u8 {
        if THREE_SLOT_MODELS.contains(&self.model.name.as_str()) {
            3
        } else {
            4
        }
    }
}

impl KeyboardDriver for Keyboard {
    fn read_all(&mut self) -> Result<KeyboardState, String> {
        let mut s = KeyboardState {
            name: self.model.name.clone(),
            rows: self.model.rows,
            cols: self.model.cols,
            key_count: self.model.rows as usize * self.model.cols as usize,
            profile_count: self.profile_count(),
            ..Default::default()
        };
        let mut ok = 0;
        let note = |s: &mut KeyboardState, what: &str, e: String| s.read_errors.push(format!("{}: {}", what, e));

        match self.xfer(&frame(CMD_PROTOCOL, &[])) {
            Ok(r) => {
                s.protocol = Some(be(&r, 1));
                ok += 1;
            }
            Err(e) => note(&mut s, "protocol", e),
        }
        match self.get(CH_FIRMWARE, &[]) {
            Ok(r) => {
                s.firmware = Some(format!("{:x}.{:02x}", at(&r, 5), at(&r, 6)));
                ok += 1;
            }
            Err(e) => note(&mut s, "firmware", e),
        }
        match self.get(CH_TRAVEL_INFO, &[]) {
            Ok(r) => {
                s.travel_max = Some(mm_of(&r, 3));
                s.travel_min = Some(mm_of(&r, 5));
                s.travel_step = Some(mm_of(&r, 7));
                s.rt_max = Some(mm_of(&r, 9));
                s.rt_min = Some(mm_of(&r, 11));
                s.rt_step = Some(mm_of(&r, 13));
                self.travel_range = (mm_of(&r, 5), mm_of(&r, 3));
                self.rt_range = (mm_of(&r, 11), mm_of(&r, 9));
                ok += 1;
            }
            Err(e) => note(&mut s, "travel info", e),
        }
        if ok == 0 {
            return Err(s.read_errors.join("; "));
        }
        match self.get(CH_DEAD_ZONE, &[]) {
            Ok(r) => {
                s.dead_zone_top = Some(mm_of(&r, 3));
                s.dead_zone_bottom = Some(mm_of(&r, 5));
            }
            Err(e) => note(&mut s, "dead zone", e),
        }
        match self.xfer(&frame(CMD_LIGHT_GET, &[LIGHT_INFO])) {
            Ok(r) => {
                s.light_effect = Some(at(&r, 2));
                s.light_speed = Some(at(&r, 4));
                s.light_rgb = Some([at(&r, 5), at(&r, 6), at(&r, 7)]);
                s.light_brightness = Some(at(&r, 8));
                s.light_colorful = Some(at(&r, 9) != 0);
                self.colorful = (at(&r, 9) != 0) as u8;
            }
            Err(e) => note(&mut s, "lighting", e),
        }
        match self.get(CH_SLEEP, &[]) {
            Ok(r) => s.sleep_minutes = Some(at(&r, 3)),
            Err(e) => note(&mut s, "sleep", e),
        }
        match self.get(CH_PROFILE, &[]) {
            Ok(r) => s.profile = Some(at(&r, 3)),
            Err(e) => note(&mut s, "profile", e),
        }
        match self.get(CH_CAL_AUTO, &[]) {
            Ok(r) if at(&r, 3) <= 1 => s.auto_calibration = Some(at(&r, 3) == 0),
            Ok(_) => note(&mut s, "calibration", "unexpected reply".into()),
            Err(e) => note(&mut s, "calibration", e),
        }
        match self.get(CH_TRAVEL_KEY, &[0, 0]) {
            Ok(r) => s.sample_actuation_mm = Some(mm_of(&r, 5)),
            Err(e) => note(&mut s, "key travel", e),
        }
        match self.get(CH_RT_KEY, &[0, 0]) {
            Ok(r) => {
                s.sample_rt_on = Some(at(&r, 5) != 0);
                s.sample_rt_release_mm = Some(mm_of(&r, 6));
                s.sample_rt_press_mm = Some(mm_of(&r, 8));
            }
            Err(e) => note(&mut s, "key rapid trigger", e),
        }
        Ok(s)
    }

    fn set_back_light(&mut self, effect: u8, speed: u8, rgb: [u8; 3], brightness: u8) -> Result<(), String> {
        if brightness > 100 {
            return Err("brightness must be 0 to 100".into());
        }
        let f = frame(
            CMD_LIGHT_SET,
            &[LIGHT_INFO, effect, 0, speed, rgb[0], rgb[1], rgb[2], brightness, self.colorful],
        );
        self.xfer(&f).map(|_| ())
    }

    fn set_sleep_minutes(&mut self, minutes: u8) -> Result<(), String> {
        self.set(CH_SLEEP, &[minutes]).map(|_| ())
    }

    fn set_profile(&mut self, index: u8) -> Result<(), String> {
        if index >= self.profile_count() {
            return Err(format!("profile must be 0 to {}", self.profile_count() - 1));
        }
        self.set(CH_PROFILE, &[index]).map(|_| ())
    }

    fn read_profile_name(&mut self, index: u8) -> Result<String, String> {
        let base = Self::name_offset(index)?;
        let mut out = Vec::with_capacity(NAME_LEN);
        let mut off = 0;
        while off < NAME_LEN {
            let len = STORAGE_READ_CHUNK.min(NAME_LEN - off);
            let r = self.xfer(&frame(CMD_GET, &Self::storage_args(STORAGE_GLOBAL, base + off as u16, len)))?;
            if at(&r, 8) != 0 {
                return Err(format!("storage read failed (code {})", at(&r, 8)));
            }
            if r.len() < 9 + len {
                return Err("short storage reply".into());
            }
            out.extend_from_slice(&r[9..9 + len]);
            off += len;
        }
        let end = out.iter().position(|b| *b == 0).unwrap_or(out.len());
        Ok(String::from_utf8_lossy(&out[..end]).into_owned())
    }

    fn rename_profile(&mut self, index: u8, name: &str) -> Result<(), String> {
        let base = Self::name_offset(index)?;
        if name.chars().count() > NAME_MAX_CHARS {
            return Err(format!("name is longer than {} characters", NAME_MAX_CHARS));
        }
        if name.len() > NAME_LEN {
            return Err(format!("name is longer than {} bytes", NAME_LEN));
        }
        let mut data = vec![0u8; NAME_LEN];
        data[..name.len()].copy_from_slice(name.as_bytes());
        for (n, chunk) in data.chunks(STORAGE_WRITE_CHUNK).enumerate() {
            let off = base + (n * STORAGE_WRITE_CHUNK) as u16;
            let mut a = Self::storage_args(STORAGE_GLOBAL, off, chunk.len());
            a.extend_from_slice(chunk);
            let r = self.xfer(&frame(CMD_SET, &a))?;
            if STORAGE_ERRORS.contains(&at(&r, 8)) {
                return Err(format!("storage write failed (code {})", at(&r, 8)));
            }
        }
        Ok(())
    }

    fn set_actuation_all(&mut self, mm: f32) -> Result<usize, String> {
        in_range(mm, self.travel_range.0, self.travel_range.1, "actuation")?;
        let keys = self.live_keys()?;
        let v = wire_mm(mm);
        for (r, c) in &keys {
            self.set(CH_TRAVEL_KEY, &[*r, *c, v[0], v[1]])?;
        }
        Ok(keys.len())
    }

    fn set_rapid_trigger_all(&mut self, on: bool, press_mm: f32, release_mm: f32) -> Result<usize, String> {
        if on {
            in_range(press_mm, self.rt_range.0, self.rt_range.1, "press")?;
            in_range(release_mm, self.rt_range.0, self.rt_range.1, "release")?;
        }
        let keys = self.live_keys()?;
        let (p, l) = (wire_mm(press_mm), wire_mm(release_mm));
        for (r, c) in &keys {
            self.set(CH_RT_KEY, &[*r, *c, on as u8, l[0], l[1], p[0], p[1]])?;
        }
        Ok(keys.len())
    }

    fn read_keys(&mut self) -> Result<Vec<KeyInfo>, String> {
        let keys = self.live_keys()?;
        let map = self.keymap()?;
        let cols = self.model.cols as usize;
        let blank = map.iter().all(|b| *b == 0);
        let (mut ok, mut last) = (0, String::new());
        let mut out = Vec::with_capacity(keys.len());
        for (r, c) in keys {
            let i = (r as usize * cols + c as usize) * 2;
            let code = if blank { 0x29 } else { be(&map, i) };
            let mut k = KeyInfo { row: r, col: c, keycode: code, ..Default::default() };
            match self.get(CH_TRAVEL_KEY, &[r, c]) {
                Ok(v) => {
                    k.travel_mm = mm_of(&v, 5);
                    ok += 1;
                }
                Err(e) => last = e,
            }
            match self.get(CH_RT_KEY, &[r, c]) {
                Ok(v) => {
                    k.rt_on = at(&v, 5) != 0;
                    k.release_mm = mm_of(&v, 6);
                    k.press_mm = mm_of(&v, 8);
                    ok += 1;
                }
                Err(e) => last = e,
            }
            out.push(k);
        }
        if ok == 0 && !out.is_empty() {
            return Err(last);
        }
        Ok(out)
    }

    fn set_keys(&mut self, keys: &[(u8, u8)], travel_mm: Option<f32>, rt: Option<(bool, f32, f32)>) -> Result<usize, String> {
        if keys.is_empty() {
            return Err("no keys selected".into());
        }
        if travel_mm.is_none() && rt.is_none() {
            return Err("nothing to write".into());
        }
        if keys.iter().any(|(r, c)| *r >= self.model.rows || *c >= self.model.cols) {
            return Err("key position outside the matrix".into());
        }
        if let Some(mm) = travel_mm {
            in_range(mm, self.travel_range.0, self.travel_range.1, "actuation")?;
        }
        if let Some((true, p, l)) = rt {
            in_range(p, self.rt_range.0, self.rt_range.1, "press")?;
            in_range(l, self.rt_range.0, self.rt_range.1, "release")?;
        }
        for (r, c) in keys {
            if let Some(mm) = travel_mm {
                let v = wire_mm(mm);
                self.set(CH_TRAVEL_KEY, &[*r, *c, v[0], v[1]])?;
            }
            if let Some((on, p, l)) = rt {
                let (p, l) = (wire_mm(p), wire_mm(l));
                self.set(CH_RT_KEY, &[*r, *c, on as u8, l[0], l[1], p[0], p[1]])?;
            }
        }
        Ok(keys.len())
    }

    fn set_dead_zone(&mut self, mm_top: f32, mm_bottom: f32) -> Result<(), String> {
        in_range(mm_top, 0.0, 1.0, "top dead zone")?;
        in_range(mm_bottom, 0.0, 1.0, "bottom dead zone")?;
        let (t, b) = (wire_mm(mm_top), wire_mm(mm_bottom));
        self.set(CH_DEAD_ZONE, &[t[0], t[1], b[0], b[1]]).map(|_| ())
    }

    fn calibration_start(&mut self) -> Result<(), String> {
        self.set(CH_CAL_START, &[]).map(|_| ())
    }

    fn calibration_finish(&mut self) -> Result<(), String> {
        self.set(CH_CAL_FINISH, &[]).map(|_| ())
    }

    fn set_auto_calibration(&mut self, on: bool) -> Result<(), String> {
        self.set(CH_CAL_AUTO, &[(!on) as u8]).map(|_| ())
    }

    fn reset_keymap(&mut self) -> Result<(), String> {
        self.keymap = None;
        self.live = None;
        self.xfer(&frame(CMD_RESET_KEYMAP, &[])).map(|_| ())
    }

    fn reset_device(&mut self) -> Result<(), String> {
        self.hid.write(&frame(CMD_SET, &[CUSTOM, CH_RESET_ALL, 0]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockHid;
    use std::sync::{Arc, Mutex};

    type Log = Arc<Mutex<Vec<Vec<u8>>>>;

    fn model() -> KbModel {
        KbModel { name: "EDGE 60HE ULTIMATE".into(), rows: 5, cols: 14 }
    }

    fn kb(f: impl FnMut(&[u8]) -> Option<Vec<u8>> + Send + 'static) -> (Keyboard, Log) {
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let l = log.clone();
        let mut f = f;
        let mut m = MockHid::new(0, 33);
        m.responder = Some(Box::new(move |req: &[u8]| {
            l.lock().unwrap().push(req.to_vec());
            f(req)
        }));
        (Keyboard::new(Box::new(m), model()), log)
    }

    fn echo(req: &[u8]) -> Option<Vec<u8>> {
        Some(req.to_vec())
    }

    fn hex(v: &[u8]) -> String {
        v.iter().map(|b| format!("{:02x}", b)).collect::<Vec<_>>().join(" ")
    }

    fn last(log: &Log) -> String {
        hex(log.lock().unwrap().last().unwrap())
    }

    fn padded(head: &str) -> String {
        let mut v: Vec<&str> = head.split(' ').collect();
        v.resize(32, "00");
        v.join(" ")
    }

    #[test]
    fn frames_are_32_bytes_without_checksum() {
        let f = frame(0x07, &[0x41, 6]);
        assert_eq!(f.len(), 32);
        assert_eq!(hex(&f), padded("07 41 06"));
        assert_eq!(hex(&frame(0x01, &[])), padded("01"));
        assert_eq!(hex(&frame(0x12, &[0, 0, 28])), padded("12 00 00 1c"));
    }

    #[test]
    fn vector_set_brightness() {
        let (mut k, log) = kb(echo);
        k.set_back_light(6, 128, [61, 220, 132], 100).unwrap();
        assert_eq!(last(&log), padded("07 41 06 00 80 3d dc 84 64 00"));
    }

    #[test]
    fn vector_set_effect_and_colour() {
        let (mut k, log) = kb(echo);
        k.set_back_light(8, 128, [255, 0, 0], 50).unwrap();
        assert_eq!(last(&log), padded("07 41 08 00 80 ff 00 00 32 00"));
        k.set_back_light(6, 128, [255, 128, 0], 80).unwrap();
        assert_eq!(last(&log), padded("07 41 06 00 80 ff 80 00 50 00"));
        assert!(k.set_back_light(6, 128, [0, 0, 0], 101).is_err());
    }

    #[test]
    fn vector_profile_and_sleep() {
        let (mut k, log) = kb(echo);
        k.set_profile(1).unwrap();
        assert_eq!(last(&log), padded("03 96 23 01"));
        assert!(k.set_profile(4).is_err());
        k.set_sleep_minutes(5).unwrap();
        assert_eq!(last(&log), padded("03 96 26 05"));
    }

    #[test]
    fn profile_count_by_model() {
        let (k, _) = kb(echo);
        assert_eq!(k.profile_count(), 4);
        let m = KbModel { name: "Hex80 V2".into(), rows: 6, cols: 17 };
        assert_eq!(Keyboard::new(Box::new(MockHid::new(0, 33)), m).profile_count(), 3);
    }

    #[test]
    fn vector_per_key_travel() {
        let keymap_all_live = |req: &[u8]| {
            let mut r = req.to_vec();
            if req[0] == 0x12 {
                for b in r[4..32].iter_mut() {
                    *b = 4;
                }
            }
            Some(r)
        };
        let (mut k, log) = kb(keymap_all_live);
        assert_eq!(k.set_actuation_all(1.5).unwrap(), 70);
        let l = log.lock().unwrap();
        let writes: Vec<&Vec<u8>> = l.iter().filter(|f| f[0] == 3).collect();
        assert_eq!(writes.len(), 70);
        assert_eq!(hex(writes[0]), padded("03 96 03 00 00 05 dc"));
        assert_eq!(hex(writes[69]), padded("03 96 03 04 0d 05 dc"));
        assert_eq!(l.iter().filter(|f| f[0] == 0x12).count(), 5);
        assert_eq!(hex(&l[0]), padded("12 00 00 1c"));
    }

    #[test]
    fn actuation_skips_empty_positions_and_validates() {
        let (mut k, log) = kb(|req: &[u8]| {
            let mut r = req.to_vec();
            if req[0] == 0x12 && req[2] == 0 {
                r[5] = 0x29;
                r[7] = 0x2a;
            }
            Some(r)
        });
        assert_eq!(k.set_actuation_all(2.0).unwrap(), 2);
        assert_eq!(log.lock().unwrap().iter().filter(|f| f[0] == 3).count(), 2);
        assert!(k.set_actuation_all(9.0).is_err());
        assert!(k.set_actuation_all(0.0).is_err());
    }

    #[test]
    fn rapid_trigger_frame() {
        let (mut k, log) = kb(|req: &[u8]| {
            let mut r = req.to_vec();
            if req[0] == 0x12 && req[2] == 0 {
                r[5] = 0x29;
            }
            Some(r)
        });
        assert_eq!(k.set_rapid_trigger_all(true, 0.5, 0.3).unwrap(), 1);
        assert_eq!(last(&log), padded("03 96 07 00 00 01 01 2c 01 f4"));
        k.set_rapid_trigger_all(false, 0.5, 0.5).unwrap();
        assert_eq!(last(&log), padded("03 96 07 00 00 00 01 f4 01 f4"));
        assert!(k.set_rapid_trigger_all(true, 5.0, 0.3).is_err());
    }

    fn keys_responder(req: &[u8]) -> Option<Vec<u8>> {
        let mut r = req.to_vec();
        match (req[0], req.get(2).copied().unwrap_or(0)) {
            (0x12, _) if req[2] == 0 => r[4..10].copy_from_slice(&[0, 0x29, 0, 0, 0x01, 0x04]),
            (0x12, _) => {}
            (0x02, 0x03) => r[5..7].copy_from_slice(&[0x05, 0xdc]),
            (0x02, 0x07) => r[5..10].copy_from_slice(&[(req[4] == 2) as u8, 0x01, 0x2c, 0x01, 0xf4]),
            _ => {}
        }
        Some(r)
    }

    #[test]
    fn read_keys_scripted_and_keymap_cached() {
        let (mut k, log) = kb(keys_responder);
        let keys = k.read_keys().unwrap();
        assert_eq!(keys.len(), 2);
        assert_eq!((keys[0].row, keys[0].col, keys[0].keycode), (0, 0, 0x29));
        assert_eq!((keys[1].row, keys[1].col, keys[1].keycode), (0, 2, 0x104));
        assert_eq!(keys[0].travel_mm, 1.5);
        assert!(!keys[0].rt_on && keys[1].rt_on);
        assert_eq!((keys[1].release_mm, keys[1].press_mm), (0.3, 0.5));
        assert_eq!(log.lock().unwrap().iter().filter(|f| f[0] == 0x12).count(), 5);
        assert_eq!(log.lock().unwrap().iter().filter(|f| f[0] == 2).map(|f| hex(f)).nth(1).unwrap(), padded("02 96 07 00 00"));
        k.read_keys().unwrap();
        assert_eq!(log.lock().unwrap().iter().filter(|f| f[0] == 0x12).count(), 5);
    }

    #[test]
    fn read_keys_partial_and_total_failure() {
        let (mut k, _) = kb(|req: &[u8]| if req[0] == 0x02 && req[2] == 0x07 { None } else { keys_responder(req) });
        let keys = k.read_keys().unwrap();
        assert_eq!(keys[0].travel_mm, 1.5);
        assert!(!keys[0].rt_on && keys[0].press_mm == 0.0);
        let (mut k, _) = kb(|req: &[u8]| if req[0] == 0x02 { None } else { keys_responder(req) });
        assert!(k.read_keys().is_err());
    }

    #[test]
    fn set_keys_frames_and_validation() {
        let (mut k, log) = kb(keys_responder);
        assert_eq!(k.set_keys(&[(0, 0), (0, 2)], Some(1.5), None).unwrap(), 2);
        let n = log.lock().unwrap().len();
        assert_eq!(hex(&log.lock().unwrap()[n - 2]), padded("03 96 03 00 00 05 dc"));
        assert_eq!(last(&log), padded("03 96 03 00 02 05 dc"));
        assert_eq!(k.set_keys(&[(0, 2)], None, Some((true, 0.5, 0.3))).unwrap(), 1);
        assert_eq!(last(&log), padded("03 96 07 00 02 01 01 2c 01 f4"));
        k.set_keys(&[(0, 2)], Some(2.0), Some((false, 0.5, 0.5))).unwrap();
        assert_eq!(last(&log), padded("03 96 07 00 02 00 01 f4 01 f4"));
        assert!(k.set_keys(&[], Some(1.0), None).is_err());
        assert!(k.set_keys(&[(0, 0)], None, None).is_err());
        assert!(k.set_keys(&[(9, 0)], Some(1.0), None).is_err());
        assert!(k.set_keys(&[(0, 0)], Some(9.0), None).is_err());
        assert!(k.set_keys(&[(0, 0)], None, Some((true, 9.0, 0.3))).is_err());
    }

    #[test]
    fn dead_zone_frame() {
        let (mut k, log) = kb(echo);
        k.set_dead_zone(0.3, 0.3).unwrap();
        assert_eq!(last(&log), padded("03 96 0b 01 2c 01 2c"));
        assert!(k.set_dead_zone(1.5, 0.1).is_err());
    }

    #[test]
    fn calibration_and_resets() {
        let (mut k, log) = kb(echo);
        k.calibration_start().unwrap();
        assert_eq!(last(&log), padded("03 96 18"));
        k.calibration_finish().unwrap();
        assert_eq!(last(&log), padded("03 96 19"));
        k.set_auto_calibration(true).unwrap();
        assert_eq!(last(&log), padded("03 96 29 00"));
        k.set_auto_calibration(false).unwrap();
        assert_eq!(last(&log), padded("03 96 29 01"));
        k.reset_keymap().unwrap();
        assert_eq!(last(&log), padded("06"));
    }

    #[test]
    fn reset_device_writes_once_without_reply() {
        let (mut k, log) = kb(|_| None);
        k.reset_device().unwrap();
        assert_eq!(log.lock().unwrap().len(), 1);
        assert_eq!(last(&log), padded("03 96 15 00"));
    }

    #[test]
    fn retry_three_times_then_fail() {
        let (mut k, log) = kb(|_| None);
        assert_eq!(k.set_sleep_minutes(1), Err("timeout".into()));
        assert_eq!(log.lock().unwrap().len(), 3);
    }

    #[test]
    fn retry_succeeds_on_third_attempt() {
        let mut n = 0;
        let (mut k, log) = kb(move |req: &[u8]| {
            n += 1;
            if n < 3 {
                None
            } else {
                Some(req.to_vec())
            }
        });
        k.set_sleep_minutes(1).unwrap();
        assert_eq!(log.lock().unwrap().len(), 3);
    }

    #[test]
    fn matching_rules() {
        let sent = frame(0x02, &[0x96, 0x26]);
        assert!(matches(&sent, &frame(0x02, &[0x96, 0x26, 5])));
        assert!(!matches(&sent, &frame(0x02, &[0x96, 0x27])));
        assert!(!matches(&sent, &frame(0x02, &[0x95, 0x26])));
        assert!(!matches(&sent, &frame(0x03, &[0x96, 0x26])));
        assert!(matches(&frame(0x01, &[]), &frame(0x01, &[0, 12])));
        assert!(matches(&frame(0x08, &[0x41]), &frame(0x08, &[0x00])));
        assert!(!matches(&frame(0x08, &[0x41]), &frame(0x07, &[0x41])));
        assert!(!matches(&sent, &[]));
    }

    #[test]
    fn stale_reply_is_skipped() {
        let mut m = MockHid::new(0, 33);
        m.replies.push_back(frame(0x02, &[0x96, 0x11, 1]));
        m.replies.push_back(frame(0x02, &[0x96, 0x26, 9]));
        let mut k = Keyboard::new(Box::new(m), model());
        let r = k.get(CH_SLEEP, &[]).unwrap();
        assert_eq!(r[3], 9);
    }

    fn scripted(req: &[u8]) -> Option<Vec<u8>> {
        let mut r = req.to_vec();
        match (req[0], req.get(2).copied().unwrap_or(0)) {
            (0x01, _) => {
                r[1] = 0;
                r[2] = 12;
            }
            (0x02, 0x00) => {
                r[5] = 2;
                r[6] = 0x15;
            }
            (0x02, 0x24) => r[3..15].copy_from_slice(&[0x0d, 0x48, 0, 100, 0, 10, 0x0d, 0x48, 0, 1, 0, 1]),
            (0x02, 0x0b) => r[3..7].copy_from_slice(&[0x01, 0x2c, 0x00, 0xc8]),
            (0x08, _) => r[2..10].copy_from_slice(&[6, 0, 128, 61, 220, 132, 80, 1]),
            (0x02, 0x26) => r[3] = 5,
            (0x02, 0x23) => r[3] = 2,
            (0x02, 0x29) => r[3] = 0,
            (0x02, 0x03) => r[5..7].copy_from_slice(&[0x05, 0xdc]),
            (0x02, 0x07) => r[5..10].copy_from_slice(&[1, 0x01, 0x2c, 0x01, 0xf4]),
            _ => return None,
        }
        Some(r)
    }

    #[test]
    fn read_all_scripted() {
        let (mut k, _) = kb(scripted);
        let s = k.read_all().unwrap();
        assert_eq!(s.protocol, Some(12));
        assert_eq!(s.firmware.as_deref(), Some("2.15"));
        assert_eq!((s.rows, s.cols, s.key_count), (5, 14, 70));
        assert_eq!(s.travel_max, Some(3.4));
        assert_eq!(s.travel_min, Some(0.1));
        assert_eq!(s.travel_step, Some(0.01));
        assert_eq!(s.rt_min, Some(0.001));
        assert_eq!(s.dead_zone_top, Some(0.3));
        assert_eq!(s.dead_zone_bottom, Some(0.2));
        assert_eq!(s.light_effect, Some(6));
        assert_eq!(s.light_speed, Some(128));
        assert_eq!(s.light_rgb, Some([61, 220, 132]));
        assert_eq!(s.light_brightness, Some(80));
        assert_eq!(s.light_colorful, Some(true));
        assert_eq!(s.sleep_minutes, Some(5));
        assert_eq!(s.profile, Some(2));
        assert_eq!(s.profile_count, 4);
        assert_eq!(s.auto_calibration, Some(true));
        assert_eq!(s.sample_actuation_mm, Some(1.5));
        assert_eq!(s.sample_rt_on, Some(true));
        assert_eq!(s.sample_rt_release_mm, Some(0.3));
        assert_eq!(s.sample_rt_press_mm, Some(0.5));
        assert!(s.read_errors.is_empty());
    }

    #[test]
    fn read_all_partial_and_total_failure() {
        let (mut k, _) = kb(|req: &[u8]| if req[0] == 0x01 { scripted(req) } else { None });
        let s = k.read_all().unwrap();
        assert_eq!(s.protocol, Some(12));
        assert!(s.firmware.is_none() && s.profile.is_none());
        assert!(!s.read_errors.is_empty());
        let (mut k, _) = kb(|_| None);
        assert!(k.read_all().is_err());
    }

    #[test]
    fn profile_name_roundtrip_frames() {
        let (mut k, log) = kb(|req: &[u8]| {
            let mut r = req.to_vec();
            r[8] = 0;
            if req[0] == 0x02 {
                let src = b"Work\0";
                for b in r[9..32].iter_mut() {
                    *b = 0;
                }
                if req[4] == 0 && req[5] == 86 {
                    r[9..9 + src.len()].copy_from_slice(src);
                }
            }
            Some(r)
        });
        assert_eq!(k.read_profile_name(1).unwrap(), "Work");
        assert_eq!(hex(&log.lock().unwrap()[0]), padded("02 96 49 21 00 56 17 00"));
        log.lock().unwrap().clear();
        let mut w = kb(|req: &[u8]| {
            let mut r = req.to_vec();
            r[8] = 0;
            Some(r)
        });
        w.0.rename_profile(1, "Work").unwrap();
        let l = w.1.lock().unwrap();
        assert_eq!(l.len(), 3);
        assert_eq!(hex(&l[0][..12]), "03 96 49 21 00 56 18 00 57 6f 72 6b".to_string());
        assert_eq!(hex(&l[1][..8]), "03 96 49 21 00 6e 18 00");
        assert_eq!(hex(&l[2][..8]), "03 96 49 21 00 86 10 00");
    }

    #[test]
    fn rename_validation() {
        let (mut k, _) = kb(echo);
        assert!(k.rename_profile(4, "x").is_err());
        assert!(k.rename_profile(0, "12345678901234567").is_err());
        assert!(k.read_profile_name(9).is_err());
    }
}
