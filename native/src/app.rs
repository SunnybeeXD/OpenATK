#[cfg(windows)]
mod win {
    use crate::driver::{self, MouseDriver, MouseState};
    use crate::hid::{self, DeviceInfo};
    use crate::registry;
    use crate::ui_logic as ul;
    use eframe::egui::{self, Color32, RichText};
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::time::{Duration, Instant};

    struct FakeDriver(MouseState);

    impl FakeDriver {
        fn new() -> Self {
            FakeDriver(MouseState {
                name: "Demo Mouse".into(),
                family: "Demo".into(),
                firmware: Some("1.0.0".into()),
                cid_mid: Some("01/02".into()),
                battery: Some(76),
                charging: Some(false),
                connection: Some("Wireless".into()),
                rate_hz: Some(1000),
                rates_hz: vec![125, 250, 500, 1000, 2000, 4000, 8000],
                dpi_stages: vec![400, 800, 1600, 3200],
                active_stage: Some(1),
                dpi_min: 50,
                dpi_max: 26000,
                dpi_step: 50,
                lod_mm: Some(1.0),
                debounce_ms: Some(4),
                sleep_s: Some(120),
                sensor_mode: Some(0),
            })
        }
    }

    impl MouseDriver for FakeDriver {
        fn read_all(&mut self) -> Result<MouseState, String> {
            Ok(self.0.clone())
        }
        fn set_rate(&mut self, hz: u32) -> Result<(), String> {
            self.0.rate_hz = Some(hz);
            Ok(())
        }
        fn set_dpi_stages(&mut self, stages: &[u32], active: usize) -> Result<(), String> {
            if active >= stages.len() {
                return Err("active stage out of range".into());
            }
            self.0.dpi_stages = stages.to_vec();
            self.0.active_stage = Some(active);
            Ok(())
        }
        fn set_lod(&mut self, mm: f32) -> Result<(), String> {
            self.0.lod_mm = Some(mm);
            Ok(())
        }
        fn set_debounce(&mut self, ms: u32) -> Result<(), String> {
            self.0.debounce_ms = Some(ms);
            Ok(())
        }
        fn set_sleep(&mut self, seconds: u32) -> Result<(), String> {
            self.0.sleep_s = Some(seconds);
            Ok(())
        }
        fn set_sensor_mode(&mut self, mode: u8) -> Result<(), String> {
            if mode == 5 {
                return Err("Competitive Max is not available on this mouse".into());
            }
            self.0.sensor_mode = Some(mode);
            Ok(())
        }
    }

    enum Cmd {
        Refresh,
        Rate(u32),
        Dpi(Vec<u32>, usize),
        Lod(f32),
        Debounce(u32),
        Sleep(u32),
        Mode(u8),
    }

    enum Msg {
        Devices(Vec<DeviceInfo>),
        Connected(Result<MouseState, String>),
        Done(Option<String>, Result<MouseState, String>),
    }

    #[derive(PartialEq)]
    enum Tab {
        Basics,
        Device,
    }

    struct App {
        devices: Vec<DeviceInfo>,
        rx: Receiver<Msg>,
        tx: Sender<Msg>,
        ctx: egui::Context,
        cmd: Option<Sender<Cmd>>,
        connecting: bool,
        busy: bool,
        selected: Option<DeviceInfo>,
        state: Option<MouseState>,
        edit: Vec<u32>,
        edit_active: usize,
        lod: f32,
        tab: Tab,
        error: Option<String>,
        saved: bool,
        last_refresh: Instant,
    }

    fn demo_info() -> DeviceInfo {
        DeviceInfo { path: "demo".into(), vid: 0, pid: 0, usage_page: 0, usage: 0, product: "Demo Mouse".into(), report_id: 0, in_len: 0, out_len: 0 }
    }

