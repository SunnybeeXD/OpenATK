use crate::hid::{self, DeviceInfo};
use crate::kb_registry::resolve_keyboard;
use crate::keyboard::{KeyInfo, Keyboard, KeyboardDriver, KeyboardState};
use crate::ui_logic as ul;
use eframe::egui::{self, Color32, RichText};
use std::collections::BTreeSet;
use std::sync::mpsc::Receiver;

pub struct FakeKeyboard {
    s: KeyboardState,
    names: [String; 4],
    keys: Vec<KeyInfo>,
}

const DEMO_MAP: [[u16; 15]; 5] = [
    [0x29, 0x1E, 0x1F, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x27, 0x2D, 0x2E, 0x2A, 0],
    [0x2B, 0x14, 0x1A, 0x08, 0x15, 0x17, 0x1C, 0x18, 0x0C, 0x12, 0x13, 0x2F, 0x30, 0x31, 0],
    [0x39, 0x04, 0x16, 0x07, 0x09, 0x0A, 0x0B, 0x0D, 0x0E, 0x0F, 0x33, 0x34, 0x28, 0, 0],
    [0xE1, 0x1D, 0x1B, 0x06, 0x19, 0x05, 0x11, 0x10, 0x36, 0x37, 0x38, 0xE5, 0x52, 0, 0],
    [0xE0, 0xE3, 0xE2, 0, 0, 0x2C, 0, 0, 0xE6, 0x5100, 0x50, 0x51, 0x4F, 0, 0],
];

impl FakeKeyboard {
    pub fn new() -> Self {
        let keys = (0..5u8)
            .flat_map(|r| (0..15u8).map(move |c| (r, c)))
            .filter(|(r, c)| DEMO_MAP[*r as usize][*c as usize] != 0)
            .map(|(r, c)| KeyInfo { row: r, col: c, keycode: DEMO_MAP[r as usize][c as usize], travel_mm: 1.5, rt_on: false, press_mm: 0.5, release_mm: 0.5 })
            .collect();
        FakeKeyboard {
            keys,
            s: KeyboardState {
                name: "Demo Keyboard".into(),
                rows: 5,
                cols: 15,
                key_count: 68,
                protocol: Some(4),
                firmware: Some("1.2.3".into()),
                travel_min: Some(0.1),
                travel_max: Some(3.4),
                travel_step: Some(0.01),
                rt_min: Some(0.01),
                rt_max: Some(3.4),
                rt_step: Some(0.01),
                dead_zone_top: Some(0.3),
                dead_zone_bottom: Some(0.3),
                light_effect: Some(6),
                light_speed: Some(128),
                light_rgb: Some([61, 220, 132]),
                light_brightness: Some(80),
                light_colorful: Some(false),
                sleep_minutes: Some(5),
                profile: Some(0),
                profile_count: 4,
                sample_actuation_mm: Some(1.5),
                sample_rt_on: Some(false),
                sample_rt_press_mm: Some(0.5),
                sample_rt_release_mm: Some(0.5),
                auto_calibration: Some(true),
                read_errors: vec!["Demo: example read error".into()],
            },
            names: ["Default".into(), "Gaming".into(), String::new(), String::new()],
        }
    }
}

