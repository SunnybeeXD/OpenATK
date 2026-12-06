use crate::driver::{ButtonAction, MouseButton, MouseDriver, MouseState, PairStatus, Toggle};
use crate::hid::Hid;
use crate::registry::{DpiGroup, Resolved};
use std::time::{Duration, Instant};

const RATES: [(u32, u8); 7] = [(1000, 0x01), (500, 0x02), (250, 0x04), (125, 0x08), (2000, 0x10), (4000, 0x20), (8000, 0x40)];
const MODE_FROM_WIRE: [u8; 3] = [0, 4, 5];
const MAX_FW_36: [u8; 26] = [36, 37, 38, 39, 40, 41, 42, 43, 46, 47, 49, 50, 53, 54, 55, 56, 64, 65, 66, 74, 75, 86, 87, 88, 89, 108];
const MAX_FW_177: [u8; 3] = [85, 100, 110];
const MAX_FW_100: [u8; 12] = [114, 115, 124, 125, 126, 127, 128, 131, 133, 134, 135, 137];
const DPI_ROWS: [u16; 4] = [0x0C, 0x14, 0x1C, 0x24];
const PAW3955: u16 = 0x1B00;
const KEYS: u16 = 0x60;
const LIGHT: u16 = 0x4C;
const MOUSE_BTNS: [MouseButton; 5] = [MouseButton::Left, MouseButton::Right, MouseButton::Middle, MouseButton::Back, MouseButton::Forward];

fn decode_key(c: u8, v1: u8, v2: u8) -> ButtonAction {
    match (c, v1) {
        (0, _) | (1, 0) => ButtonAction::Disabled,
        (1, 1 | 2 | 4 | 8 | 16) => ButtonAction::Mouse(MOUSE_BTNS[v1.trailing_zeros() as usize]),
        (2, 1) => ButtonAction::DpiCycle,
        (2, 2) => ButtonAction::DpiPlus,
        (2, 3) => ButtonAction::DpiMinus,
        (9, 255) => ButtonAction::ProfileCycle,
        _ => ButtonAction::Other(vec![c, v1, v2]),
    }
}

fn encode_key(a: &ButtonAction) -> Result<[u8; 3], String> {
    Ok(match a {
        ButtonAction::Mouse(m) => [1, 1 << MOUSE_BTNS.iter().position(|x| x == m).unwrap(), 0],
        ButtonAction::Disabled => [1, 0, 0],
        ButtonAction::DpiCycle => [2, 1, 0],
        ButtonAction::DpiPlus => [2, 2, 0],
        ButtonAction::DpiMinus => [2, 3, 0],
        ButtonAction::ProfileCycle => [9, 255, 0],
        ButtonAction::Other(_) => return Err("this button action cannot be written".into()),
    })
}

fn inv(v: u8) -> u8 {
    85u8.wrapping_sub(v)
}

pub fn checksum(b: &[u8; 16]) -> u8 {
    let s = 8u32 + b[..15].iter().map(|&x| x as u32).sum::<u32>();
    85u8.wrapping_sub((s & 0xFF) as u8)
}

fn pack(cmd: u8, addr: u16, len: u8, payload: &[u8]) -> [u8; 16] {
    let mut b = [0u8; 16];
    b[0] = cmd;
    b[2] = (addr >> 8) as u8;
    b[3] = (addr & 0xFF) as u8;
    b[4] = len;
    b[5..5 + payload.len()].copy_from_slice(payload);
    b[15] = checksum(&b);
    b
}

fn encode_a(dpi: u32) -> Result<(u8, u8), String> {
    let doubled = dpi > 30000;
    let v = if doubled { (dpi + 1) / 2 } else { dpi };
    let (code, range) = if v <= 10000 {
        if v < 10 {
            return Err(format!("DPI {} is below the minimum of 10", dpi));
        }
        (v / 10 - 1, 0)
    } else if v >= 10050 {
        ((v - 10050) / 50, 2)
    } else {
        return Err(format!("DPI {} is not representable (10001 to 10049)", dpi));
    };
    if code > 1023 {
        return Err(format!("DPI {} is too high", dpi));
    }
    Ok((code as u8, (((code >> 8) << 2) | range | doubled as u32) as u8))
}

fn decode_a(byte: u8, nib: u8) -> u32 {
    let c = (((nib as u32 >> 2) & 3) << 8) | byte as u32;
    let base = if nib & 2 != 0 { 10050 + c * 50 } else { (c + 1) * 10 };
    if nib & 1 != 0 { base * 2 } else { base }
}

fn encode_b(dpi: u32) -> Result<(u8, u8), String> {
    let doubled = dpi > 30000;
    let div = if doubled { 100 } else { 50 };
    let code = (dpi + div / 2) / div;
    if code < 1 || code > 1024 {
        return Err(format!("DPI {} is out of range", dpi));
    }
    let code = code - 1;
    Ok((code as u8, (((code >> 8) << 2) | doubled as u32) as u8))
}

