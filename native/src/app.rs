#[cfg(windows)]
mod win {
    use crate::app_kb::{self, KCmd, KMsg, KbPane};
    use crate::driver::{self, ButtonAction, MouseDriver, MouseState, PairStatus, Toggle};
    use crate::hid::{self, DeviceInfo};
    use crate::registry;
    use crate::ui_logic as ul;
    use eframe::egui::{self, Color32, RichText};
    use std::sync::mpsc::{channel, Receiver, Sender};
    use std::time::{Duration, Instant};

    struct FakeDriver(MouseState, u32);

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
                motion_sync: Some(true),
                ripple: Some(false),
                angle_snap: None,
                scroll_anti_mistouch: Some(false),
                profile: Some(0),
                profile_count: 4,
                dpi_light: Some(1),
                buttons: vec![
                    ButtonAction::Mouse(driver::MouseButton::Left),
                    ButtonAction::Mouse(driver::MouseButton::Right),
                    ButtonAction::Mouse(driver::MouseButton::Middle),
                    ButtonAction::Mouse(driver::MouseButton::Back),
                    ButtonAction::Mouse(driver::MouseButton::Forward),
                    ButtonAction::DpiCycle,
                    ButtonAction::Other(vec![9, 9]),
                ],
                ..Default::default()
            }, 0)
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
        fn set_toggle(&mut self, which: Toggle, on: bool) -> Result<(), String> {
            let f = match which {
                Toggle::MotionSync => &mut self.0.motion_sync,
                Toggle::Ripple => &mut self.0.ripple,
                Toggle::AngleSnap => &mut self.0.angle_snap,
                Toggle::ScrollAntiMistouch => &mut self.0.scroll_anti_mistouch,
            };
            *f = Some(on);
            Ok(())
        }
        fn set_profile(&mut self, index: u8) -> Result<(), String> {
            if index >= self.0.profile_count {
                return Err("profile out of range".into());
            }
            self.0.profile = Some(index);
            Ok(())
        }
        fn set_dpi_light(&mut self, mode: u8) -> Result<(), String> {
            self.0.dpi_light = Some(mode);
            Ok(())
        }
        fn set_button(&mut self, index: usize, action: &ButtonAction) -> Result<(), String> {
            let b = self.0.buttons.get_mut(index).ok_or("no such button")?;
            *b = action.clone();
            Ok(())
        }
        fn pair_start(&mut self) -> Result<(), String> {
            self.1 = 0;
            Ok(())
        }
        fn pair_status(&mut self) -> Result<PairStatus, String> {
            self.1 += 1;
            Ok(if self.1 >= 4 { PairStatus::Paired } else { PairStatus::Waiting })
        }
        fn factory_reset(&mut self) -> Result<(), String> {
            let keep = FakeDriver::new().0;
            self.0 = keep;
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
        Toggle(Toggle, bool),
        Profile(u8),
        Light(u8),
        Button(usize, ButtonAction),
        Pair,
        Reset,
    }

    enum Msg {
        Devices(Vec<DeviceInfo>),
        Connected(Result<MouseState, String>),
        Done(Option<String>, Result<MouseState, String>),
        Pair(String),
        K(KMsg),
    }

    #[derive(PartialEq)]
    enum Tab {
        Basics,
        Tracking,
        Lighting,
        Buttons,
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
        pair_msg: Option<String>,
        confirm_reset: bool,
        kb: Option<KbPane>,
        kcmd: Option<Sender<KCmd>>,
    }

    fn demo_info() -> DeviceInfo {
        DeviceInfo { path: "demo".into(), vid: 0, pid: 0, usage_page: 0, usage: 0, product: "Demo Mouse".into(), report_id: 0, in_len: 0, out_len: 0 }
    }

    fn demo_kb_info() -> DeviceInfo {
        DeviceInfo { path: "demo-kb".into(), vid: 0x373B, pid: 0, usage_page: ul::KB_USAGE_PAGE, usage: 0x61, product: "Demo Keyboard".into(), report_id: 0, in_len: 0, out_len: 0 }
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
                Cmd::Toggle(t, on) => drv.set_toggle(t, on),
                Cmd::Profile(v) => drv.set_profile(v),
                Cmd::Light(v) => drv.set_dpi_light(v),
                Cmd::Button(i, a) => drv.set_button(i, &a),
                Cmd::Reset => drv.factory_reset(),
                Cmd::Pair => {
                    let say = |m: String| {
                        let _ = tx.send(Msg::Pair(m));
                        ctx.request_repaint();
                    };
                    match drv.pair_start() {
                        Err(_) => say(ul::PAIR_REFUSED.into()),
                        Ok(()) => {
                            let mut last = PairStatus::Waiting;
                            for n in 0..60u32 {
                                last = drv.pair_status().unwrap_or(PairStatus::Failed);
                                say(ul::pair_text(last, 30 - n / 2));
                                if last != PairStatus::Waiting {
                                    break;
                                }
                                std::thread::sleep(Duration::from_millis(500));
                            }
                            if last == PairStatus::Waiting {
                                say(ul::pair_text(PairStatus::Failed, 0));
                            }
                        }
                    }
                    Ok(())
                }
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
                        vec![demo_info(), demo_kb_info()]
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
                pair_msg: None,
                confirm_reset: false,
                kb: None,
                kcmd: None,
            }
        }

        fn connect(&mut self, d: DeviceInfo) {
            let (ctx_tx, ctx_rx) = channel();
            let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
            let info = d.clone();
            self.cmd = None;
            self.kcmd = None;
            self.kb = None;
            self.selected = Some(d);
            self.state = None;
            self.error = None;
            self.saved = false;
            self.connecting = true;
            if ul::is_keyboard(info.usage_page) {
                let (ktx, krx) = channel();
                self.kcmd = Some(ktx);
                std::thread::spawn(move || app_kb::run(info, krx, move |m| {
                    let _ = tx.send(Msg::K(m));
                    ctx.request_repaint();
                }));
                return;
            }
            self.cmd = Some(ctx_tx);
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

        fn send_k(&mut self, c: KCmd) {
            if let Some(t) = &self.kcmd {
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
                    Msg::Pair(m) => self.pair_msg = Some(m),
                    Msg::K(KMsg::Connected(r)) => {
                        self.connecting = false;
                        match (r, self.selected.clone()) {
                            (Ok(s), Some(info)) => self.kb = Some(KbPane::new(&info, s)),
                            (r, _) => {
                                self.error = r.err();
                                self.kcmd = None;
                                self.selected = None;
                            }
                        }
                    }
                    Msg::K(KMsg::Done { err, note, refresh, r }) => {
                        self.busy = false;
                        self.last_refresh = Instant::now();
                        self.saved = err.is_none() && r.is_ok();
                        self.error = err;
                        match (r, self.kb.as_mut()) {
                            (Ok(s), Some(kb)) => kb.load(s, refresh, note),
                            (Err(e), _) => {
                                self.saved = false;
                                self.error.get_or_insert(e);
                            }
                            _ => {}
                        }
                    }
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
            if self.kcmd.is_some() && !self.busy && self.kb.is_some() && self.last_refresh.elapsed() > Duration::from_secs(15) {
                self.last_refresh = Instant::now();
                self.send_k(KCmd::Refresh);
                self.saved = false;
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
            egui::SidePanel::left("devs").exact_width(260.0).show(ctx, |ui| {
                ui.add_space(6.0);
                ui.label(RichText::new("OpenATK").strong().size(20.0));
                ui.add_space(8.0);
                if self.devices.is_empty() {
                    ui.weak("No supported devices found");
                }
                let mut pick = None;
                for d in &self.devices {
                    let name = if ul::is_keyboard(d.usage_page) {
                        if d.path.starts_with("demo") { d.product.clone() } else { crate::kb_registry::resolve_keyboard(d.pid).name }
                    } else {
                        let r = registry::resolve(d.pid, d.usage_page, None);
                        if r.name.is_empty() { d.product.clone() } else { r.name }
                    };
                    let on = self.selected.as_ref() == Some(d);
                    ui.group(|ui| {
                        ui.set_width(ui.available_width());
                        ui.label(if on { RichText::new(name).strong() } else { RichText::new(name) });
                        ui.horizontal(|ui| {
                            ui.weak(RichText::new(ul::device_tag(d.usage_page)).small());
                            if ui.add_enabled(!on && !self.connecting, egui::Button::new("Connect")).clicked() {
                                pick = Some(d.clone());
                            }
                        });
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
                if let Some(kb) = self.kb.as_mut() {
                    if let Some(c) = kb.show(ui, self.busy, self.error.as_deref(), self.saved) {
                        if !self.busy {
                            self.send_k(c);
                        }
                    }
                    return;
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
                    ui.selectable_value(&mut self.tab, Tab::Tracking, "Tracking");
                    ui.selectable_value(&mut self.tab, Tab::Lighting, "Lighting");
                    ui.selectable_value(&mut self.tab, Tab::Buttons, "Buttons");
                    ui.selectable_value(&mut self.tab, Tab::Device, "Device");
                });
                ui.separator();
                let mut cmd = None;
                if self.tab == Tab::Tracking {
                    let rows = [
                        (Toggle::MotionSync, "Motion sync", s.motion_sync),
                        (Toggle::Ripple, "Ripple control", s.ripple),
                        (Toggle::AngleSnap, "Angle snapping", s.angle_snap),
                        (Toggle::ScrollAntiMistouch, "Scroll anti-mistouch", s.scroll_anti_mistouch),
                    ];
                    for (t, label, v) in rows {
                        if let Some(mut on) = v {
                            if ui.checkbox(&mut on, label).changed() {
                                cmd = Some(Cmd::Toggle(t, on));
                            }
                        }
                    }
                } else if self.tab == Tab::Lighting {
                    heading(ui, "DPI light");
                    let o: Vec<_> = ul::LIGHT_MODES.iter().map(|&(v, l)| (v, l.to_string())).collect();
                    if let Some(v) = seg(ui, s.dpi_light, &o) {
                        cmd = Some(Cmd::Light(v));
                    }
                    if s.dpi_light.is_none() {
                        ui.weak("The current value cannot be read from this mouse. Choosing a mode writes it.");
                    }
                } else if self.tab == Tab::Buttons {
                    let opts = ul::action_options();
                    for (i, a) in s.buttons.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(format!("Button {}", i + 1));
                            if let ButtonAction::Other(_) = a {
                                ui.add_enabled(false, egui::Button::new(ul::CUSTOM_LABEL));
                                return;
                            }
                            egui::ComboBox::from_id_salt(("btn", i)).selected_text(ul::action_label(a)).show_ui(ui, |ui| {
                                for (l, o) in &opts {
                                    if ui.selectable_label(o == a, *l).clicked() && o != a {
                                        cmd = Some(Cmd::Button(i, o.clone()));
                                    }
                                }
                            });
                        });
                    }
                } else if self.tab == Tab::Device {
                    if let Some(cur) = s.profile {
                        heading(ui, "Profile");
                        let o: Vec<_> = (0..s.profile_count).map(|i| (i, (i + 1).to_string())).collect();
                        if let Some(v) = seg(ui, Some(cur), &o) {
                            cmd = Some(Cmd::Profile(v));
                        }
                    }
                    heading(ui, "Pair a mouse");
                    ui.label("Links a mouse to this receiver. Press Start, then put the mouse into pairing mode within 30 seconds. The button combination for that is in the mouse's manual.");
                    if ui.add_enabled(!self.busy, egui::Button::new("Start pairing")).clicked() {
                        self.pair_msg = Some(ul::pair_text(PairStatus::Waiting, 30));
                        cmd = Some(Cmd::Pair);
                    }
                    if let Some(m) = &self.pair_msg {
                        ui.label(m);
                    }
                    heading(ui, "Reset");
                    if ui.add_enabled(!self.busy, egui::Button::new("Reset mouse to factory settings")).clicked() {
                        self.confirm_reset = true;
                    }
                    ui.add_space(8.0);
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
                } else {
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
                }
                if self.confirm_reset {
                    egui::Window::new("Reset mouse").collapsible(false).resizable(false).show(ctx, |ui| {
                        ui.label("Reset the mouse to its factory settings?");
                        ui.label("Sensitivity, polling rate, lift-off distance and button assignments all go back to default. Your settings will be erased.");
                        ui.horizontal(|ui| {
                            if ui.button("Reset").clicked() {
                                self.confirm_reset = false;
                                cmd = Some(Cmd::Reset);
                            }
                            if ui.button("Cancel").clicked() {
                                self.confirm_reset = false;
                            }
                        });
                    });
                }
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
