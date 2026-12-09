mod auth;
mod lid;

use std::time::{Duration, Instant};

use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

const BATTERY_LIMIT: u8 = 20;
const TICK: Duration = Duration::from_secs(15);

const DURATIONS: &[(&str, Option<u64>)] = &[
    ("無期限", None),
    ("1時間", Some(60)),
    ("2時間", Some(120)),
    ("4時間", Some(240)),
    ("8時間", Some(480)),
];

enum UserEvent {
    Menu(MenuEvent),
    /// Result of a start attempt made on a worker thread.
    Started { ok: bool, minutes: Option<u64> },
    SetupDone,
}

/// Closed-lid mode is on. `until` is the auto-off time, if any.
struct Session {
    until: Option<Instant>,
}

struct App {
    tray: TrayIcon,
    status: MenuItem,
    stop: MenuItem,
    durations: Vec<MenuItem>,
    battery_guard: CheckMenuItem,
    touch_id: MenuItem,
    quit: MenuItem,
    proxy: EventLoopProxy<UserEvent>,
    /// A start or setup is in flight (auth dialog open).
    busy: bool,
    session: Option<Session>,
    shown: Option<(bool, Option<String>)>,
}

fn main() {
    let mut event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    event_loop.set_activation_policy(ActivationPolicy::Accessory);

    let app_proxy = event_loop.create_proxy();
    let proxy = std::sync::Mutex::new(event_loop.create_proxy());
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e| {
        let _ = proxy.lock().unwrap().send_event(UserEvent::Menu(e));
    })));

    let mut app: Option<App> = None;
    let mut next_tick = Instant::now();

    event_loop.run(move |event, _, flow| {
        let mut changed = false;
        match event {
            Event::NewEvents(StartCause::Init) => app = Some(App::new(app_proxy.clone())),
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                if let Some(a) = app.as_mut() {
                    a.tick();
                    changed = true;
                }
            }
            Event::UserEvent(e) => {
                if let Some(a) = app.as_mut() {
                    if a.handle(e) {
                        a.stop();
                        *flow = ControlFlow::Exit;
                        return;
                    }
                    changed = true;
                }
            }
            _ => {}
        }
        // Only move the deadline when state changed or it passed, so
        // unrelated events never delay or busy-spin the timer.
        if let Some(a) = app.as_ref() {
            if changed || Instant::now() >= next_tick {
                next_tick = Instant::now() + TICK;
            }
            *flow = if a.session.is_some() {
                ControlFlow::WaitUntil(next_tick)
            } else {
                ControlFlow::Wait
            };
        }
    });
}

impl App {
    fn new(proxy: EventLoopProxy<UserEvent>) -> Self {
        let status = MenuItem::new("オフ", false, None);
        let stop = MenuItem::new("停止", false, None);
        let durations: Vec<MenuItem> = DURATIONS
            .iter()
            .map(|(label, _)| MenuItem::new(*label, true, None))
            .collect();
        let start = Submenu::new("蓋閉じモードを開始", true);
        for d in &durations {
            start.append(d).unwrap();
        }
        let battery_guard = CheckMenuItem::new(
            format!("バッテリー{BATTERY_LIMIT}%以下で自動解除"),
            true,
            true,
            None,
        );
        let touch_id = MenuItem::new("", false, None);
        let quit = MenuItem::new("終了", true, None);

        let menu = Menu::new();
        menu.append_items(&[
            &status,
            &PredefinedMenuItem::separator(),
            &start,
            &stop,
            &PredefinedMenuItem::separator(),
            &battery_guard,
            &touch_id,
            &PredefinedMenuItem::separator(),
            &quit,
        ])
        .unwrap();

        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_icon_templated(icon(false))
            .with_tooltip("Wakey")
            .build()
            .expect("failed to create tray icon");

        // Pick up a mode left on from before, so it can be stopped from here.
        let session = lid::is_enabled().then_some(Session { until: None });

        let mut app = Self {
            tray,
            status,
            stop,
            durations,
            battery_guard,
            touch_id,
            quit,
            proxy,
            busy: false,
            session,
            shown: None,
        };
        app.refresh_touch_id();
        app.refresh();
        app
    }

    fn refresh_touch_id(&self) {
        if lid::has_sudo_rule() {
            self.touch_id.set_text("Touch IDで認証（設定済み）");
            self.touch_id.set_enabled(false);
        } else {
            self.touch_id.set_text("Touch IDを使えるようにする…");
            self.touch_id.set_enabled(true);
        }
    }