fn decode_b(byte: u8, nib: u8) -> u32 {
    let c = (((nib as u32 >> 2) & 3) << 8) | byte as u32;
    50 * (c + 1) * if nib & 1 != 0 { 2 } else { 1 }
}

fn fmt_fw(a: u8, b: u8) -> String {
    format!("{:x}.{:02x}", a, b)
}

fn supports_max(cid_mid: &Option<String>, fw: &Option<String>) -> bool {
    let cm = match cid_mid {
        Some(s) => s,
        None => return false,
    };
    let mut it = cm.split(',');
    let (cid, mid) = match (it.next().and_then(|s| s.parse::<u32>().ok()), it.next().and_then(|s| s.parse::<u32>().ok())) {
        (Some(c), Some(m)) => (c, m),
        _ => return false,
    };
    if cid == 1 {
        return true;
    }
    if cid != 2 || mid > 255 {
        return false;
    }
    let m = mid as u8;
    let min = if MAX_FW_36.contains(&m) {
        3.0
    } else if MAX_FW_177.contains(&m) {
        1.77
    } else if MAX_FW_100.contains(&m) {
        1.0
    } else {
        return false;
    };
    let f = match fw {
        Some(f) => f,
        None => return false,
    };
    let ok = match f.split_once('.') {
        Some((a, b)) => !a.is_empty() && a.bytes().all(|c| c.is_ascii_digit()) && b.len() == 2 && b.bytes().all(|c| c.is_ascii_digit()),
        None => false,
    };
    ok && f.parse::<f32>().map(|v| v >= min - 0.0001).unwrap_or(false)
}

pub struct CompxDriver {
    hid: Box<dyn Hid>,
    name: String,
    group: DpiGroup,
    lod_continuous: bool,
    lod_fixed_07: bool,
    cid_mid: Option<String>,
    mouse_fw: Option<String>,
}

impl CompxDriver {
    pub fn new(hid: Box<dyn Hid>, resolved: &Resolved) -> Self {
        CompxDriver {
            hid,
            name: resolved.name.clone(),
            group: if resolved.dpi_group == DpiGroup::None { DpiGroup::A } else { resolved.dpi_group },
            lod_continuous: resolved.lod_continuous,
            lod_fixed_07: resolved.lod_fixed_07,
            cid_mid: None,
            mouse_fw: None,
        }
    }

