use crate::driver::{ButtonAction, MouseButton, MouseDriver, MouseState, PairStatus, Toggle};
use crate::hid::Hid;
use crate::registry::Resolved;
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_millis(600);
const TRIES: u32 = 3;
const RATES: [(u32, u8); 7] = [(1000, 0), (500, 1), (250, 2), (125, 3), (8000, 4), (4000, 5), (2000, 6)];
const RATES_HZ: [u32; 7] = [125, 250, 500, 1000, 2000, 4000, 8000];

const CMD_RATE: u8 = 1;
const CMD_DPI: u8 = 2;
const CMD_LOD: u8 = 3;
const CMD_BATTERY: u8 = 7;
const CMD_CONFIG: u8 = 9;
const CMD_PROFILE: u8 = 10;
const CMD_LINEAR: u8 = 11;
const CMD_RIPPLE: u8 = 12;
const CMD_MOTION: u8 = 13;
const CMD_RESET: u8 = 19;
const CMD_LIGHT: u8 = 20;
const CMD_BHOP: u8 = 34;
const CMD_BUTTON: u8 = 5;
const CMD_PAIR_CLEAR: u8 = 0x83;
const CMD_PAIR_MODE: u8 = 0x82;
const CMD_PAIR_STATUS: u8 = 0x84;
const MOUSE_BUTTONS: [MouseButton; 5] = [MouseButton::Left, MouseButton::Right, MouseButton::Middle, MouseButton::Back, MouseButton::Forward];
const CMD_CHARGING: u8 = 15;
const CMD_SLEEP: u8 = 21;
const CMD_DEBOUNCE: u8 = 22;
const CMD_ADDR: u8 = 23;
const CMD_DEVTYPE: u8 = 26;
const CMD_VERSION: u8 = 28;
const CMD_SENSOR: u8 = 31;
const CMD_CIDMID: u8 = 74;

pub fn pack(cmd: u8, param_len: u8, cmd_len: u8, target: u8, payload: &[u8]) -> [u8; 63] {
    let mut b = [0u8; 63];
    b[1] = 0x72;
    b[2] = param_len;
    b[4] = target;
    b[5] = cmd;
    b[6] = cmd_len;
    for (i, v) in payload.iter().take(56).enumerate() {
        b[7 + i] = *v;
    }
    let s: u32 = b[1..63].iter().map(|&x| x as u32).sum();
    b[0] = (s & 0xFF) as u8;
    b
}

fn u8_at(r: &[u8], o: usize) -> u8 {
    r.get(6 + o).copied().unwrap_or(0)
}

fn u16_at(r: &[u8], o: usize) -> u16 {
    u8_at(r, o) as u16 | (u8_at(r, o + 1) as u16) << 8
}

fn u32_at(r: &[u8], o: usize) -> u32 {
    u16_at(r, o) as u32 | (u16_at(r, o + 2) as u32) << 16
}

pub struct BitmouseDriver {
    hid: Box<dyn Hid>,
    name: String,
    target: u8,
    probed: bool,
    colors: Vec<[u8; 3]>,
    bhop_ms: u16,
}

impl BitmouseDriver {
    pub fn new(hid: Box<dyn Hid>, resolved: &Resolved) -> Self {
        BitmouseDriver {
            hid,
            name: resolved.name.clone(),
            target: resolved.receiver as u8,
            probed: false,
            colors: Vec::new(),
            bhop_ms: 200,
        }
    }