impl KeyboardDriver for FakeKeyboard {
    fn read_all(&mut self) -> Result<KeyboardState, String> {
        Ok(self.s.clone())
    }
    fn set_back_light(&mut self, effect: u8, speed: u8, rgb: [u8; 3], brightness: u8) -> Result<(), String> {
        self.s.light_effect = Some(effect);
        self.s.light_speed = Some(speed);
        self.s.light_rgb = Some(rgb);
        self.s.light_brightness = Some(brightness.min(100));
        Ok(())
    }
    fn set_sleep_minutes(&mut self, minutes: u8) -> Result<(), String> {
        self.s.sleep_minutes = Some(minutes);
        Ok(())
    }
    fn set_profile(&mut self, index: u8) -> Result<(), String> {
        if index >= self.s.profile_count {
            return Err("profile out of range".into());
        }
        self.s.profile = Some(index);
        Ok(())
    }
    fn read_profile_name(&mut self, index: u8) -> Result<String, String> {
        self.names.get(index as usize).cloned().ok_or("profile out of range".into())
    }
    fn rename_profile(&mut self, index: u8, name: &str) -> Result<(), String> {
        let n = self.names.get_mut(index as usize).ok_or("profile out of range")?;
        *n = name.into();
        Ok(())
    }
    fn set_actuation_all(&mut self, mm: f32) -> Result<usize, String> {
        self.s.sample_actuation_mm = Some(mm);
        Ok(self.s.key_count)
    }
    fn set_rapid_trigger_all(&mut self, on: bool, press_mm: f32, release_mm: f32) -> Result<usize, String> {
        self.s.sample_rt_on = Some(on);
        self.s.sample_rt_press_mm = Some(press_mm);
        self.s.sample_rt_release_mm = Some(release_mm);
        Ok(self.s.key_count)
    }
    fn read_keys(&mut self) -> Result<Vec<KeyInfo>, String> {
        Ok(self.keys.clone())
    }
    fn set_keys(&mut self, keys: &[(u8, u8)], travel_mm: Option<f32>, rt: Option<(bool, f32, f32)>) -> Result<usize, String> {
        let mut n = 0;
        for (r, c) in keys {
            let k = self.keys.iter_mut().find(|k| k.row == *r && k.col == *c).ok_or("key position outside the matrix")?;
            if let Some(mm) = travel_mm {
                k.travel_mm = mm;
            }
            if let Some((on, p, l)) = rt {
                (k.rt_on, k.press_mm, k.release_mm) = (on, p, l);
            }
            n += 1;
        }
        Ok(n)
    }
    fn set_dead_zone(&mut self, top: f32, bottom: f32) -> Result<(), String> {
        self.s.dead_zone_top = Some(top);
        self.s.dead_zone_bottom = Some(bottom);
        Ok(())
    }
    fn calibration_start(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn calibration_finish(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn set_auto_calibration(&mut self, on: bool) -> Result<(), String> {
        self.s.auto_calibration = Some(on);
        Ok(())
    }
    fn reset_keymap(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn reset_device(&mut self) -> Result<(), String> {
        *self = FakeKeyboard::new();
        Ok(())
    }
}

pub enum KCmd {
    Refresh,
    Light(u8, u8, [u8; 3], u8),
    Sleep(u8),
    Profile(u8),
    Rename(u8, String),
    Actuation(f32),
    Rt(bool, f32, f32),
    Dead(f32, f32),
    ReadKeys,
    SetKeys(Vec<(u8, u8)>, Option<f32>, Option<(bool, f32, f32)>),
    CalStart,
    CalFinish,
    Auto(bool),
    ResetKeymap,
    ResetDevice,
}

pub struct Snap {
    state: KeyboardState,
    names: Option<Vec<String>>,
    keys: Option<Vec<KeyInfo>>,
}

pub enum KMsg {
    Connected(Result<Snap, String>),
    Done { err: Option<String>, note: Option<String>, refresh: bool, r: Result<Snap, String> },
}

fn snap(drv: &mut dyn KeyboardDriver, names: bool) -> Result<Snap, String> {
    let state = drv.read_all()?;
    let names = (names && state.profile.is_some()).then(|| (0..state.profile_count).map(|i| drv.read_profile_name(i).unwrap_or_default()).collect());
    Ok(Snap { state, names, keys: None })
}

pub fn run(info: DeviceInfo, rx: Receiver<KCmd>, send: impl Fn(KMsg)) {
    let drv: Result<Box<dyn KeyboardDriver>, String> = if info.path == "demo-kb" {
        Ok(Box::new(FakeKeyboard::new()))
    } else {
        hid::open(&info).map(|h| Box::new(Keyboard::new(h, resolve_keyboard(info.pid))) as Box<dyn KeyboardDriver>)
    };
    let mut drv = match drv {
        Ok(d) => d,
        Err(e) => return send(KMsg::Connected(Err(e))),
    };
    send(KMsg::Connected(snap(drv.as_mut(), true)));
    while let Ok(c) = rx.recv() {
        let refresh = matches!(c, KCmd::Refresh | KCmd::ReadKeys);
        let mut keys = None;
        let mut note = None;
        let wrote = |n: usize| Some(format!("Written to {n} keys"));
        let r = match c {
            KCmd::Refresh => Ok(()),
            KCmd::Light(e, s, c, b) => drv.read_all().and_then(|_| drv.set_back_light(e, s, c, b)),
            KCmd::Sleep(m) => drv.set_sleep_minutes(m),
            KCmd::Profile(i) => drv.set_profile(i),
            KCmd::Rename(i, n) => drv.rename_profile(i, &n),
            KCmd::Actuation(mm) => drv.set_actuation_all(mm).map(|n| note = wrote(n)),
            KCmd::Rt(on, p, r) => drv.set_rapid_trigger_all(on, p, r).map(|n| note = wrote(n)),
            KCmd::Dead(t, b) => drv.set_dead_zone(t, b),
            KCmd::ReadKeys => drv.read_keys().map(|k| keys = Some(k)),
            KCmd::SetKeys(ks, t, rt) => {
                let w = drv.set_keys(&ks, t, rt);
                let rd = drv.read_keys();
                keys = rd.as_ref().ok().cloned();
                w.map(|n| note = wrote(n)).and(rd.map(|_| ()))
            }
            KCmd::CalStart => drv.calibration_start(),
            KCmd::CalFinish => drv.calibration_finish(),
            KCmd::Auto(on) => drv.set_auto_calibration(on),
            KCmd::ResetKeymap => drv.reset_keymap(),
            KCmd::ResetDevice => drv.reset_device(),
        };
        send(KMsg::Done { err: r.err(), note, refresh, r: snap(drv.as_mut(), !refresh).map(|mut s| {
            s.keys = keys;
            s
        }) });
    }
}

#[derive(PartialEq)]
enum KTab {
    Lighting,
    Trigger,
    Keys,
    Profiles,
    Device,
}

#[derive(PartialEq)]
enum Confirm {
    CalStart,
    ResetKeymap,
    ResetDevice,
}

pub struct KbPane {
    s: KeyboardState,
    names: Vec<String>,
    tab: KTab,
    effect: u8,
    speed: u8,
    bright: u8,
    rgb: [u8; 3],
    act: f32,
    rt_on: bool,
    press: f32,
    release: f32,
    top: f32,
    bottom: f32,
    rename: String,
    keys: Vec<KeyInfo>,
    keys_asked: bool,
    picked: BTreeSet<(u8, u8)>,
    kact: f32,
    krt_on: bool,
    kpress: f32,
    krelease: f32,
    note: Option<String>,
    confirm: Option<Confirm>,
    vid: u16,
    pid: u16,
}

fn heading(ui: &mut egui::Ui, t: &str) {
    ui.add_space(10.0);
    ui.label(RichText::new(t).strong().size(15.0));
    ui.add_space(2.0);
}

fn range(lo: Option<f32>, hi: Option<f32>, step: Option<f32>) -> Option<(f32, f32, f32)> {
    Some((lo?, hi?, step.unwrap_or(0.01).max(0.001)))
}

fn mm_slider(ui: &mut egui::Ui, label: &str, v: &mut f32, (lo, hi, step): (f32, f32, f32)) {
    ui.horizontal(|ui| {
        ui.label(label);
        ui.add(egui::Slider::new(v, lo..=hi.max(lo)).step_by(step as f64).suffix(" mm"));
    });
    *v = ul::clamp_mm(*v, lo, hi, step);
}

impl KbPane {
    pub fn new(info: &DeviceInfo, snap: Snap) -> Self {
        let mut p = KbPane {
            s: KeyboardState::default(),
            names: Vec::new(),
            tab: KTab::Lighting,
            effect: 0,
            speed: 128,
            bright: 50,
            rgb: [255, 255, 255],
            act: 0.0,
            rt_on: false,
            press: 0.0,
            release: 0.0,
            top: 0.3,
            bottom: 0.3,
            rename: String::new(),
            keys: Vec::new(),
            keys_asked: false,
            picked: BTreeSet::new(),
            kact: 0.0,
            krt_on: false,
            kpress: 0.0,
            krelease: 0.0,
            note: None,
            confirm: None,
            vid: info.vid,
            pid: info.pid,
        };
        p.load(snap, false, None);
        p
    }

    pub fn load(&mut self, sn: Snap, refresh: bool, note: Option<String>) {
        if let Some(n) = sn.names {
            self.names = n;
        }
        if let Some(k) = sn.keys {
            self.picked.retain(|p| k.iter().any(|x| (x.row, x.col) == *p));
            self.keys = k;
        }
        let s = sn.state;
        if !refresh {
            self.note = note;
            self.effect = s.light_effect.unwrap_or(self.effect);
            self.speed = s.light_speed.unwrap_or(self.speed);
            self.bright = s.light_brightness.unwrap_or(self.bright);
            self.rgb = s.light_rgb.unwrap_or(self.rgb);
            self.act = s.sample_actuation_mm.or(s.travel_min).unwrap_or(self.act);
            self.rt_on = s.sample_rt_on.unwrap_or(self.rt_on);
            self.press = s.sample_rt_press_mm.or(s.rt_min).unwrap_or(self.press);
            self.release = s.sample_rt_release_mm.or(s.rt_min).unwrap_or(self.release);
            self.top = s.dead_zone_top.unwrap_or(self.top);
            self.bottom = s.dead_zone_bottom.unwrap_or(self.bottom);
            self.kact = s.sample_actuation_mm.or(s.travel_min).unwrap_or(self.kact);
            self.kpress = s.sample_rt_press_mm.or(s.rt_min).unwrap_or(self.kpress);
            self.krelease = s.sample_rt_release_mm.or(s.rt_min).unwrap_or(self.krelease);
            self.rename = s.profile.and_then(|p| self.names.get(p as usize)).cloned().unwrap_or_default();
        }
        self.s = s;
    }

    pub fn show(&mut self, ui: &mut egui::Ui, busy: bool, error: Option<&str>, saved: bool) -> Option<KCmd> {
        let ctx = ui.ctx().clone();
        let mut cmd = None;
        ui.horizontal(|ui| {
            ui.label(RichText::new(&self.s.name).strong().size(18.0));
            ui.separator();
            ui.label(format!("{} keys", self.s.key_count));
            if busy {
                ui.spinner();
            }
        });
        if let Some(e) = error {
            ui.colored_label(Color32::LIGHT_RED, e);
        } else if saved {
            ui.colored_label(Color32::LIGHT_GREEN, match &self.note {
                Some(n) => format!("Saved. {n}"),
                None => "Saved".into(),
            });
        }
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.tab, KTab::Lighting, "Lighting");
            ui.selectable_value(&mut self.tab, KTab::Trigger, "Trigger");
            ui.selectable_value(&mut self.tab, KTab::Keys, "Keys");
            ui.selectable_value(&mut self.tab, KTab::Profiles, "Profiles");
            ui.selectable_value(&mut self.tab, KTab::Device, "Device");
        });
        ui.separator();
        egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
            KTab::Lighting => self.lighting(ui, busy, &mut cmd),
            KTab::Trigger => self.trigger(ui, busy, &mut cmd),
            KTab::Keys => self.keys_tab(ui, busy, &mut cmd),
            KTab::Profiles => self.profiles(ui, busy, &mut cmd),
            KTab::Device => self.device(ui, busy, &mut cmd),
        });
        self.confirm_window(&ctx, &mut cmd);
        cmd
    }

    fn lighting(&mut self, ui: &mut egui::Ui, busy: bool, cmd: &mut Option<KCmd>) {
        heading(ui, "Back lamp");
        if self.s.light_effect.is_none() {
            ui.weak("This keyboard did not report its lighting.");
        } else {
            ui.horizontal(|ui| {
                ui.label("Effect");
                egui::ComboBox::from_id_salt("kb_effect").selected_text(ul::effect_label(self.effect)).show_ui(ui, |ui| {
                    for (id, l) in ul::effect_choices(self.effect) {
                        ui.selectable_value(&mut self.effect, id, l);
                    }
                });
            });
            if self.s.light_speed.is_some() {
                ui.horizontal(|ui| {
                    ui.label("Speed");
                    ui.add(egui::Slider::new(&mut self.speed, 0..=255));
                });
            }
            if self.s.light_brightness.is_some() {
                ui.horizontal(|ui| {
                    ui.label("Brightness");
                    ui.add(egui::Slider::new(&mut self.bright, 0..=100).suffix(" %"));
                });
            }
            if self.s.light_rgb.is_some() {
                ui.horizontal(|ui| {
                    ui.label("Colour");
                    ui.color_edit_button_srgb(&mut self.rgb);
                });
            }
            if ui.add_enabled(!busy, egui::Button::new("Apply")).clicked() {
                *cmd = Some(KCmd::Light(self.effect, self.speed, self.rgb, self.bright));
            }
        }
        if let Some(cur) = self.s.sleep_minutes {
            heading(ui, "Sleep after");
            ui.weak("Idle time before the keyboard sleeps to save power.");
            ui.horizontal_wrapped(|ui| {
                for (m, l) in ul::KB_SLEEP {
                    if ui.selectable_label(cur == m, l).clicked() && !busy {
                        *cmd = Some(KCmd::Sleep(m));
                    }
                }
            });
        }
    }

    fn trigger(&mut self, ui: &mut egui::Ui, busy: bool, cmd: &mut Option<KCmd>) {
        ui.weak("These settings are written to all keys. The keyboard keeps no single global value, so the values shown come from a sample key.");
        let travel = range(self.s.travel_min, self.s.travel_max, self.s.travel_step);
        let rt = range(self.s.rt_min, self.s.rt_max, self.s.rt_step);
        if let Some(r) = travel {
            heading(ui, "Actuation point");
            ui.weak(format!("Allowed range {:.2} to {:.2} mm", r.0, r.1));
            mm_slider(ui, "Actuation", &mut self.act, r);
            if ui.add_enabled(!busy, egui::Button::new("Apply to all keys")).clicked() {
                *cmd = Some(KCmd::Actuation(self.act));
            }
        }
        if let Some(r) = rt {
            heading(ui, "Rapid trigger");
            ui.weak(format!("Allowed range {:.2} to {:.2} mm", r.0, r.1));
            ui.checkbox(&mut self.rt_on, "Rapid trigger on");
            mm_slider(ui, "Press", &mut self.press, r);
            mm_slider(ui, "Release", &mut self.release, r);
            if ui.add_enabled(!busy, egui::Button::new("Apply to all keys")).clicked() {
                *cmd = Some(KCmd::Rt(self.rt_on, self.press, self.release));
            }
        }
        if self.s.dead_zone_top.is_some() && self.s.dead_zone_bottom.is_some() {
            heading(ui, "Dead zones");
            ui.weak("Allowed range 0.00 to 1.00 mm");
            mm_slider(ui, "Press down", &mut self.top, (0.0, 1.0, 0.01));
            mm_slider(ui, "Lift up", &mut self.bottom, (0.0, 1.0, 0.01));
            if ui.add_enabled(!busy, egui::Button::new("Apply to all keys")).clicked() {
                *cmd = Some(KCmd::Dead(self.top, self.bottom));
            }
        }
        if travel.is_none() && rt.is_none() && self.s.dead_zone_top.is_none() {
            ui.weak("This keyboard did not report any trigger settings.");
        }
    }

    fn keys_tab(&mut self, ui: &mut egui::Ui, busy: bool, cmd: &mut Option<KCmd>) {
        if !self.keys_asked && !busy {
            self.keys_asked = true;
            *cmd = Some(KCmd::ReadKeys);
        }
        if self.keys.is_empty() {
            ui.weak(if busy { "Reading keys..." } else { "No keys were read." });
        }
        let (cols, unit) = (self.s.cols as usize, 50.0f32);
        let mut clicked = None;
        for r in 0..self.s.rows {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                for c in 0..cols as u8 {
                    let Some(k) = self.keys.iter().find(|k| k.row == r && k.col == c) else {
                        continue;
                    };
                    let size = egui::vec2(unit * key_units(k.keycode) - 4.0, 46.0);
                    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
                    let on = self.picked.contains(&(r, c));
                    let v = ui.visuals();
                    let fill = if on { v.selection.bg_fill } else if resp.hovered() { v.widgets.hovered.bg_fill } else { v.widgets.inactive.bg_fill };
                    let stroke = if on { v.selection.stroke } else { v.widgets.inactive.bg_stroke };
                    let (weak, text) = (v.weak_text_color(), v.text_color());
                    let p = ui.painter();
                    p.rect(rect, 4.0, fill, stroke, egui::StrokeKind::Inside);
                    let font = egui::FontId::proportional(11.0);
                    p.text(rect.center_top() + egui::vec2(0.0, 7.0), egui::Align2::CENTER_CENTER, format!("{:.2}", k.travel_mm), font.clone(), weak);
                    p.text(rect.center(), egui::Align2::CENTER_CENTER, ul::keycode_label(k.keycode), egui::FontId::proportional(13.0), text);
                    if k.rt_on {
                        p.text(rect.center_bottom() - egui::vec2(0.0, 8.0), egui::Align2::CENTER_CENTER, format!("{:.2}/{:.2}", k.press_mm, k.release_mm), egui::FontId::proportional(9.0), weak);
                    }
                    if resp.on_hover_text(format!("row {r}, col {c}")).clicked() {
                        clicked = Some((r, c));
                    }
                }
            });
        }
        if let Some(p) = clicked {
            if !self.picked.remove(&p) {
                self.picked.insert(p);
                if let Some(k) = self.keys.iter().find(|k| (k.row, k.col) == p) {
                    (self.kact, self.krt_on, self.kpress, self.krelease) = (k.travel_mm, k.rt_on, k.press_mm, k.release_mm);
                }
            }
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Select all").clicked() {
                self.picked = self.keys.iter().map(|k| (k.row, k.col)).collect();
            }
            if ui.button("Clear").clicked() {
                self.picked.clear();
            }
            if ui.add_enabled(!busy, egui::Button::new("Reload keys")).clicked() {
                *cmd = Some(KCmd::ReadKeys);
            }
            ui.weak(format!("{} selected", self.picked.len()));
        });
        let ready = !busy && !self.picked.is_empty();
        let sel: Vec<(u8, u8)> = self.picked.iter().copied().collect();
        if let Some(r) = range(self.s.travel_min, self.s.travel_max, self.s.travel_step) {
            heading(ui, "Trigger travel");
            mm_slider(ui, "Travel", &mut self.kact, r);
            if ui.add_enabled(ready, egui::Button::new("Apply to selection")).clicked() {
                *cmd = Some(KCmd::SetKeys(sel.clone(), Some(self.kact), None));
            }
        }
        if let Some(r) = range(self.s.rt_min, self.s.rt_max, self.s.rt_step) {
            heading(ui, "Rapid trigger");
            ui.checkbox(&mut self.krt_on, "Enable on selected keys");
            mm_slider(ui, "Press", &mut self.kpress, r);
            mm_slider(ui, "Lift", &mut self.krelease, r);
            if ui.add_enabled(ready, egui::Button::new("Apply to selection")).clicked() {
                *cmd = Some(KCmd::SetKeys(sel, None, Some((self.krt_on, self.kpress, self.krelease))));
            }
        }
    }

    fn profiles(&mut self, ui: &mut egui::Ui, busy: bool, cmd: &mut Option<KCmd>) {
        let Some(cur) = self.s.profile else {
            ui.weak("This keyboard did not report its active profile.");
            return;
        };
        heading(ui, "Profile");
        ui.horizontal_wrapped(|ui| {
            for i in 0..self.s.profile_count {
                let l = ul::profile_label(i as usize, self.names.get(i as usize).map(String::as_str));
                if ui.selectable_label(cur == i, l).clicked() && !busy && cur != i {
                    *cmd = Some(KCmd::Profile(i));
                }
            }
        });
        heading(ui, "Rename active profile");
        let resp = ui.add(egui::TextEdit::singleline(&mut self.rename).char_limit(ul::KB_NAME_MAX));
        if resp.changed() {
            self.rename = ul::clamp_name(&self.rename);
        }
        ui.weak(format!("Up to {} characters", ul::KB_NAME_MAX));
        if ui.add_enabled(!busy && !self.rename.trim().is_empty(), egui::Button::new("Rename")).clicked() {
            *cmd = Some(KCmd::Rename(cur, self.rename.trim().to_string()));
        }
    }

    fn device(&mut self, ui: &mut egui::Ui, busy: bool, cmd: &mut Option<KCmd>) {
        egui::Grid::new("kb_dev").num_columns(2).show(ui, |ui| {
            let rows = [
                ("Name", self.s.name.clone()),
                ("Firmware", self.s.firmware.clone().unwrap_or_else(|| "unknown".into())),
                ("Protocol", self.s.protocol.map(|p| p.to_string()).unwrap_or_else(|| "unknown".into())),
                ("Matrix", format!("{} rows x {} columns", self.s.rows, self.s.cols)),
                ("VID", format!("{:04X}", self.vid)),
                ("PID", format!("{:04X}", self.pid)),
            ];
            for (k, v) in rows {
                ui.weak(k);
                ui.label(v);
                ui.end_row();
            }
        });
        if !self.s.read_errors.is_empty() {
            heading(ui, "Read errors");
            for e in &self.s.read_errors {
                ui.colored_label(Color32::LIGHT_RED, e);
            }
        }
        heading(ui, "Calibration");
        if let Some(mut on) = self.s.auto_calibration {
            if ui.add_enabled(!busy, egui::Checkbox::new(&mut on, "Auto calibration")).changed() {
                *cmd = Some(KCmd::Auto(on));
            }
        }
        ui.horizontal(|ui| {
            if ui.add_enabled(!busy, egui::Button::new("Start calibration")).clicked() {
                self.confirm = Some(Confirm::CalStart);
            }
            if ui.add_enabled(!busy, egui::Button::new("Finish calibration")).clicked() {
                *cmd = Some(KCmd::CalFinish);
            }
        });
        heading(ui, "Reset");
        ui.horizontal(|ui| {
            if ui.add_enabled(!busy, egui::Button::new("Reset keymap")).clicked() {
                self.confirm = Some(Confirm::ResetKeymap);
            }
            if ui.add_enabled(!busy, egui::Button::new("Reset device")).clicked() {
                self.confirm = Some(Confirm::ResetDevice);
            }
        });
    }

    fn confirm_window(&mut self, ctx: &egui::Context, cmd: &mut Option<KCmd>) {
        let Some(c) = &self.confirm else { return };
        let (title, text, go) = match c {
            Confirm::CalStart => ("Start calibration", "Keep your fingers off the keys until calibration has finished, then press Finish calibration.", "Start"),
            Confirm::ResetKeymap => ("Reset keymap", "All key assignments go back to default. Your keymap will be erased.", "Reset"),
            Confirm::ResetDevice => ("Reset device", "The keyboard goes back to its factory state. All your settings and data will be erased.", "Reset"),
        };
        let mut done = false;
        egui::Window::new(title).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label(text);
            ui.horizontal(|ui| {
                if ui.button(go).clicked() {
                    done = true;
                    *cmd = Some(match c {
                        Confirm::CalStart => KCmd::CalStart,
                        Confirm::ResetKeymap => KCmd::ResetKeymap,
                        Confirm::ResetDevice => KCmd::ResetDevice,
                    });
                }
                if ui.button("Cancel").clicked() {
                    done = true;
                }
            });
        });
        if done {
            self.confirm = None;
        }
    }
}


fn key_units(code: u16) -> f32 {
    if code >> 8 != 0 {
        return 1.0;
    }
    match code as u8 {
        0x2A | 0x2B | 0x31 => if code as u8 == 0x2A { 2.0 } else { 1.5 },
        0x39 => 1.75,
        0x28 | 0xE1 => 2.25,
        0xE0 | 0xE2 | 0xE3 => 1.25,
        0x2C => 6.25,
        _ => 1.0,
    }
}