    fn worker(mut drv: Box<dyn MouseDriver>, rx: Receiver<Cmd>, tx: Sender<Msg>, ctx: egui::Context) {
        while let Ok(c) = rx.recv() {
            let r = match c {
                Cmd::Refresh => Ok(()),
                Cmd::Rate(v) => drv.set_rate(v),
                Cmd::Dpi(s, a) => drv.set_dpi_stages(&s, a),
                Cmd::Lod(v) => drv.set_lod(v),
                Cmd::Debounce(v) => drv.set_debounce(v),
                Cmd::Sleep(v) => drv.set_sleep(v),
                Cmd::Mode(v) => drv.set_sensor_mode(v),
            };
            let _ = tx.send(Msg::Done(r.err(), drv.read_all()));
            ctx.request_repaint();
        }
    }

    impl App {
        fn new(cc: &eframe::CreationContext) -> Self {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            let (tx, rx) = channel();
            let demo = std::env::var_os("OPENATK_DEMO").is_some();
            let (t, ctx) = (tx.clone(), cc.egui_ctx.clone());
            std::thread::spawn(move || {
                let mut last = None;
                loop {
                    let list = if demo {
                        vec![demo_info()]
                    } else {
                        hid::enumerate().into_iter().filter(|d| registry::is_supported(d.vid, d.usage_page, d.usage)).collect()
                    };
                    if last.as_ref() != Some(&list) {
                        last = Some(list.clone());
                        if t.send(Msg::Devices(list)).is_err() {
                            break;
                        }
                        ctx.request_repaint();
                    }
                    std::thread::sleep(Duration::from_secs(2));
                }
            });
            App {
                devices: Vec::new(),
                rx,
                tx,
                ctx: cc.egui_ctx.clone(),
                cmd: None,
                connecting: false,
                busy: false,
                selected: None,
                state: None,
                edit: Vec::new(),
                edit_active: 0,
                lod: 1.0,
                tab: Tab::Basics,
                error: None,
                saved: false,
                last_refresh: Instant::now(),
            }
        }

        fn connect(&mut self, d: DeviceInfo) {
            let (ctx_tx, ctx_rx) = channel();
            let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
            let info = d.clone();
            self.cmd = Some(ctx_tx);
            self.selected = Some(d);
            self.state = None;
            self.error = None;
            self.saved = false;
            self.connecting = true;
            std::thread::spawn(move || {
                let drv: Result<Box<dyn MouseDriver>, String> = if info.path == "demo" {
                    Ok(Box::new(FakeDriver::new()))
                } else {
                    let r = registry::resolve(info.pid, info.usage_page, None);
                    hid::open(&info).and_then(|h| driver::connect(h, &r))
                };
                match drv {
                    Ok(mut dr) => {
                        let _ = tx.send(Msg::Connected(dr.read_all()));
                        ctx.request_repaint();
                        worker(dr, ctx_rx, tx, ctx);
                    }
                    Err(e) => {
                        let _ = tx.send(Msg::Connected(Err(e)));
                        ctx.request_repaint();
                    }
                }
            });
        }

        fn send(&mut self, c: Cmd) {
            if let Some(t) = &self.cmd {
                if t.send(c).is_ok() {
                    self.busy = true;
                    self.saved = false;
                }
            }
        }

        fn load(&mut self, s: MouseState) {
            self.edit = s.dpi_stages.clone();
            self.edit_active = s.active_stage.unwrap_or(0);
            if let Some(l) = s.lod_mm {
                self.lod = l;
            }
            self.state = Some(s);
        }

        fn poll(&mut self) {
            while let Ok(m) = self.rx.try_recv() {
                match m {
                    Msg::Devices(d) => self.devices = d,
                    Msg::Connected(r) => {
                        self.connecting = false;
                        match r {
                            Ok(s) => self.load(s),
                            Err(e) => {
                                self.error = Some(e);
                                self.cmd = None;
                                self.selected = None;
                            }
                        }
                    }
                    Msg::Done(err, r) => {
                        self.busy = false;
                        self.saved = err.is_none() && r.is_ok();
                        self.error = err;
                        self.last_refresh = Instant::now();
                        match r {
                            Ok(s) => self.load(s),
                            Err(e) => {
                                self.saved = false;
                                self.error.get_or_insert(e);
                            }
                        }
                    }
                }
            }
            if self.cmd.is_some() && !self.busy && self.state.is_some() && self.last_refresh.elapsed() > Duration::from_secs(15) {
                self.last_refresh = Instant::now();
                self.send(Cmd::Refresh);
                self.saved = false;
            }
        }
    }