    /// Returns true when the app should exit.
    fn handle(&mut self, e: UserEvent) -> bool {
        match e {
            UserEvent::Menu(e) => {
                let id = &e.id;
                if id == self.quit.id() {
                    return true;
                }
                if id == self.stop.id() {
                    self.stop();
                } else if let Some(i) = self.durations.iter().position(|d| d.id() == id) {
                    self.start(DURATIONS[i].1);
                } else if id == self.touch_id.id() && !self.busy {
                    self.busy = true;
                    let proxy = self.proxy.clone();
                    std::thread::spawn(move || {
                        lid::install_sudo_rule();
                        let _ = proxy.send_event(UserEvent::SetupDone);
                    });
                }
            }
            UserEvent::Started { ok, minutes } => {
                self.busy = false;
                if ok {
                    self.session = Some(Session { until: deadline(minutes) });
                }
            }
            UserEvent::SetupDone => {
                self.busy = false;
                self.refresh_touch_id();
            }
        }
        self.refresh();
        false
    }

    fn start(&mut self, minutes: Option<u64>) {
        if let Some(s) = self.session.as_mut() {
            // Already on: only the timer changes, nothing privileged.
            s.until = deadline(minutes);
            return;
        }
        if self.busy {
            return;
        }
        self.busy = true;
        let proxy = self.proxy.clone();
        // Auth dialogs block, so keep them off the main thread.
        std::thread::spawn(move || {
            let ok = if lid::has_sudo_rule() {
                auth::authenticate("蓋を閉じてもスリープしないようにします") && lid::set(true)
            } else {
                lid::set(true) // password dialog via osascript
            };
            let _ = proxy.send_event(UserEvent::Started { ok, minutes });
        });
    }

    fn stop(&mut self) {
        if self.session.is_some() && lid::set(false) {
            self.session = None;
        }
    }

    /// Periodic checks: timer expiry and battery guard.
    fn tick(&mut self) {
        let Some(s) = &self.session else { return };
        let expired = s.until.is_some_and(|t| Instant::now() >= t);
        let low_battery = self.battery_guard.is_checked()
            && lid::battery().is_some_and(|(pct, on_batt)| on_batt && pct <= BATTERY_LIMIT);
        if expired || low_battery {
            self.stop();
        }
        self.refresh();
    }

    fn refresh(&mut self) {
        let (text, title) = match &self.session {
            None => ("オフ".to_string(), None),
            Some(Session { until: None }) => ("オン（無期限）".to_string(), None),
            Some(Session { until: Some(t) }) => {
                let left = t.saturating_duration_since(Instant::now()).as_secs().div_ceil(60);
                let short = if left >= 60 {
                    format!("{}:{:02}", left / 60, left % 60)
                } else {
                    format!("{left}m")
                };
                (format!("オン（残り {short}）"), Some(short))
            }
        };
        self.status.set_text(text);
        self.stop.set_enabled(self.session.is_some());
        let next = (self.session.is_some(), title);
        if self.shown.as_ref() != Some(&next) {
            let _ = self.tray.set_icon_templated(Some(icon(next.0)));
            self.tray.set_title(next.1.as_deref());
            self.shown = Some(next);
        }
    }
}

fn deadline(minutes: Option<u64>) -> Option<Instant> {
    minutes.map(|m| Instant::now() + Duration::from_secs(m * 60))
}

/// Template icon: an eye, open when active, closed when idle.
fn icon(active: bool) -> Icon {
    const S: u32 = 36;
    let mut rgba = vec![0u8; (S * S * 4) as usize];
    let c = (S as f32 - 1.0) / 2.0;
    let mut put = |x: u32, y: u32| {
        rgba[((y * S + x) * 4 + 3) as usize] = 255;
    };
    for y in 0..S {
        for x in 0..S {
            let (dx, dy) = (x as f32 - c, y as f32 - c);
            // Eye outline: intersection of two circles (lens shape).
            let (r, off) = (22.0, 13.0);
            let d1 = (dx * dx + (dy - off) * (dy - off)).sqrt();
            let d2 = (dx * dx + (dy + off) * (dy + off)).sqrt();
            let inside = d1 < r && d2 < r;
            let edge = inside && (d1 > r - 3.2 || d2 > r - 3.2);
            if active {
                if edge || (dx * dx + dy * dy).sqrt() < 5.5 {
                    put(x, y);
                }
            } else if d2 < r && d2 > r - 3.2 && dy > 0.0 && dx.abs() < 15.5 {
                // Closed eye: lower lid arc only.
                put(x, y);
            }
        }
    }
    Icon::from_rgba(rgba, S, S).expect("icon")
}
