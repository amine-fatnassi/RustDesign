//! Example screens. Keep the frame (bar, sidebar, sheet), replace what's inside.
use crate::{theme::*, window::Ask};
use egui::*;
use std::time::{Duration, Instant};

const BAR: f32 = 46.0;
const RAIL: f32 = 196.0;
/// Corner of the sheet the page sits on.
const SHEET: f32 = 10.0;
/// Pages stop growing here and sit in the middle, or tables get a hole in them on big screens.
const WIDEST: f32 = 1200.0;

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Services,
    Settings,
    Kit,
}
#[derive(Clone, Copy, PartialEq)]
enum Show {
    All,
    Running,
    Stopped,
}
struct Service {
    name: &'static str,
    port: u16,
    memory: u32,
    up: &'static str,
    running: bool,
    /// Processor use lately, 0 to 1.
    load: [f32; 12],
}

pub struct App {
    pub asks: Vec<Ask>,
    screen: Screen,
    show: Show,
    search: String,
    services: Vec<Service>,
    note: Option<(String, bool, Instant)>,
    start_with_windows: bool,
    restart: bool,
}

impl App {
    pub fn new(screen: Option<&str>) -> Self {
        let s = |name, port, memory, up, running, load| Service { name, port, memory, up, running, load };
        Self {
            asks: vec![],
            screen: match screen { Some("settings") => Screen::Settings, Some("kit") => Screen::Kit, _ => Screen::Services },
            show: Show::All,
            search: String::new(),
            services: vec![
                s("api", 8080, 212, "3 h 12 min", true, [0.2, 0.3, 0.25, 0.5, 0.7, 0.6, 0.4, 0.35, 0.5, 0.45, 0.3, 0.38]),
                s("web", 5173, 148, "3 h 12 min", true, [0.1, 0.1, 0.15, 0.3, 0.2, 0.15, 0.1, 0.12, 0.2, 0.18, 0.1, 0.12]),
                s("postgres", 5432, 96, "2 days", true, [0.3, 0.32, 0.3, 0.4, 0.55, 0.5, 0.42, 0.4, 0.44, 0.4, 0.35, 0.33]),
                s("redis", 6379, 11, "2 days", true, [0.05, 0.06, 0.05, 0.1, 0.12, 0.1, 0.08, 0.06, 0.07, 0.08, 0.06, 0.05]),
                s("mail catcher", 1025, 0, "", false, [0.0; 12]),
                s("image worker", 9100, 0, "", false, [0.0; 12]),
                s("search index", 7700, 340, "41 min", true, [0.6, 0.8, 0.9, 0.95, 0.9, 0.7, 0.6, 0.65, 0.8, 0.85, 0.9, 0.88]),
            ],
            note: None,
            start_with_windows: false,
            restart: true,
        }
    }

    pub fn ui(&mut self, ui: &mut Ui) {
        let all = ui.max_rect();
        self.bar(ui, Rect::from_min_size(all.min, vec2(all.width(), BAR)));
        self.rail(ui, Rect::from_min_max(all.min + vec2(0.0, BAR), pos2(all.left() + RAIL, all.bottom())));
        let page = Rect::from_min_max(all.min + vec2(RAIL, BAR), all.max - vec2(8.0, 8.0));
        ui.painter().rect(page, SHEET, pal::bg(), Stroke::new(1.0, pal::hair()), StrokeKind::Inside);
        let area = Rect::from_min_max(page.min + vec2(EDGE, EDGE - 4.0), page.max - vec2(EDGE, 1.0));
        let area = area.shrink2(vec2(((area.width() - WIDEST) / 2.0).max(0.0).floor(), 0.0));
        ui.scope_builder(UiBuilder::new().max_rect(area).id_salt(self.screen as u8), |ui| {
            ui.set_clip_rect(page.shrink(1.0));
            match self.screen {
                Screen::Services => self.services(ui),
                Screen::Settings => self.settings(ui),
                Screen::Kit => kit(ui),
            }
        });
        self.toast(ui.ctx());
    }