    fn send(&mut self, cmd: u8, frame: &[u8; 63]) -> Result<Vec<u8>, String> {
        let mut last = "timeout".to_string();
        for _ in 0..TRIES {
            if let Err(e) = self.hid.write(frame) {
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
                    Ok(Some(r)) if r.len() > 4 && r[4] == cmd => return Ok(r),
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

    fn xfer(&mut self, cmd: u8, param_len: u8, cmd_len: u8, target: u8, payload: &[u8]) -> Result<Vec<u8>, String> {
        let f = pack(cmd, param_len, cmd_len, target, payload);
        self.send(cmd, &f)
    }

    fn xfer_t(&mut self, cmd: u8, param_len: u8, cmd_len: u8, payload: &[u8]) -> Result<Vec<u8>, String> {
        let t = self.target;
        self.xfer(cmd, param_len, cmd_len, t, payload)
    }

    fn addr(&mut self, a: u16, len: u8) -> Result<Vec<u8>, String> {
        self.xfer_t(CMD_ADDR, 10, 13, &[(a & 0xFF) as u8, (a >> 8) as u8, len])
    }

    pub fn probe(&mut self) {
        if self.probed {
            return;
        }
        let first = self.target;
        for t in [first, first ^ 1] {
            if self.xfer(CMD_CONFIG, 19, 17, t, &[]).is_ok() {
                self.target = t;
                self.probed = true;
                return;
            }
        }
    }

    fn dpi_frame(&mut self, i: u8, dpi: u16, rgb: [u8; 3]) -> Result<(), String> {
        let p = [i, dpi as u8, (dpi >> 8) as u8, dpi as u8, (dpi >> 8) as u8, rgb[2], rgb[1], rgb[0], 0, 1];
        self.xfer_t(CMD_DPI, 12, 10, &p).map(|_| ())
    }

    fn read_dpi_table(&mut self) -> Option<(Vec<u32>, usize)> {
        let mut d = Vec::with_capacity(70);
        for k in 0..7u16 {
            let r = self.addr(1 + 10 * k, 10).ok()?;
            d.extend((0..10).map(|i| u8_at(&r, 3 + i)));
        }
        let x = |i: usize| d[2 + 8 * i] as u32 | (d[3 + 8 * i] as u32) << 8;
        let filled = (0..8).rev().find(|&i| x(i) > 0).map_or(0, |i| i + 1);
        let reported = d[1] as usize;
        let count = if (1..=8).contains(&reported) { reported.min(filled) } else { filled };
        if count == 0 {
            return None;
        }
        self.colors = (0..count).map(|i| [d[8 + 8 * i], d[7 + 8 * i], d[6 + 8 * i]]).collect();
        let cur = d[0] as usize;
        Some(((0..count).map(x).collect(), if cur < count { cur } else { 0 }))
    }

    fn read_buttons(&mut self) -> Vec<ButtonAction> {
        let mut b = Vec::with_capacity(30);
        for k in 0..3u16 {
            match self.addr(82 + 10 * k, 10) {
                Ok(r) => b.extend((0..10).map(|i| u8_at(&r, 3 + i))),
                Err(_) => return Vec::new(),
            }
        }
        (0..6).map(|i| decode_button(&b[5 * i..5 * i + 5], i)).collect()
    }
}

fn decode_button(rec: &[u8], i: usize) -> ButtonAction {
    let other = || ButtonAction::Other(rec.to_vec());
    match rec[0] {
        0 if i < 5 => ButtonAction::Mouse(MOUSE_BUTTONS[i]),
        0 => ButtonAction::DpiCycle,
        1 => MOUSE_BUTTONS.get(rec[2] as usize).map_or_else(other, |b| ButtonAction::Mouse(*b)),
        10 => ButtonAction::DpiCycle,
        11 => ButtonAction::DpiPlus,
        12 => ButtonAction::DpiMinus,
        21 => ButtonAction::ProfileCycle,
        255 => ButtonAction::Disabled,
        _ => other(),
    }
}

impl MouseDriver for BitmouseDriver {
    fn read_all(&mut self) -> Result<MouseState, String> {
        self.probe();
        let mut s = MouseState {
            name: self.name.clone(),
            family: "BITMOUSE".into(),
            rates_hz: RATES_HZ.to_vec(),
            dpi_min: 50,
            dpi_max: 42000,
            dpi_step: 50,
            ..Default::default()
        };
        if let Ok(r) = self.xfer(CMD_DEVTYPE, 2, 1, 0, &[]) {
            let c = u8_at(&r, 0);
            let (kind, detail) = match c {
                0 => ("Wireless", "dongle 1K"),
                1 => ("Wireless", "dongle 4K"),
                2 => ("Wired", "wired 1K"),
                3 => ("Wired", "wired 8K"),
                4 => ("Wireless", "dongle 2K"),
                5 => ("Wireless", "dongle 8K"),
                6 => ("Wired", "wired 2K"),
                7 => ("Wired", "wired 4K"),
                _ => ("", "unknown"),
            };
            s.connection = Some(if kind.is_empty() { detail.into() } else { format!("{} ({})", kind, detail) });
        }
        if let Ok(r) = self.xfer_t(CMD_BATTERY, 2, 1, &[]) {
            s.battery = Some(u8_at(&r, 0));
        }
        if let Ok(r) = self.xfer_t(CMD_CHARGING, 2, 1, &[]) {
            s.charging = Some(u8_at(&r, 0) == 1);
        }
        if let Ok(r) = self.xfer_t(CMD_VERSION, 5, 3, &[]) {
            s.firmware = Some(format!("{}.{}.{}", u8_at(&r, 0), u8_at(&r, 1), u8_at(&r, 2)));
        }
        if let Ok(r) = self.xfer_t(CMD_CIDMID, 8, 6, &[0]) {
            s.cid_mid = Some(format!("{},{}", u8_at(&r, 1), u32_at(&r, 2)));
        }
        if let Ok(r) = self.xfer_t(CMD_CONFIG, 19, 17, &[]) {
            let code = u8_at(&r, 2);
            s.rate_hz = RATES.iter().find(|(_, c)| *c == code).map(|(hz, _)| *hz);
            s.lod_mm = Some((u8_at(&r, 5) as f32 + 7.0) / 10.0);
            s.sleep_s = Some(u16_at(&r, 9) as u32);
            s.debounce_ms = Some(u8_at(&r, 11) as u32);
            s.profile = Some(u8_at(&r, 0));
            s.profile_count = 4;
            s.motion_sync = Some(u8_at(&r, 6) != 0);
            s.angle_snap = Some(u8_at(&r, 7) != 0);
            s.ripple = Some(u8_at(&r, 8) != 0);
        }
        if let Ok(r) = self.xfer_t(CMD_BHOP, 6, 4, &[0]) {
            s.scroll_anti_mistouch = Some(u8_at(&r, 1) != 0);
            let ms = u16_at(&r, 2);
            self.bhop_ms = if ms == 0 { 200 } else { ms };
        }
        s.buttons = self.read_buttons();
        if let Ok(r) = self.addr(74, 1) {
            s.sensor_mode = Some(u8_at(&r, 3));
        }
        if let Some((stages, active)) = self.read_dpi_table() {
            s.dpi_stages = stages;
            s.active_stage = Some(active);
        }
        if s.battery.is_none() && s.rate_hz.is_none() && s.cid_mid.is_none() {
            return Err("mouse is not answering (asleep?)".into());
        }
        Ok(s)
    }

    fn set_rate(&mut self, hz: u32) -> Result<(), String> {
        let code = RATES.iter().find(|(h, _)| *h == hz).ok_or(format!("unsupported rate {} Hz", hz))?.1;
        self.xfer_t(CMD_RATE, 3, 1, &[code]).map(|_| ())
    }

    fn set_dpi_stages(&mut self, stages: &[u32], active: usize) -> Result<(), String> {
        if stages.is_empty() || stages.len() > 8 || active >= stages.len() {
            return Err("invalid stage list".into());
        }
        if stages.iter().any(|&d| d == 0 || d > 0xFFFF) {
            return Err("DPI out of range".into());
        }
        let order = (0..stages.len()).filter(|&i| i != active).chain(std::iter::once(active));
        for i in order {
            let rgb = self.colors.get(i).copied().unwrap_or([255, 255, 255]);
            self.dpi_frame(i as u8, stages[i] as u16, rgb)?;
        }
        Ok(())
    }

    fn set_lod(&mut self, mm: f32) -> Result<(), String> {
        let tenths = (mm * 10.0).round() as i32;
        if !(7..=17).contains(&tenths) {
            return Err("lift-off must be 0.7 to 1.7 mm".into());
        }
        self.xfer_t(CMD_LOD, 4, 2, &[0, (tenths - 7) as u8]).map(|_| ())
    }

    fn set_debounce(&mut self, ms: u32) -> Result<(), String> {
        if ms > 255 {
            return Err("debounce out of range".into());
        }
        self.xfer_t(CMD_DEBOUNCE, 3, 1, &[ms as u8]).map(|_| ())
    }

    fn set_sleep(&mut self, seconds: u32) -> Result<(), String> {
        if seconds > 0xFFFF {
            return Err("sleep out of range".into());
        }
        self.xfer_t(CMD_SLEEP, 5, 2, &[seconds as u8, (seconds >> 8) as u8]).map(|_| ())
    }

    fn set_sensor_mode(&mut self, mode: u8) -> Result<(), String> {
        self.xfer_t(CMD_SENSOR, 3, 1, &[mode]).map(|_| ())
    }

    fn set_toggle(&mut self, which: Toggle, on: bool) -> Result<(), String> {
        let v = on as u8;
        match which {
            Toggle::MotionSync => self.xfer_t(CMD_MOTION, 3, 1, &[v]),
            Toggle::Ripple => self.xfer_t(CMD_RIPPLE, 3, 1, &[v]),
            Toggle::AngleSnap => self.xfer_t(CMD_LINEAR, 3, 1, &[v]),
            Toggle::ScrollAntiMistouch => {
                let ms = self.bhop_ms;
                self.xfer_t(CMD_BHOP, 6, 4, &[1, v, ms as u8, (ms >> 8) as u8])
            }
        }
        .map(|_| ())
    }

    fn set_profile(&mut self, index: u8) -> Result<(), String> {
        if index > 3 {
            return Err("profile must be 0 to 3".into());
        }
        self.xfer_t(CMD_PROFILE, 3, 1, &[index]).map(|_| ())
    }

    fn set_dpi_light(&mut self, mode: u8) -> Result<(), String> {
        let wire = *[0u8, 2, 1].get(mode as usize).ok_or("light mode must be 0 to 2")?;
        self.xfer_t(CMD_LIGHT, 6, 3, &[wire, 255, 15]).map(|_| ())
    }

    fn set_button(&mut self, index: usize, action: &ButtonAction) -> Result<(), String> {
        if index > 5 {
            return Err("button index out of range".into());
        }
        let rec: [u8; 4] = match action {
            ButtonAction::Mouse(b) => [1, 0, MOUSE_BUTTONS.iter().position(|m| m == b).unwrap() as u8, 0],
            ButtonAction::Disabled => [255, 0, 0, 0],
            ButtonAction::DpiCycle => [10, 0, 0, 0],
            ButtonAction::DpiPlus => [11, 0, 0, 0],
            ButtonAction::DpiMinus => [12, 0, 0, 0],
            ButtonAction::ProfileCycle => [21, 0, 0, 0],
            ButtonAction::Other(_) => return Err("this button action cannot be written".into()),
        };
        self.xfer_t(CMD_BUTTON, 8, 5, &[index as u8, rec[0], rec[1], rec[2], rec[3]]).map(|_| ())
    }

    fn pair_start(&mut self) -> Result<(), String> {
        self.xfer(CMD_PAIR_CLEAR, 3, 0, 0, &[])?;
        self.xfer(CMD_PAIR_MODE, 3, 0, 0, &[]).map(|_| ())
    }

    fn pair_status(&mut self) -> Result<PairStatus, String> {
        let r = self.xfer(CMD_PAIR_STATUS, 3, 1, 0, &[0])?;
        Ok(if r.get(1) != Some(&0xFF) && u8_at(&r, 0) != 0 { PairStatus::Paired } else { PairStatus::Waiting })
    }

    fn factory_reset(&mut self) -> Result<(), String> {
        self.xfer_t(CMD_RESET, 2, 1, &[]).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockHid;
    use crate::registry::{DpiGroup, Family};
    use std::sync::{Arc, Mutex};

    type Log = Arc<Mutex<Vec<Vec<u8>>>>;

    fn resolved(receiver: bool) -> Resolved {
        Resolved {
            name: "Test".into(),
            family: Family::Bitmouse,
            code: String::new(),
            dpi_group: DpiGroup::None,
            lod_continuous: false,
            lod_fixed_07: false,
            receiver,
        }
    }

    fn reply(cmd: u8, payload: &[(usize, u8)]) -> Vec<u8> {
        let mut r = vec![0u8; 63];
        r[0] = 0x72;
        r[4] = cmd;
        for (o, v) in payload {
            r[6 + o] = *v;
        }
        r
    }

    fn driver(receiver: bool, f: impl FnMut(&[u8]) -> Option<Vec<u8>> + Send + 'static) -> (BitmouseDriver, Log) {
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let l2 = log.clone();
        let mut f = f;
        let mut m = MockHid::new(8, 63);
        m.responder = Some(Box::new(move |fr| {
            l2.lock().unwrap().push(fr.to_vec());
            f(fr)
        }));
        (BitmouseDriver::new(Box::new(m), &resolved(receiver)), log)
    }

    fn ack(fr: &[u8]) -> Option<Vec<u8>> {
        Some(reply(fr[5], &[]))
    }

    fn hex(s: &str) -> Vec<u8> {
        let mut v: Vec<u8> = s.split_whitespace().map(|x| u8::from_str_radix(x, 16).unwrap()).collect();
        v.resize(63, 0);
        v
    }

    #[test]
    fn pack_checksum() {
        assert_eq!(pack(1, 3, 1, 1, &[0])[..8], [0x78, 0x72, 3, 0, 1, 1, 1, 0]);
        assert_eq!(pack(1, 3, 1, 0, &[0])[0], 0x77);
        assert_eq!(pack(7, 2, 1, 1, &[])[0], 0x7D);
    }

    #[test]
    fn vectors_both_targets() {
        for (recv, rate, dpi, bat) in [
            (true, "78 72 03 00 01 01 01", "cf 72 0c 00 01 02 0a 00 20 03 20 03 ff ff ff 00 01", "7d 72 02 00 01 07 01"),
            (false, "77 72 03 00 00 01 01", "ce 72 0c 00 00 02 0a 00 20 03 20 03 ff ff ff 00 01", "7c 72 02 00 00 07 01"),
        ] {
            let (mut d, log) = driver(recv, |fr| ack(fr));
            d.set_rate(1000).unwrap();
            d.set_dpi_stages(&[800], 0).unwrap();
            d.xfer_t(CMD_BATTERY, 2, 1, &[]).unwrap();
            let l = log.lock().unwrap();
            assert_eq!(l[0], hex(rate));
            assert_eq!(l[1], hex(dpi));
            assert_eq!(l[2], hex(bat));
            assert!(l.iter().all(|f| f.len() == 63));
        }
    }

    #[test]
    fn probe_falls_back_and_retries() {
        let (mut d, log) = driver(true, |fr| if fr[4] == 0 { ack(fr) } else { None });
        d.probe();
        assert_eq!(d.target, 0);
        let l = log.lock().unwrap();
        assert_eq!(l.len(), 4);
        assert!(l[..3].iter().all(|f| f[4] == 1 && f[5] == 9));
        assert_eq!(l[3][4], 0);
    }

    #[test]
    fn reply_matching_skips_other_commands() {
        let (mut d, _) = driver(false, |fr| {
            if fr[5] == CMD_BATTERY {
                Some(reply(CMD_CHARGING, &[]))
            } else {
                None
            }
        });
        assert!(d.xfer_t(CMD_BATTERY, 2, 1, &[]).is_err());
    }

    #[test]
    fn read_all_parses() {
        let mut table = vec![0u8; 70];
        table[0] = 1;
        table[1] = 3;
        for (i, (dpi, rgb)) in [(800u16, [1u8, 2, 3]), (1600, [4, 5, 6]), (3200, [7, 8, 9])].iter().enumerate() {
            table[2 + 8 * i] = *dpi as u8;
            table[3 + 8 * i] = (*dpi >> 8) as u8;
            table[4 + 8 * i] = *dpi as u8;
            table[5 + 8 * i] = (*dpi >> 8) as u8;
            table[6 + 8 * i] = rgb[2];
            table[7 + 8 * i] = rgb[1];
            table[8 + 8 * i] = rgb[0];
        }
        let (mut d, log) = driver(true, move |fr| {
            let c = fr[5];
            Some(match c {
                CMD_DEVTYPE => reply(c, &[(0, 5)]),
                CMD_BATTERY => reply(c, &[(0, 87)]),
                CMD_CHARGING => reply(c, &[(0, 1)]),
                CMD_VERSION => reply(c, &[(0, 1), (1, 2), (2, 3)]),
                CMD_CIDMID => reply(c, &[(1, 2), (2, 9)]),
                CMD_CONFIG => reply(c, &[(2, 4), (5, 10), (9, 0x3C), (10, 0), (11, 4)]),
                CMD_ADDR => {
                    let a = fr[7] as usize | (fr[8] as usize) << 8;
                    if a == 74 {
                        reply(c, &[(3, 4)])
                    } else if a >= 82 {
                        reply(c, &[])
                    } else {
                        let k = (a - 1) / 10;
                        let p: Vec<(usize, u8)> = (0..10).map(|i| (3 + i, table[10 * k + i])).collect();
                        reply(c, &p)
                    }
                }
                _ => return None,
            })
        });
        let s = d.read_all().unwrap();
        assert_eq!(s.name, "Test");
        assert_eq!(s.family, "BITMOUSE");
        assert_eq!(s.connection.as_deref(), Some("Wireless (dongle 8K)"));
        assert_eq!(s.battery, Some(87));
        assert_eq!(s.charging, Some(true));
        assert_eq!(s.firmware.as_deref(), Some("1.2.3"));
        assert_eq!(s.cid_mid.as_deref(), Some("2,9"));
        assert_eq!(s.rate_hz, Some(8000));
        assert_eq!(s.rates_hz, vec![125, 250, 500, 1000, 2000, 4000, 8000]);
        assert_eq!(s.lod_mm, Some(1.7));
        assert_eq!(s.sleep_s, Some(60));
        assert_eq!(s.debounce_ms, Some(4));
        assert_eq!(s.sensor_mode, Some(4));
        assert_eq!(s.dpi_stages, vec![800, 1600, 3200]);
        assert_eq!(s.active_stage, Some(1));
        assert_eq!(d.colors[2], [7, 8, 9]);
        assert_eq!(log.lock().unwrap()[0][5], 9);
    }

    #[test]
    fn setters_send_expected_frames() {
        let (mut d, log) = driver(false, |fr| ack(fr));
        d.set_rate(8000).unwrap();
        d.set_lod(1.7).unwrap();
        d.set_debounce(15).unwrap();
        d.set_sleep(1200).unwrap();
        d.set_sensor_mode(5).unwrap();
        d.set_dpi_stages(&[800, 1600], 0).unwrap();
        assert!(d.set_rate(123).is_err());
        assert!(d.set_lod(2.5).is_err());
        let l = log.lock().unwrap();
        assert_eq!(l[0], pack(1, 3, 1, 0, &[4]).to_vec());
        assert_eq!(l[1], pack(3, 4, 2, 0, &[0, 10]).to_vec());
        assert_eq!(l[2], pack(22, 3, 1, 0, &[15]).to_vec());
        assert_eq!(l[3], pack(21, 5, 2, 0, &[0xB0, 0x04]).to_vec());
        assert_eq!(l[4], pack(31, 3, 1, 0, &[5]).to_vec());
        assert_eq!(l[5], pack(2, 12, 10, 0, &[1, 0x40, 6, 0x40, 6, 255, 255, 255, 0, 1]).to_vec());
        assert_eq!(l[6], pack(2, 12, 10, 0, &[0, 0x20, 3, 0x20, 3, 255, 255, 255, 0, 1]).to_vec());
        assert_eq!(l.len(), 7);
    }

    #[test]
    fn extras_frames() {
        let (mut d, log) = driver(true, |fr| ack(fr));
        d.set_toggle(Toggle::AngleSnap, true).unwrap();
        d.set_toggle(Toggle::MotionSync, true).unwrap();
        d.set_toggle(Toggle::Ripple, true).unwrap();
        d.set_toggle(Toggle::ScrollAntiMistouch, true).unwrap();
        d.set_profile(1).unwrap();
        d.set_dpi_light(1).unwrap();
        d.factory_reset().unwrap();
        d.pair_start().unwrap();
        d.set_button(0, &ButtonAction::Mouse(MouseButton::Left)).unwrap();
        d.set_button(5, &ButtonAction::DpiCycle).unwrap();
        d.set_button(1, &ButtonAction::Disabled).unwrap();
        assert!(d.set_button(0, &ButtonAction::Other(vec![3, 0, 0, 4, 0])).is_err());
        assert!(d.set_dpi_light(3).is_err());
        let l = log.lock().unwrap();
        assert_eq!(l[0], hex("83 72 03 00 01 0B 01 01"));
        assert_eq!(l[1], hex("85 72 03 00 01 0D 01 01"));
        assert_eq!(l[2], hex("84 72 03 00 01 0C 01 01"));
        assert_eq!(l[3], hex("69 72 06 00 01 22 04 01 01 C8 00"));
        assert_eq!(l[4], hex("82 72 03 00 01 0A 01 01"));
        assert_eq!(l[5], pack(20, 6, 3, 1, &[2, 255, 15]).to_vec());
        assert_eq!(l[6], hex("89 72 02 00 01 13 01"));
        assert_eq!(l[7], hex("F8 72 03 00 00 83 00"));
        assert_eq!(l[8], hex("F7 72 03 00 00 82 00"));
        assert_eq!(l[9], pack(5, 8, 5, 1, &[0, 1, 0, 0, 0]).to_vec());
        assert_eq!(l[10], pack(5, 8, 5, 1, &[5, 10, 0, 0, 0]).to_vec());
        assert_eq!(l[11], pack(5, 8, 5, 1, &[1, 255, 0, 0, 0]).to_vec());
        assert_eq!(l.len(), 12);
    }

    #[test]
    fn pair_poll_frame_and_status() {
        let (mut d, log) = driver(true, |fr| Some(reply(fr[5], &[(0, 1)])));
        assert_eq!(d.pair_status().unwrap(), PairStatus::Paired);
        assert_eq!(log.lock().unwrap()[0], hex("FA 72 03 00 00 84 01"));
        let (mut d, _) = driver(true, |fr| ack(fr));
        assert_eq!(d.pair_status().unwrap(), PairStatus::Waiting);
    }

    #[test]
    fn read_toggles_profile_buttons() {
        let recs: [[u8; 5]; 6] = [[1, 0, 0, 0, 0], [3, 0, 4, 0, 0], [0; 5], [255, 0, 0, 0, 0], [13, 0, 0, 0, 0], [21, 0, 0, 0, 0]];
        let flat: Vec<u8> = recs.iter().flatten().copied().collect();
        let (mut d, _) = driver(false, move |fr| {
            let c = fr[5];
            Some(match c {
                CMD_BATTERY => reply(c, &[(0, 50)]),
                CMD_CONFIG => reply(c, &[(0, 2), (6, 1), (7, 0), (8, 1)]),
                CMD_BHOP => reply(c, &[(1, 1), (2, 0x2C), (3, 1)]),
                CMD_ADDR => {
                    let a = fr[7] as usize;
                    if a >= 82 {
                        let k = a - 82;
                        let p: Vec<(usize, u8)> = (0..10).map(|i| (3 + i, flat.get(k + i).copied().unwrap_or(0))).collect();
                        reply(c, &p)
                    } else {
                        return None;
                    }
                }
                _ => return None,
            })
        });
        let s = d.read_all().unwrap();
        assert_eq!((s.profile, s.profile_count), (Some(2), 4));
        assert_eq!((s.motion_sync, s.angle_snap, s.ripple), (Some(true), Some(false), Some(true)));
        assert_eq!(s.scroll_anti_mistouch, Some(true));
        assert_eq!(s.dpi_light, None);
        assert_eq!(d.bhop_ms, 300);
        assert_eq!(
            s.buttons,
            vec![
                ButtonAction::Mouse(MouseButton::Left),
                ButtonAction::Other(vec![3, 0, 4, 0, 0]),
                ButtonAction::Mouse(MouseButton::Middle),
                ButtonAction::Disabled,
                ButtonAction::Other(vec![13, 0, 0, 0, 0]),
                ButtonAction::ProfileCycle,
            ]
        );
    }

    #[test]
    fn button_read_failure_is_empty() {
        let (mut d, _) = driver(false, |fr| if fr[5] == CMD_BATTERY { Some(reply(fr[5], &[(0, 9)])) } else { None });
        let s = d.read_all().unwrap();
        assert!(s.buttons.is_empty() && s.profile.is_none() && s.motion_sync.is_none());
    }
}