    fn xfer(&mut self, frame: [u8; 16]) -> Result<Vec<u8>, String> {
        let cmd = frame[0];
        let mut last = String::from("timeout");
        for _ in 0..3 {
            if let Err(e) = self.hid.write(&frame) {
                last = e;
                continue;
            }
            let start = Instant::now();
            let limit = Duration::from_millis(600);
            loop {
                let el = start.elapsed();
                if el >= limit {
                    last = "timeout".into();
                    break;
                }
                match self.hid.read((limit - el).as_millis().max(1) as u32) {
                    Ok(Some(r)) if r.first() == Some(&cmd) => return Ok(r),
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
        Err(format!("command 0x{:02X} failed: {}", cmd, last))
    }

    fn cmd(&mut self, cmd: u8) -> Result<Vec<u8>, String> {
        let r = self.xfer(pack(cmd, 0, 0, &[]))?;
        if r.len() < 7 {
            return Err(format!("short reply to 0x{:02X}", cmd));
        }
        Ok(r)
    }

    fn read_row(&mut self, addr: u16, len: usize) -> Result<Vec<u8>, String> {
        let r = self.xfer(pack(8, addr, len as u8, &[]))?;
        if r.len() < 5 + len {
            return Err(format!("short EEPROM reply at 0x{:04X}", addr));
        }
        Ok(r[5..5 + len].to_vec())
    }

    fn write_row(&mut self, addr: u16, data: &[u8]) -> Result<(), String> {
        self.xfer(pack(7, addr, data.len() as u8, data)).map(|_| ())
    }

    fn patch(&mut self, addr: u16, len: usize, edits: &[(usize, u8)]) -> Result<(), String> {
        let mut b = self.read_row(addr, len)?;
        for &(i, v) in edits {
            b[i] = v;
            b[i + 1] = inv(v);
        }
        self.write_row(addr, &b)
    }

    fn read_stages(&mut self, count: usize) -> Vec<u32> {
        let want = count.clamp(1, 8);
        let mut best: Option<(u32, DpiGroup, Vec<(u32, u32)>)> = None;
        let reg = self.group;
        let mut consider = |group: DpiGroup, pairs: Vec<(u32, u32)>, crc_ok: bool| {
            let n = pairs.iter().filter(|&&(x, y)| (50..=42000).contains(&x) && x % 10 == 0 && x == y).count() as u32;
            let score = n * 10 + (group == reg) as u32 + if crc_ok { 1000 } else { 0 };
            if score >= 10 && best.as_ref().map_or(true, |b| score > b.0) {
                best = Some((score, group, pairs));
            }
        };
        let mut m = Vec::new();
        let mut crc_ok = true;
        let mut m_ok = true;
        for i in 0..want {
            match self.read_row(PAW3955 + 6 * i as u16, 6) {
                Ok(r) => {
                    crc_ok &= r[5] == inv(r[..5].iter().fold(0u8, |a, &x| a.wrapping_add(x)));
                    let x = ((r[0] as u32 | (r[1] as u32) << 8) + 1) * if r[4] & 1 != 0 { 2 } else { 1 };
                    let y = ((r[2] as u32 | (r[3] as u32) << 8) + 1) * if r[4] & 16 != 0 { 2 } else { 1 };
                    m.push((x, y));
                }
                Err(_) => {
                    m_ok = false;
                    break;
                }
            }
        }
        if m_ok {
            consider(DpiGroup::M, m, crc_ok);
        }
        let mut flat = Vec::new();
        for a in DPI_ROWS {
            match self.read_row(a, 8) {
                Ok(r) => flat.extend(r),
                Err(_) => break,
            }
        }
        if flat.len() == 32 {
            for g in [DpiGroup::A, DpiGroup::B] {
                let dec = if g == DpiGroup::A { decode_a } else { decode_b };
                let pairs = (0..want).map(|i| (dec(flat[4 * i], flat[4 * i + 2] & 15), dec(flat[4 * i + 1], flat[4 * i + 2] >> 4))).collect();
                consider(g, pairs, false);
            }
        }
        match best {
            Some((_, g, pairs)) => {
                self.group = g;
                let mut v: Vec<u32> = pairs.iter().map(|p| p.0).collect();
                while v.last() == Some(&0) {
                    v.pop();
                }
                v
            }
            None => Vec::new(),
        }
    }

    fn range(&self) -> (u32, u32, u32) {
        match self.group {
            DpiGroup::A => (10, 42000, 10),
            DpiGroup::B => (50, 42000, 50),
            _ => (50, 42000, 10),
        }
    }
}

impl MouseDriver for CompxDriver {
    fn read_all(&mut self) -> Result<MouseState, String> {
        let mut s = MouseState { name: self.name.clone(), family: "COMPX".into(), connection: Some("Wireless".into()), rates_hz: RATES.iter().map(|r| r.0).collect::<Vec<_>>(), ..Default::default() };
        s.rates_hz.sort();
        let mouse_fw = self.cmd(0x12).ok().map(|r| fmt_fw(r[5], r[6]));
        let dongle_fw = self.cmd(0x1D).ok().map(|r| fmt_fw(r[5], r[6]));
        s.firmware = match (&mouse_fw, &dongle_fw) {
            (Some(m), Some(d)) => Some(format!("{} (dongle {})", m, d)),
            (Some(m), None) => Some(m.clone()),
            (None, Some(d)) => Some(format!("dongle {}", d)),
            _ => None,
        };
        if let Ok(r) = self.cmd(0x04) {
            s.battery = Some(r[5]);
            s.charging = Some(r[6] != 0);
        }
        s.cid_mid = self.cmd(0x10).ok().map(|r| format!("{},{}", r[5], r[6]));
        self.cid_mid = s.cid_mid.clone();
        self.mouse_fw = mouse_fw;
        let mut count = 4;
        if let Ok(r) = self.read_row(0x00, 10) {
            s.rate_hz = RATES.iter().find(|x| x.1 == r[0]).map(|x| x.0);
            if (1..=8).contains(&r[2]) {
                count = r[2] as usize;
            }
            s.active_stage = Some(r[4] as usize);
        }
        if let Ok(r) = self.read_row(0x0A, 2) {
            let mm = (r[0] as f32 + 6.0) / 10.0;
            if (0.7..=1.7001).contains(&mm) {
                s.lod_mm = Some(mm);
            }
        }
        if let Ok(r) = self.read_row(0xA9, 10) {
            s.debounce_ms = Some(r[0] as u32);
            s.sleep_s = Some(r[4] as u32 * 10);
        }
        if let Ok(r) = self.read_row(0xB5, 6) {
            s.sensor_mode = MODE_FROM_WIRE.get(r[4] as usize).copied();
        }
        s.dpi_stages = self.read_stages(count);
        if let Ok(r) = self.read_row(0xA9, 10) {
            s.motion_sync = Some(r[2] != 0);
            s.angle_snap = Some(r[6] != 0);
            s.ripple = Some(r[8] != 0);
        }
        s.profile = self.cmd(0x0E).ok().map(|r| r[5]);
        s.profile_count = 4;
        if let Ok(r) = self.read_row(LIGHT, 8) {
            s.dpi_light = Some(if r[6] != 0 { if r[0] == 2 { 2 } else { 1 } } else { 0 });
        }
        if let Ok(rows) = (0..3).map(|i| self.read_row(KEYS + 8 * i, 8)).collect::<Result<Vec<_>, _>>() {
            s.buttons = rows.concat().chunks(4).map(|k| decode_key(k[0], k[1], k[2])).collect();
        }
        if let Some(a) = s.active_stage {
            if !s.dpi_stages.is_empty() {
                s.active_stage = Some(a.min(s.dpi_stages.len() - 1));
            }
        }
        let (mn, mx, st) = self.range();
        s.dpi_min = mn;
        s.dpi_max = mx;
        s.dpi_step = st;
        if s.battery.is_none() && s.rate_hz.is_none() && s.cid_mid.is_none() {
            return Err("mouse did not answer (asleep or out of range)".into());
        }
        Ok(s)
    }

    fn set_rate(&mut self, hz: u32) -> Result<(), String> {
        let code = RATES.iter().find(|x| x.0 == hz).ok_or_else(|| format!("unsupported polling rate {} Hz", hz))?.1;
        self.patch(0x00, 10, &[(0, code)])
    }

    fn set_dpi_stages(&mut self, stages: &[u32], active: usize) -> Result<(), String> {
        if stages.is_empty() || stages.len() > 8 || active >= stages.len() {
            return Err("need 1 to 8 DPI stages and a valid active stage".into());
        }
        if !matches!(self.group, DpiGroup::A | DpiGroup::B | DpiGroup::M) {
            return Err("DPI format unknown for this sensor".into());
        }
        if self.group == DpiGroup::M {
            for (i, &v) in stages.iter().enumerate() {
                if !(1..=65536).contains(&v) {
                    return Err(format!("DPI {} is out of range", v));
                }
                let base = v - 1;
                let (lo, hi) = ((base & 0xFF) as u8, ((base >> 8) & 0xFF) as u8);
                let p = [lo, hi, lo, hi, 0];
                let crc = inv(p.iter().fold(0u8, |a, &x| a.wrapping_add(x)));
                self.write_row(PAW3955 + 6 * i as u16, &[p[0], p[1], p[2], p[3], p[4], crc])?;
            }
        } else {
            let enc: Vec<(u8, u8)> = stages.iter().map(|&v| if self.group == DpiGroup::A { encode_a(v) } else { encode_b(v) }).collect::<Result<_, _>>()?;
            for r in 0..stages.len().div_ceil(2) {
                let mut b = self.read_row(DPI_ROWS[r], 8)?;
                for h in 0..2 {
                    if let Some(&(byte, nib)) = enc.get(2 * r + h) {
                        let o = 4 * h;
                        let mode = ((nib & 15) << 4) | (nib & 15);
                        b[o] = byte;
                        b[o + 1] = byte;
                        b[o + 2] = mode;
                        b[o + 3] = inv(byte.wrapping_add(byte).wrapping_add(mode));
                    }
                }
                self.write_row(DPI_ROWS[r], &b)?;
            }
        }
        let b = self.read_row(0x00, 10)?;
        if b[4] as usize != active {
            return Err("DPI values saved, but switching the active stage is not confirmed to work on this mouse yet".into());
        }
        Ok(())
    }

    fn set_lod(&mut self, mm: f32) -> Result<(), String> {
        let tenths = (mm * 10.0).round() as i32;
        let code = if self.lod_continuous {
            let c = tenths - 6;
            if !(1..=11).contains(&c) {
                return Err(format!("lift-off {} mm is outside 0.7 to 1.7 mm", mm));
            }
            c as u8
        } else {
            match tenths {
                10 => 1,
                20 => 2,
                7 if self.lod_fixed_07 => 3,
                _ => return Err(format!("lift-off {} mm is not a fixed level of this mouse", mm)),
            }
        };
        self.write_row(0x0A, &[code, inv(code)])
    }

    fn set_debounce(&mut self, ms: u32) -> Result<(), String> {
        if ms > 255 {
            return Err("debounce must be 0 to 255 ms".into());
        }
        self.patch(0xA9, 10, &[(0, ms as u8)])
    }

    fn set_sleep(&mut self, seconds: u32) -> Result<(), String> {
        let units = (seconds + 5) / 10;
        if units > 255 {
            return Err("sleep time must be at most 2550 s".into());
        }
        self.patch(0xA9, 10, &[(4, units as u8)])?;
        self.patch(0xB5, 6, &[(0, 1), (2, units as u8)])
    }

    fn set_sensor_mode(&mut self, mode: u8) -> Result<(), String> {
        let raw = MODE_FROM_WIRE.iter().position(|&m| m == mode).ok_or("unknown sensor performance mode")?;
        if mode == 5 && !supports_max(&self.cid_mid, &self.mouse_fw) {
            return Err("Competitive Max is not available on this mouse/firmware".into());
        }
        self.patch(0xB5, 6, &[(4, raw as u8)])
    }

    fn set_toggle(&mut self, which: Toggle, on: bool) -> Result<(), String> {
        let at = match which {
            Toggle::MotionSync => 2,
            Toggle::AngleSnap => 6,
            Toggle::Ripple => 8,
            Toggle::ScrollAntiMistouch => return Err("scroll anti-mistouch is not available on this mouse".into()),
        };
        self.patch(0xA9, 10, &[(at, on as u8)])
    }

    fn set_profile(&mut self, index: u8) -> Result<(), String> {
        if index > 3 {
            return Err("profile must be 0 to 3".into());
        }
        self.xfer(pack(0x0F, 0, 1, &[index])).map(|_| ())
    }

    fn set_dpi_light(&mut self, mode: u8) -> Result<(), String> {
        if mode > 2 {
            return Err("DPI light mode must be 0, 1 or 2".into());
        }
        let mut b = self.read_row(LIGHT, 8)?;
        let (m, e) = (if mode == 2 { 2 } else { 1 }, (mode != 0) as u8);
        b[0] = m;
        b[1] = inv(m);
        b[6] = e;
        b[7] = inv(e);
        self.write_row(LIGHT, &b)
    }

    fn set_button(&mut self, index: usize, action: &ButtonAction) -> Result<(), String> {
        if index > 5 {
            return Err("button index must be 0 to 5".into());
        }
        let [c, v1, v2] = encode_key(action)?;
        let crc = 85u8.wrapping_sub(c.wrapping_add(v1).wrapping_add(v2));
        self.write_row(KEYS + 4 * index as u16, &[c, v1, v2, crc])
    }

    fn pair_start(&mut self) -> Result<(), String> {
        let ids = self.cid_mid.as_ref().and_then(|s| s.split_once(',')).and_then(|(c, m)| Some([c.parse::<u8>().ok()?, m.parse::<u8>().ok()?]));
        let ids = ids.ok_or("mouse model unknown, read the mouse first")?;
        self.xfer(pack(5, 0, 2, &ids)).map(|_| ())
    }

    fn pair_status(&mut self) -> Result<PairStatus, String> {
        let r = self.cmd(0x06)?;
        Ok(if r[5] == 3 { PairStatus::Paired } else { PairStatus::Waiting })
    }

    fn factory_reset(&mut self) -> Result<(), String> {
        self.xfer(pack(9, 0, 0, &[])).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::MockHid;
    use crate::registry::Family;
    use std::sync::{Arc, Mutex};

    type Eeprom = Arc<Mutex<Vec<u8>>>;
    type Log = Arc<Mutex<Vec<Vec<u8>>>>;

    fn resolved(g: DpiGroup) -> Resolved {
        Resolved { name: "T".into(), family: Family::Compx, code: "x".into(), dpi_group: g, lod_continuous: true, lod_fixed_07: false, receiver: false }
    }

    fn rig(g: DpiGroup, scripted: Vec<(u8, Vec<u8>)>) -> (CompxDriver, Eeprom, Log) {
        let ee: Eeprom = Arc::new(Mutex::new(vec![0u8; 0x2000]));
        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let (e2, l2) = (ee.clone(), log.clone());
        let mut m = MockHid::new(8, 16);
        m.responder = Some(Box::new(move |f: &[u8]| {
            l2.lock().unwrap().push(f.to_vec());
            let a = ((f[2] as usize) << 8) | f[3] as usize;
            let n = f[4] as usize;
            let mut r = vec![f[0], 0, f[2], f[3], f[4]];
            match f[0] {
                8 => r.extend_from_slice(&e2.lock().unwrap()[a..a + n]),
                7 => e2.lock().unwrap()[a..a + n].copy_from_slice(&f[5..5 + n]),
                c => match scripted.iter().find(|s| s.0 == c) {
                    Some(s) => r.extend_from_slice(&s.1),
                    None => return None,
                },
            }
            r.resize(16, 0);
            Some(r)
        }));
        (CompxDriver::new(Box::new(m), &resolved(g)), ee, log)
    }

    fn put(ee: &Eeprom, a: usize, d: &[u8]) {
        ee.lock().unwrap()[a..a + d.len()].copy_from_slice(d);
    }

    fn writes(log: &Log) -> Vec<Vec<u8>> {
        log.lock().unwrap().iter().filter(|f| f[0] == 7).cloned().collect()
    }

    fn hex(s: &str) -> Vec<u8> {
        s.split_whitespace().map(|x| u8::from_str_radix(x, 16).unwrap()).collect()
    }

    #[test]
    fn checksum_helper() {
        assert_eq!(pack(4, 0, 0, &[])[15], 0x49);
        assert_eq!(pack(0x12, 0, 0, &[])[15], 0x3B);
        assert_eq!(pack(0x16, 0, 10, &[1])[15], 0x2C);
        assert_eq!(pack(9, 0, 0, &[])[15], 0x44);
    }

    #[test]
    fn battery_vector() {
        let (mut d, _e, log) = rig(DpiGroup::A, vec![(4, vec![87, 1, 0x0F, 0xA0])]);
        let r = d.cmd(4).unwrap();
        assert_eq!(log.lock().unwrap()[0], hex("04 00 00 00 00 00 00 00 00 00 00 00 00 00 00 49"));
        assert_eq!((r[5], r[6]), (87, 1));
    }

    #[test]
    fn rate_vector() {
        let (mut d, _e, log) = rig(DpiGroup::A, vec![]);
        d.set_rate(1000).unwrap();
        assert_eq!(writes(&log), vec![hex("07 00 00 00 0A 01 54 00 00 00 00 00 00 00 00 E7")]);
        assert!(d.set_rate(999).is_err());
    }

    #[test]
    fn dpi_vectors() {
        for (g, want) in [
            (DpiGroup::A, "07 00 00 0C 08 4F 4F 00 B7 00 00 00 00 00 00 DD"),
            (DpiGroup::B, "07 00 00 0C 08 0F 0F 00 37 00 00 00 00 00 00 DD"),
            (DpiGroup::M, "07 00 1B 00 06 1F 03 1F 03 00 11 00 00 00 00 D0"),
        ] {
            let (mut d, _e, log) = rig(g, vec![]);
            d.set_dpi_stages(&[800], 0).unwrap();
            assert_eq!(writes(&log)[0], hex(want));
        }
        assert_eq!(encode_a(1600).unwrap(), (0x9F, 0));
        assert_eq!(encode_a(3200).unwrap(), (0x3F, 4));
        assert_eq!(encode_b(1600).unwrap(), (0x1F, 0));
        assert_eq!(encode_b(3200).unwrap(), (0x3F, 0));
        assert_eq!(decode_a(0x3F, 4), 3200);
        assert!(encode_a(10020).is_err());
        let (mut d, _e, _l) = rig(DpiGroup::X, vec![]);
        assert!(d.set_dpi_stages(&[800], 0).is_err());
    }

    #[test]
    fn read_all_parse() {
        let (mut d, ee, _l) = rig(
            DpiGroup::A,
            vec![(0x12, vec![1, 0x0A]), (0x1D, vec![2, 5]), (4, vec![87, 1, 0x0F, 0xA0]), (0x10, vec![2, 36])],
        );
        put(&ee, 0, &[0x01, 0x54, 4, 81, 1, 84, 0, 0, 0, 0]);
        put(&ee, 0x0A, &[5, 80]);
        put(&ee, 0xA9, &[4, 81, 0, 85, 6, 79, 0, 85, 0, 85]);
        put(&ee, 0xB5, &[1, 84, 6, 79, 1, 84]);
        let mut row = [0u8; 32];
        for (i, v) in [800u32, 1600, 3200, 400].iter().enumerate() {
            let (b, n) = encode_a(*v).unwrap();
            let mode = ((n & 15) << 4) | (n & 15);
            row[4 * i..4 * i + 4].copy_from_slice(&[b, b, mode, inv(b.wrapping_add(b).wrapping_add(mode))]);
        }
        for r in 0..4 {
            put(&ee, DPI_ROWS[r] as usize, &row[8 * r..8 * r + 8]);
        }
        let s = d.read_all().unwrap();
        assert_eq!(s.name, "T");
        assert_eq!(s.family, "COMPX");
        assert_eq!(s.firmware.as_deref(), Some("1.0a (dongle 2.05)"));
        assert_eq!(s.cid_mid.as_deref(), Some("2,36"));
        assert_eq!((s.battery, s.charging), (Some(87), Some(true)));
        assert_eq!(s.connection.as_deref(), Some("Wireless"));
        assert_eq!(s.rate_hz, Some(1000));
        assert_eq!(s.rates_hz, vec![125, 250, 500, 1000, 2000, 4000, 8000]);
        assert_eq!(s.dpi_stages, vec![800, 1600, 3200, 400]);
        assert_eq!(s.active_stage, Some(1));
        assert_eq!((s.dpi_min, s.dpi_max, s.dpi_step), (10, 42000, 10));
        assert!((s.lod_mm.unwrap() - 1.1).abs() < 1e-4);
        assert_eq!(s.debounce_ms, Some(4));
        assert_eq!(s.sleep_s, Some(60));
        assert_eq!(s.sensor_mode, Some(4));
    }

    #[test]
    fn read_all_group_m_and_asleep() {
        let (mut d, ee, _l) = rig(DpiGroup::X, vec![(4, vec![50, 0, 0, 0])]);
        put(&ee, 0, &[0x01, 0x54, 2, 83, 0, 85, 0, 0, 0, 0]);
        put(&ee, PAW3955 as usize, &[0x1F, 0x03, 0x1F, 0x03, 0, 0x11, 0x3F, 0x06, 0x3F, 0x06, 0, 0xCB]);
        let s = d.read_all().unwrap();
        assert_eq!(s.dpi_stages, vec![800, 1600]);
        assert_eq!(d.group, DpiGroup::M);
        let m = MockHid::new(8, 16);
        let mut d = CompxDriver::new(Box::new(m), &resolved(DpiGroup::A));
        assert!(d.read_all().is_err());
    }

    #[test]
    fn fifo_and_retry() {
        let mut m = MockHid::new(8, 16);
        m.replies.push_back(vec![0x0A, 0, 0, 0, 0, 1]);
        m.replies.push_back(vec![4, 0, 0, 0, 0, 10, 0, 0, 0]);
        m.replies.push_back(vec![4, 0, 0, 0, 0, 20, 0, 0, 0]);
        let mut d = CompxDriver::new(Box::new(m), &resolved(DpiGroup::A));
        assert_eq!(d.cmd(4).unwrap()[5], 10);
        assert_eq!(d.cmd(4).unwrap()[5], 20);
        assert!(d.cmd(4).is_err());

        let log: Log = Arc::new(Mutex::new(Vec::new()));
        let l2 = log.clone();
        let mut m = MockHid::new(8, 16);
        m.responder = Some(Box::new(move |f: &[u8]| {
            let mut l = l2.lock().unwrap();
            l.push(f.to_vec());
            if l.len() < 3 { None } else { Some(vec![f[0], 0, 0, 0, 0, 99, 0, 0]) }
        }));
        let mut d = CompxDriver::new(Box::new(m), &resolved(DpiGroup::A));
        assert_eq!(d.cmd(4).unwrap()[5], 99);
        let l = log.lock().unwrap();
        assert_eq!(l.len(), 3);
        assert!(l.iter().all(|f| *f == l[0]));
        drop(l);
        let (mut d, _e, log) = rig(DpiGroup::A, vec![]);
        assert!(d.cmd(0x12).is_err());
        assert_eq!(log.lock().unwrap().len(), 3);
    }

    #[test]
    fn setters_preserve_neighbours() {
        let (mut d, ee, _l) = rig(DpiGroup::A, vec![]);
        let rate_row = [0xFF, 0xFF, 4, 81, 2, 83, 9, 8, 7, 6];
        put(&ee, 0, &rate_row);
        d.set_rate(500).unwrap();
        assert_eq!(&ee.lock().unwrap()[0..10], &[0x02, 83, 4, 81, 2, 83, 9, 8, 7, 6]);

        put(&ee, 0xA9, &[1, 84, 1, 84, 6, 79, 1, 84, 1, 84]);
        d.set_debounce(8).unwrap();
        assert_eq!(&ee.lock().unwrap()[0xA9..0xB3], &[8, 77, 1, 84, 6, 79, 1, 84, 1, 84]);

        put(&ee, 0xB5, &[0, 85, 1, 84, 2, 83]);
        d.set_sleep(120).unwrap();
        assert_eq!(&ee.lock().unwrap()[0xA9..0xB3], &[8, 77, 1, 84, 12, 73, 1, 84, 1, 84]);
        assert_eq!(&ee.lock().unwrap()[0xB5..0xBB], &[1, 84, 12, 73, 2, 83]);

        d.set_sensor_mode(4).unwrap();
        assert_eq!(&ee.lock().unwrap()[0xB5..0xBB], &[1, 84, 12, 73, 1, 84]);
        assert!(d.set_sensor_mode(5).is_err());
        assert!(d.set_sensor_mode(3).is_err());

        put(&ee, 0x0C, &[1, 2, 3, 4, 0xAA, 0xBB, 0xCC, 0xDD]);
        put(&ee, 0x14, &[9, 9, 9, 9, 8, 8, 8, 8]);
        put(&ee, 0x00, &[0x02, 83, 1, 84, 0, 85, 9, 8, 7, 6]);
        d.set_dpi_stages(&[800], 0).unwrap();
        assert_eq!(&ee.lock().unwrap()[0x0C..0x14], &[0x4F, 0x4F, 0, 0xB7, 0xAA, 0xBB, 0xCC, 0xDD]);
        assert_eq!(&ee.lock().unwrap()[0x14..0x1C], &[9, 9, 9, 9, 8, 8, 8, 8]);
        assert_eq!(&ee.lock().unwrap()[0..10], &[0x02, 83, 1, 84, 0, 85, 9, 8, 7, 6]);

        let e = d.set_dpi_stages(&[800, 1600, 3200], 2).unwrap_err();
        assert!(e.contains("active stage"));
        assert_eq!(&ee.lock().unwrap()[0x14..0x18], &[0x3F, 0x3F, 0x44, 0x93]);
        assert_eq!(&ee.lock().unwrap()[0x18..0x1C], &[8, 8, 8, 8]);

        d.set_lod(1.1).unwrap();
        assert_eq!(&ee.lock().unwrap()[0x0A..0x0C], &[5, 80]);
        assert!(d.set_lod(2.5).is_err());
    }

    #[test]
    fn extras_frames() {
        let (mut d, _e, log) = rig(DpiGroup::A, vec![(5, vec![]), (9, vec![])]);
        d.set_toggle(Toggle::AngleSnap, true).unwrap();
        assert_eq!(writes(&log), vec![hex("07 00 00 A9 0A 00 00 00 00 00 00 01 54 00 00 3E")]);
        assert!(d.set_toggle(Toggle::ScrollAntiMistouch, true).is_err());
        d.cid_mid = Some("2,49".into());
        log.lock().unwrap().clear();
        d.pair_start().unwrap();
        assert_eq!(log.lock().unwrap()[0], hex("05 00 00 00 02 02 31 00 00 00 00 00 00 00 00 13"));
        d.cid_mid = Some("0,0".into());
        log.lock().unwrap().clear();
        d.pair_start().unwrap();
        assert_eq!(log.lock().unwrap()[0], hex("05 00 00 00 02 00 00 00 00 00 00 00 00 00 00 46"));
        d.cid_mid = None;
        assert!(d.pair_start().is_err());
        log.lock().unwrap().clear();
        d.factory_reset().unwrap();
        assert_eq!(log.lock().unwrap()[0], hex("09 00 00 00 00 00 00 00 00 00 00 00 00 00 00 44"));
        let (mut d, _e, log) = rig(DpiGroup::A, vec![(0x0F, vec![])]);
        d.set_profile(1).unwrap();
        assert_eq!(log.lock().unwrap()[0][..6], hex("0F 00 00 00 01 01")[..]);
        assert!(d.set_profile(4).is_err());
        let (mut d, _e, _l) = rig(DpiGroup::A, vec![(6, vec![3]), (6, vec![0])]);
        assert_eq!(d.pair_status().unwrap(), PairStatus::Paired);
        let (mut d, _e, _l) = rig(DpiGroup::A, vec![(6, vec![1])]);
        assert_eq!(d.pair_status().unwrap(), PairStatus::Waiting);
    }

    #[test]
    fn toggles_light_preserve_neighbours() {
        let (mut d, ee, _l) = rig(DpiGroup::A, vec![]);
        put(&ee, 0xA9, &[7, 78, 0, 85, 9, 8, 0, 85, 0, 85]);
        d.set_toggle(Toggle::MotionSync, true).unwrap();
        d.set_toggle(Toggle::Ripple, true).unwrap();
        assert_eq!(&ee.lock().unwrap()[0xA9..0xB3], &[7, 78, 1, 84, 9, 8, 0, 85, 1, 84]);
        d.set_toggle(Toggle::MotionSync, false).unwrap();
        assert_eq!(&ee.lock().unwrap()[0xAB..0xAD], &[0, 85]);
        put(&ee, 0x4C, &[1, 84, 255, 86, 3, 82, 0, 85]);
        d.set_dpi_light(2).unwrap();
        assert_eq!(&ee.lock().unwrap()[0x4C..0x54], &[2, 83, 255, 86, 3, 82, 1, 84]);
        d.set_dpi_light(0).unwrap();
        assert_eq!(&ee.lock().unwrap()[0x4C..0x54], &[1, 84, 255, 86, 3, 82, 0, 85]);
        assert!(d.set_dpi_light(3).is_err());
    }

    #[test]
    fn buttons_read_write() {
        let (mut d, ee, log) = rig(DpiGroup::A, vec![(0x0E, vec![2]), (0x12, vec![1, 0x0A]), (4, vec![87, 1, 0x0F, 0xA0])]);
        put(&ee, 0x60, &[1, 1, 0, 84, 1, 0, 0, 84, 2, 1, 0, 82, 5, 0, 0, 80, 4, 20, 3, 58, 9, 255, 0, 77]);
        put(&ee, 0xA9, &[4, 81, 1, 84, 6, 79, 0, 85, 1, 84]);
        put(&ee, 0x4C, &[2, 83, 16, 69, 1, 84, 1, 84]);
        let s = d.read_all().unwrap();
        assert_eq!(s.buttons, vec![
            ButtonAction::Mouse(MouseButton::Left),
            ButtonAction::Disabled,
            ButtonAction::DpiCycle,
            ButtonAction::Other(vec![5, 0, 0]),
            ButtonAction::Other(vec![4, 20, 3]),
            ButtonAction::ProfileCycle,
        ]);
        assert_eq!((s.motion_sync, s.angle_snap, s.ripple), (Some(true), Some(false), Some(true)));
        assert_eq!((s.profile, s.profile_count, s.dpi_light), (Some(2), 4, Some(2)));
        log.lock().unwrap().clear();
        d.set_button(0, &ButtonAction::Mouse(MouseButton::Left)).unwrap();
        d.set_button(0, &ButtonAction::Disabled).unwrap();
        d.set_button(0, &ButtonAction::DpiCycle).unwrap();
        assert_eq!(
            writes(&log),
            vec![
                hex("07 00 00 60 04 01 01 00 53 00 00 00 00 00 00 00"),
                hex("07 00 00 60 04 01 00 00 54 00 00 00 00 00 00 00"),
                hex("07 00 00 60 04 02 01 00 52 00 00 00 00 00 00 00"),
            ]
            .into_iter()
            .map(|mut f: Vec<u8>| {
                f[15] = checksum(&f.clone().try_into().unwrap());
                f
            })
            .collect::<Vec<_>>()
        );
        let before = ee.lock().unwrap()[0x60..0x78].to_vec();
        assert!(d.set_button(3, &ButtonAction::Other(vec![5, 0, 0])).is_err());
        assert_eq!(ee.lock().unwrap()[0x64..0x78], before[4..]);
        assert_eq!(&ee.lock().unwrap()[0x60..0x64], &[2, 1, 0, 82]);
    }

    #[test]
    fn max_mode_gate() {
        assert!(supports_max(&Some("1,5".into()), &None));
        assert!(supports_max(&Some("2,36".into()), &Some("3.00".into())));
        assert!(!supports_max(&Some("2,36".into()), &Some("2.99".into())));
        assert!(!supports_max(&Some("2,36".into()), &Some("3.0a".into())));
        assert!(!supports_max(&Some("2,1".into()), &Some("9.99".into())));
    }
}