    // ---- Frame ----------------------------------------------------------------

    fn bar(&mut self, ui: &mut Ui, rect: Rect) {
        let drag = ui.interact(rect, Id::unique("bar"), Sense::click_and_drag());
        if drag.drag_started() {
            self.asks.push(Ask::Drag);
        }
        if drag.double_clicked() {
            self.asks.push(Ask::Maximize);
        }
        ui.painter().circle_filled(rect.min + vec2(24.0, BAR / 2.0), 7.0, pal::accent()); // your logo here
        ui.painter().text(rect.min + vec2(43.0, BAR / 2.0), Align2::LEFT_CENTER, "Harbor", title(15.0), pal::ink());

        let find = Rect::from_min_size(pos2(rect.left() + RAIL, rect.top() + 8.0), vec2(280.0, 30.0));
        let r = ui.put(find, field(&mut self.search, "Find a service").margin(Margin { left: 32, right: 10, top: 7, bottom: 7 }));
        ui.painter().rect_stroke(find, ROUND, Stroke::new(1.0, if r.has_focus() { pal::accent() } else { pal::hair() }), StrokeKind::Inside);
        ui.painter().text(pos2(find.left() + 17.0, find.center().y), Align2::CENTER_CENTER, ic::SEARCH, icons(14.0), pal::muted());
        if self.search.is_empty() && !r.has_focus() {
            ui.painter().text(find.right_center() - vec2(10.0, 0.0), Align2::RIGHT_CENTER, "Ctrl K", body(SMALL), pal::muted());
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::K)) {
            r.request_focus();
        }
        if ui.input(|i| i.key_pressed(Key::Escape)) {
            self.search.clear();
        }
        if r.changed() {
            self.screen = Screen::Services;
        }

        let right = rect.with_min_x(find.right() + 20.0);
        ui.scope_builder(UiBuilder::new().max_rect(right).layout(Layout::right_to_left(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (what, icon, name) in [(Ask::Close, ic::CLOSE, "Close"), (Ask::Maximize, ic::SQUARE, "Maximize"), (Ask::Minimize, ic::MINUS, "Minimize")] {
                let (r, resp) = ui.allocate_exact_size(vec2(44.0, BAR - 8.0), Sense::click());
                let (hot, close) = (resp.hovered(), matches!(what, Ask::Close));
                if hot {
                    ui.painter().rect_filled(r, 0.0, if close { Color32::from_rgb(0xC4, 0x2B, 0x1C) } else { pal::raised() });
                }
                let ink = if hot && close { Color32::WHITE } else if hot { pal::ink() } else { pal::muted() };
                ui.painter().text(r.center(), Align2::CENTER_CENTER, icon, icons(if name == "Maximize" { 11.5 } else { 14.5 }), ink);
                resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
                if resp.clicked() {
                    self.asks.push(what);
                }
            }
        });
    }