    fn seg<T: PartialEq + Copy>(ui: &mut egui::Ui, cur: Option<T>, opts: &[(T, String)]) -> Option<T> {
        let mut out = None;
        ui.horizontal_wrapped(|ui| {
            for (v, l) in opts {
                if ui.selectable_label(cur == Some(*v), l).clicked() {
                    out = Some(*v);
                }
            }
        });
        out
    }

    fn heading(ui: &mut egui::Ui, t: &str) {
        ui.add_space(10.0);
        ui.label(RichText::new(t).strong().size(15.0));
        ui.add_space(2.0);
    }

    impl eframe::App for App {
        fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
            self.poll();
            ctx.request_repaint_after(Duration::from_secs(1));
            egui::SidePanel::left("devs").exact_width(210.0).show(ctx, |ui| {
                ui.add_space(6.0);
                ui.label(RichText::new("OpenATK").strong().size(20.0));
                ui.add_space(8.0);
                if self.devices.is_empty() {
                    ui.weak("No supported devices found");
                }
                let mut pick = None;
                for d in &self.devices {
                    let r = registry::resolve(d.pid, d.usage_page, None);
                    let name = if r.name.is_empty() { d.product.clone() } else { r.name };
                    let on = self.selected.as_ref() == Some(d);
                    ui.horizontal(|ui| {
                        ui.label(if on { RichText::new(name).strong() } else { RichText::new(name) });
                        if ui.add_enabled(!on && !self.connecting, egui::Button::new("Connect")).clicked() {
                            pick = Some(d.clone());
                        }
                    });
                }
                if let Some(d) = pick {
                    self.connect(d);
                }
            });
            egui::CentralPanel::default().show(ctx, |ui| {
                if self.connecting {
                    ui.label("Connecting...");
                }
                let Some(s) = self.state.clone() else {
                    if let Some(e) = &self.error {
                        ui.colored_label(Color32::LIGHT_RED, e);
                    } else if !self.connecting {
                        ui.weak("Select a device and press Connect");
                    }
                    return;
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(&s.name).strong().size(18.0));
                    ui.separator();
                    ui.label(ul::battery_text(s.battery, s.charging));
                    ui.separator();
                    ui.label(s.connection.clone().unwrap_or_else(|| "Connection unknown".into()));
                    if self.busy {
                        ui.spinner();
                    }
                });
                if let Some(e) = &self.error {
                    ui.colored_label(Color32::LIGHT_RED, e);
                } else if self.saved {
                    ui.colored_label(Color32::LIGHT_GREEN, "Saved");
                }
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.tab, Tab::Basics, "Basics");
                    ui.selectable_value(&mut self.tab, Tab::Device, "Device");
                });
                ui.separator();
                if self.tab == Tab::Device {
                    egui::Grid::new("dev").num_columns(2).show(ui, |ui| {
                        let sel = self.selected.clone();
                        let rows = [
                            ("Name", s.name.clone()),
                            ("Family", s.family.clone()),
                            ("Firmware", s.firmware.clone().unwrap_or_else(|| "unknown".into())),
                            ("CID/MID", s.cid_mid.clone().unwrap_or_else(|| "unknown".into())),
                            ("VID", sel.as_ref().map(|d| format!("{:04X}", d.vid)).unwrap_or_default()),
                            ("PID", sel.as_ref().map(|d| format!("{:04X}", d.pid)).unwrap_or_default()),
                        ];
                        for (k, v) in rows {
                            ui.weak(k);
                            ui.label(v);
                            ui.end_row();
                        }
                    });
                    return;
                }
                let mut cmd = None;
                egui::ScrollArea::vertical().show(ui, |ui| {
                    heading(ui, "Polling rate");
                    let o: Vec<_> = s.rates_hz.iter().map(|&h| (h, ul::rate_label(h))).collect();
                    if let Some(v) = seg(ui, s.rate_hz, &o) {
                        cmd = Some(Cmd::Rate(v));
                    }

                    heading(ui, "DPI stages");
                    for i in 0..self.edit.len() {
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut self.edit_active, i, format!("Stage {}", i + 1));
                            ui.add(egui::DragValue::new(&mut self.edit[i]).range(s.dpi_min..=s.dpi_max.max(s.dpi_min)).speed(s.dpi_step.max(1) as f64));
                            self.edit[i] = ul::clamp_dpi(self.edit[i], s.dpi_min, s.dpi_max, s.dpi_step);
                        });
                    }
                    let dirty = ul::stages_dirty(&self.edit, self.edit_active, &s.dpi_stages, s.active_stage);
                    if ui.add_enabled(dirty && !self.busy && !self.edit.is_empty(), egui::Button::new("Apply")).clicked() {
                        cmd = Some(Cmd::Dpi(self.edit.clone(), self.edit_active));
                    }

                    heading(ui, "Lift-off distance");
                    let r = crate::registry::resolve(self.selected.as_ref().map(|d| d.pid).unwrap_or(0), self.selected.as_ref().map(|d| d.usage_page).unwrap_or(0), s.cid_mid.as_deref());
                    let cont = r.lod_continuous || self.selected.as_ref().is_some_and(|d| d.path == "demo");
                    let fixed = ul::lod_choices(cont, r.lod_fixed_07);
                    if cont {
                        let resp = ui.add(egui::Slider::new(&mut self.lod, 0.7..=1.7).step_by(0.1).suffix(" mm"));
                        if resp.drag_stopped() || (resp.changed() && !resp.dragged()) {
                            cmd = Some(Cmd::Lod((self.lod * 10.0).round() / 10.0));
                        }
                    } else {
                        let o: Vec<_> = fixed.iter().map(|&(v, l)| (v.to_bits(), l.to_string())).collect();
                        let cur = s.lod_mm.and_then(|c| fixed.iter().find(|f| ul::lod_matches(f.0, c)).map(|f| f.0.to_bits()));
                        if let Some(b) = seg(ui, cur, &o) {
                            cmd = Some(Cmd::Lod(f32::from_bits(b)));
                        }
                    }

                    heading(ui, "Click debounce");
                    let o: Vec<_> = ul::DEBOUNCE.iter().map(|&(v, l)| (v, l.to_string())).collect();
                    if let Some(v) = seg(ui, s.debounce_ms, &o) {
                        cmd = Some(Cmd::Debounce(v));
                    }

                    heading(ui, "Sleep after");
                    let o: Vec<_> = ul::SLEEP.iter().map(|&(v, l)| (v, l.to_string())).collect();
                    if let Some(v) = seg(ui, s.sleep_s, &o) {
                        cmd = Some(Cmd::Sleep(v));
                    }

                    heading(ui, "Sensor performance");
                    let o: Vec<_> = ul::SENSOR_MODES.iter().map(|&(v, l)| (v, l.to_string())).collect();
                    if let Some(v) = seg(ui, s.sensor_mode, &o) {
                        cmd = Some(Cmd::Mode(v));
                    }
                });
                if let Some(c) = cmd {
                    if !self.busy {
                        self.send(c);
                    }
                }
            });
        }
    }

    pub fn run() -> Result<(), String> {
        eframe::run_native("OpenATK", eframe::NativeOptions::default(), Box::new(|cc| Ok(Box::new(App::new(cc)))))
            .map_err(|e| e.to_string())
    }
}

#[cfg(windows)]
pub use win::run;

#[cfg(not(windows))]
pub fn run() -> Result<(), String> {
    Err("the OpenATK window is only built for Windows".into())
}