    fn rail(&mut self, ui: &mut Ui, rect: Rect) {
        let links = [(Screen::Services, ic::HOME, "Services"), (Screen::Kit, ic::PALETTE, "Design kit"), (Screen::Settings, ic::GEAR, "Settings")];
        for (i, (s, icon, name)) in links.into_iter().enumerate() {
            let y = if s == Screen::Settings { rect.bottom() - 44.0 } else { rect.top() + 4.0 + i as f32 * 34.0 };
            let r = Rect::from_min_size(pos2(rect.left() + 8.0, y), vec2(rect.width() - 16.0, 32.0));
            let resp = ui.interact(r, Id::unique(("rail", i)), Sense::click());
            let on = self.screen == s;
            let t = ui.ctx().animate_bool_with_time(resp.id, on, 0.12);
            if t > 0.0 || resp.hovered() {
                ui.painter().rect_filled(r, ROUND, mix(if resp.hovered() { pal::surface() } else { pal::deep() }, pal::raised(), t));
            }
            let ink = if on || resp.hovered() { pal::ink() } else { pal::muted() };
            ui.painter().text(pos2(r.left() + 18.0, r.center().y), Align2::CENTER_CENTER, icon, icons(16.0), if on { pal::accent() } else { ink });
            ui.painter().text(pos2(r.left() + 36.0, r.center().y), Align2::LEFT_CENTER, name, strong(BODY), ink);
            resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, name));
            if focus_ring(resp).clicked() {
                self.screen = s;
            }
        }
    }

    fn say(&mut self, words: String, good: bool) {
        self.note = Some((words, good, Instant::now()));
    }
    fn toast(&mut self, ctx: &Context) {
        // Bad news stays longer: it takes longer to read and act on.
        self.note.take_if(|n| n.2.elapsed() > Duration::from_secs(if n.1 { 4 } else { 9 }));
        let Some((words, good, _)) = &self.note else { return };
        ctx.request_repaint_after(Duration::from_millis(500));
        let (icon, ink) = if *good { (ic::CHECK, pal::good()) } else { (ic::CLOSE, pal::bad()) };
        Area::new(Id::unique("note")).anchor(Align2::CENTER_BOTTOM, vec2(RAIL / 2.0, -EDGE)).order(Order::Foreground).show(ctx, |ui| {
            Frame::popup(ui.style()).inner_margin(Margin::symmetric(12, 9)).show(ui, |ui| ui.horizontal(|ui| {
                ui.label(RichText::new(icon).font(icons(17.0)).color(ink));
                ui.label(bold(words));
            }));
        });
    }

    // ---- Screens --------------------------------------------------------------

    fn services(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Services").font(title(DISPLAY)).color(pal::ink()));
        ui.add_space(GAP);
        self.summary(ui);
        ui.add_space(GAP);
        tabs(ui, &mut self.show, &[(Show::All, "All"), (Show::Running, "Running"), (Show::Stopped, "Stopped")]);
        let find = self.search.trim().to_lowercase();
        let list: Vec<usize> = (0..self.services.len()).filter(|i| {
            let s = &self.services[*i];
            s.name.contains(&find) && match self.show { Show::All => true, Show::Running => s.running, Show::Stopped => !s.running }
        }).collect();
        if list.is_empty() {
            ui.add_space(PAD);
            ui.label(quiet(if find.is_empty() { "Nothing here right now.".into() } else { format!("No service called \"{find}\". Press Esc to clear the search.") }));
            return;
        }
        // Columns are one list of positions, shared by the heads and every row.
        let wide = ui.available_width();
        let (state, port, load, memory) = (wide * 0.27, wide * 0.42, wide * 0.53, -112.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        heads(ui, &[("Name", 0.0), ("State", state), ("Port", port), ("Processor", load), ("Memory", memory)]);
        let mut toggled = None;
        scroll(ui, "services", |ui| {
            for i in list {
                let s = &self.services[i];
                let (r, _) = line(ui, 52.0, Sense::hover());
                let (p, y) = (ui.painter().clone(), r.center().y);
                p.text(pos2(r.left(), y), Align2::LEFT_CENTER, s.name, strong(BODY), if s.running { pal::ink() } else { pal::muted() });
                p.circle_filled(pos2(r.left() + state + 4.0, y), 3.5, if s.running { pal::good() } else { pal::line() });
                if s.running {
                    p.text(pos2(r.left() + state + 16.0, y - 8.0), Align2::LEFT_CENTER, "Running", body(BODY), pal::ink());
                    p.text(pos2(r.left() + state + 16.0, y + 8.0), Align2::LEFT_CENTER, s.up, body(SMALL), pal::muted());
                } else {
                    p.text(pos2(r.left() + state + 16.0, y), Align2::LEFT_CENTER, "Stopped", body(BODY), pal::muted());
                }
                p.text(pos2(r.left() + port, y), Align2::LEFT_CENTER, s.port, body(BODY), pal::muted());
                if s.running {
                    for (k, v) in s.load.iter().enumerate() {
                        let x = r.left() + load + k as f32 * 9.0;
                        let h = (v * 26.0).max(2.0);
                        p.rect_filled(Rect::from_min_max(pos2(x, y + 13.0 - h), pos2(x + 6.0, y + 13.0)), 1.5, if *v >= 0.85 { pal::bad() } else { mix(pal::bg(), pal::ink(), 0.35) });
                    }
                    p.text(pos2(r.right() + memory, y), Align2::RIGHT_CENTER, format!("{} MB", s.memory), body(BODY), pal::ink());
                }
                let at = Rect::from_min_max(pos2(r.right() - 84.0, y - 14.0), pos2(r.right(), y + 14.0));
                // A child, not a scope: a scope would move the cursor and squeeze the rows together.
                let mut cell = ui.new_child(UiBuilder::new().max_rect(at).id_salt(i));
                if button_icon(&mut cell, "", if s.running { "Stop" } else { "Start" }, at.size()).clicked() {
                    toggled = Some(i);
                }
            }
        });
        if let Some(i) = toggled {
            let s = &mut self.services[i];
            s.running = !s.running;
            (s.up, s.memory) = if s.running { ("just now", 24) } else { ("", 0) };
            let words = format!("{} {}", if s.running { "Started" } else { "Stopped" }, s.name);
            self.say(words, true);
        }
    }

    /// One strip with hairlines between the numbers, not four floating cards.
    fn summary(&self, ui: &mut Ui) {
        let on: Vec<_> = self.services.iter().filter(|s| s.running).collect();
        let busiest = on.iter().max_by(|a, b| a.load[11].total_cmp(&b.load[11]));
        let busy = busiest.map_or(0.0, |s| s.load[11]);
        let cells = [
            ("Running", format!("{} of {}", on.len(), self.services.len()), String::new(), pal::ink()),
            ("Memory", format!("{} MB", on.iter().map(|s| s.memory).sum::<u32>()), "in total".into(), pal::ink()),
            ("Busiest", format!("{:.0}%", busy * 100.0), busiest.map_or(String::new(), |s| s.name.into()), if busy >= 0.85 { pal::bad() } else { pal::ink() }),
        ];
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 74.0), Sense::hover());
        let p = ui.painter();
        p.rect(r, ROUND_CARD, pal::surface(), Stroke::new(1.0, pal::hair()), StrokeKind::Inside);
        let w = r.width() / cells.len() as f32;
        for (i, (name, big, small, color)) in cells.into_iter().enumerate() {
            let x = r.left() + i as f32 * w;
            if i > 0 {
                p.vline(x, (r.top() + 14.0)..=(r.bottom() - 14.0), Stroke::new(1.0, pal::hair()));
            }
            p.text(pos2(x + PAD, r.top() + 12.0), Align2::LEFT_TOP, name, body(SMALL), pal::muted());
            let g = p.text(pos2(x + PAD, r.top() + 62.0), Align2::LEFT_BOTTOM, big, title(22.0), color);
            p.text(pos2(g.right() + 8.0, r.top() + 59.0), Align2::LEFT_BOTTOM, small, body(SMALL), pal::muted());
        }
    }

    fn settings(&mut self, ui: &mut Ui) {
        ui.label(RichText::new("Settings").font(title(DISPLAY)).color(pal::ink()));
        ui.add_space(GAP);
        scroll(ui, "settings", |ui| {
            ui.set_max_width(640.0);
            panel(ui, |ui| {
                ui.label(label("Theme"));
                ui.horizontal(|ui| for t in &pal::THEMES {
                    let on = pal::now().key == t.key;
                    let (r, resp) = ui.allocate_exact_size(vec2(112.0, 84.0), Sense::click());
                    let [bg, bar, dot] = t.sample();
                    let c = r.with_max_y(r.top() + 58.0);
                    ui.painter().rect(c, ROUND, bg, Stroke::new(if on { 2.0 } else { 1.0 }, if on { pal::ink() } else { pal::line() }), StrokeKind::Inside);
                    ui.painter().rect_filled(Rect::from_min_size(c.min + vec2(10.0, 12.0), vec2(58.0, 7.0)), 3.5, bar);
                    ui.painter().rect_filled(Rect::from_min_size(c.min + vec2(10.0, 26.0), vec2(36.0, 7.0)), 3.5, bar);
                    ui.painter().circle_filled(c.max - vec2(15.0, 15.0), 6.0, dot);
                    ui.painter().text(pos2(r.center().x, r.bottom()), Align2::CENTER_BOTTOM, t.name, if on { strong(SMALL) } else { body(SMALL) }, if on { pal::ink() } else { pal::muted() });
                    resp.widget_info(|| WidgetInfo::selected(Role::RadioButton, true, on, t.name));
                    if focus_ring(resp).clicked() {
                        pal::set(t.key);
                        apply(ui.ctx());
                    }
                });
            });
            ui.add_space(GAP);
            panel(ui, |ui| {
                ui.label(label("Services"));
                setting(ui, "Restart after a crash", "Up to three times, then it stays stopped", |ui| drop(switch(ui, &mut self.restart, "Restart after a crash")));
                setting(ui, "Start with Windows", "Waits quietly in the tray", |ui| drop(switch(ui, &mut self.start_with_windows, "Start with Windows")));
            });
        });
    }
}

/// Everything the kit offers, on one page. Look here first when a colour or size feels off.
fn kit(ui: &mut Ui) {
    ui.label(RichText::new("Design kit").font(title(DISPLAY)).color(pal::ink()));
    ui.add_space(GAP);
    scroll(ui, "kit", |ui| {
        ui.horizontal_wrapped(|ui| for (name, c) in [
            ("Deep", pal::deep()), ("Background", pal::bg()), ("Surface", pal::surface()), ("Raised", pal::raised()), ("Line", pal::line()),
            ("Muted", pal::muted()), ("Ink", pal::ink()), ("Accent", pal::accent()), ("Fill", pal::fill()), ("Good", pal::good()), ("Bad", pal::bad()),
        ] {
            let (r, _) = ui.allocate_exact_size(vec2(70.0, 80.0), Sense::hover());
            ui.painter().rect(r.with_max_y(r.top() + 48.0), ROUND, c, Stroke::new(1.0, pal::line()), StrokeKind::Inside);
            ui.painter().text(r.min + vec2(0.0, 54.0), Align2::LEFT_TOP, name, strong(SMALL), pal::ink());
        });
        ui.label(heading("Page headings at 17"));
        ui.label(label("Section titles at 14"));
        ui.label(bold("Names and numbers, 1234567890"));
        ui.label(text("Reading text at 13"));
        ui.label(quiet("Supporting facts at 12"));
        ui.add_space(GAP);
        let id = Id::unique("kit state");
        let (mut on, mut pick) = ui.data(|d| d.get_temp::<(bool, u8)>(id)).unwrap_or((true, 0));
        ui.horizontal(|ui| {
            primary_icon(ui, ic::ZAP, "Main action", vec2(0.0, TALL));
            button(ui, "Another action");
            icon_button(ui, ic::PENCIL, "Rename");
            switch(ui, &mut on, "Example switch");
        });
        segment(ui, &mut pick, &[(0, "Pressing"), (1, "Holding")]);
        tabs(ui, &mut pick, &[(0, "First view"), (1, "Second view")]);
        ui.horizontal(|ui| {
            chip(ui, "Healthy", pal::good());
            chip(ui, "Failing", pal::bad());
            chip(ui, "Chosen", pal::accent());
        });
        ui.horizontal(|ui| {
            meter(ui, 160.0, 0.7, pal::good());
            meter(ui, 160.0, 0.3, pal::bad());
        });
        ui.data_mut(|d| d.insert_temp(id, (on, pick)));
    });
}
