//! The window: winit for input, egui for layout, our rasteriser and GDI for pixels.
use crate::{app::App, raster::Raster, theme};
use std::time::{Duration, Instant};
use windows::Win32::{Foundation::HWND, Graphics::Gdi::*};
use winit::{
    application::ApplicationHandler, dpi::{LogicalSize, PhysicalPosition}, event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy}, platform::windows::WindowAttributesExtWindows,
    raw_window_handle::{HasWindowHandle, RawWindowHandle}, window::{CursorIcon, ResizeDirection, Window, WindowId},
};

/// The size it opens at, and the smallest where nothing overlaps. Check both with `--size`.
const SIZE: (f64, f64) = (1180.0, 760.0);
const LEAST: (f64, f64) = (900.0, 560.0);

/// What the title bar asks of the window.
pub enum Ask {
    Drag,
    Minimize,
    Maximize,
    Close,
}

pub struct Start {
    pub title: &'static str,
    pub screen: Option<String>,
    pub theme: String,
    pub size: Option<(f64, f64)>,
    /// Save a picture after so many seconds, then quit.
    pub shot: Option<(String, f32)>,
}

struct Open {
    window: Window,
    hwnd: HWND,
    input: egui_winit::State,
    ctx: egui::Context,
    raster: Raster,
    app: App,
    edge: Option<ResizeDirection>,
    last: Instant,
}

struct Runner {
    proxy: EventLoopProxy<Duration>,
    start: Start,
    started: Instant,
    wake: Option<Instant>,
    open: Option<Open>,
}

pub fn run(start: Start) {
    let el = EventLoop::<Duration>::with_user_event().build().expect("event loop");
    let proxy = el.create_proxy();
    let _ = el.run_app(&mut Runner { proxy, start, started: Instant::now(), wake: None, open: None });
}

fn save(r: &Raster, file: &str) {
    let px: Vec<u8> = r.px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8, 255]).collect();
    if let Err(e) = image::save_buffer(file, &px, r.w as u32, r.h as u32, image::ColorType::Rgba8) {
        eprintln!("{file}: {e}");
    }
}

fn present(dc: HDC, r: &Raster) {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: r.w as i32, biHeight: -(r.h as i32), // top row first
            biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default()
        },
        ..Default::default()
    };
    unsafe { SetDIBitsToDevice(dc, 0, 0, r.w as u32, r.h as u32, 0, 0, 0, r.h as u32, r.px.as_ptr().cast(), &info, DIB_RGB_COLORS); }
}

impl Runner {
    fn wake_at(&mut self, t: Instant) {
        self.wake = Some(self.wake.map_or(t, |w| w.min(t)));
    }

    fn draw(&mut self, el: &ActiveEventLoop) {
        let Some(o) = &mut self.open else { return };
        let size = o.window.inner_size();
        if size.width == 0 || size.height == 0 {
            return; // minimised
        }
        o.last = Instant::now();
        let raw = o.input.take_egui_input(&o.window);
        let out = o.ctx.run_ui(raw, |ui| o.app.ui(ui));
        o.input.handle_platform_output(&o.window, out.platform_output);
        let prims = o.ctx.tessellate(out.shapes, out.pixels_per_point);
        o.raster.resize(size.width as usize, size.height as usize);
        let c = theme::pal::deep();
        o.raster.paint(&prims, &out.textures_delta, out.pixels_per_point, 0xFF00_0000 | (c.r() as u32) << 16 | (c.g() as u32) << 8 | c.b() as u32);
        unsafe {
            let dc = GetDC(Some(o.hwnd));
            present(dc, &o.raster);
            ReleaseDC(Some(o.hwnd), dc);
        }
        for ask in o.app.asks.drain(..) {
            match ask {
                Ask::Drag => drop(o.window.drag_window()),
                Ask::Minimize => o.window.set_minimized(true),
                Ask::Maximize => o.window.set_maximized(!o.window.is_maximized()),
                Ask::Close => el.exit(),
            }
        }
        if let Some((file, after)) = &self.start.shot {
            if self.started.elapsed().as_secs_f32() >= *after {
                save(&o.raster, file);
                el.exit();
            }
        }
    }
}

impl ApplicationHandler<Duration> for Runner {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.open.is_some() {
            return;
        }
        let (size, shot) = (self.start.size.unwrap_or(SIZE), self.start.shot.is_some());
        let attrs = Window::default_attributes().with_title(self.start.title).with_inner_size(LogicalSize::new(size.0, size.1))
            .with_decorations(false).with_undecorated_shadow(true).with_visible(false).with_active(!shot);
        let attrs = if shot { attrs } else { attrs.with_min_inner_size(LogicalSize::new(LEAST.0, LEAST.1)) };
        let window = el.create_window(attrs).expect("window");
        let hwnd = match window.window_handle().expect("handle").as_raw() {
            RawWindowHandle::Win32(h) => HWND(h.hwnd.get() as *mut _),
            _ => unreachable!(),
        };
        if let Some(m) = window.current_monitor() {
            let (m, at, w) = (m.size(), m.position(), window.outer_size());
            window.set_outer_position(PhysicalPosition::new(at.x + (m.width as i32 - w.width as i32) / 2, at.y + ((m.height as i32 - w.height as i32) / 2).max(0)));
        }
        let ctx = egui::Context::default();
        theme::pal::set(&self.start.theme);
        theme::install(&ctx);
        let proxy = self.proxy.clone();
        ctx.set_request_repaint_callback(move |i| {
            let _ = proxy.send_event(i.delay);
        });
        let input = egui_winit::State::new(ctx.clone(), egui::ViewportId::ROOT, &window, Some(window.scale_factor() as f32), None, None);
        let app = App::new(self.start.screen.as_deref());
        self.open = Some(Open { window, hwnd, input, ctx, raster: Raster::default(), app, edge: None, last: Instant::now() });
        // Painted before it's shown, so it never flashes white.
        self.draw(el);
        if !shot {
            self.open.as_ref().unwrap().window.set_visible(true);
        }
        self.wake_at(Instant::now() + Duration::from_millis(50));
    }

    fn user_event(&mut self, _: &ActiveEventLoop, delay: Duration) {
        if let Some(t) = Instant::now().checked_add(delay) {
            self.wake_at(t);
        }
    }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        // At most ~80 frames a second, however fast the mouse reports; none at all when nothing changes.
        let due = self.wake.map(|w| w.max(self.open.as_ref().map_or(w, |o| o.last + Duration::from_millis(12))));
        if due.is_some_and(|d| d <= Instant::now()) {
            self.wake = None;
            self.draw(el);
            if self.start.shot.is_some() {
                self.wake_at(Instant::now() + Duration::from_millis(100));
            }
        }
        el.set_control_flow(match (self.wake, due) {
            (Some(_), Some(d)) if d > Instant::now() => ControlFlow::WaitUntil(d),
            (Some(w), _) => ControlFlow::WaitUntil(w),
            _ => ControlFlow::Wait,
        });
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let Some(o) = &mut self.open else { return };
        match &e {
            WindowEvent::CloseRequested => return el.exit(),
            WindowEvent::RedrawRequested => {
                // Uncovered by another window: the last picture is still right.
                unsafe {
                    let mut ps = PAINTSTRUCT::default();
                    let dc = BeginPaint(o.hwnd, &mut ps);
                    present(dc, &o.raster);
                    let _ = EndPaint(o.hwnd, &ps);
                }
                return;
            }
            // Without the system's frame, the edges have to be made draggable here.
            WindowEvent::CursorMoved { position: p, .. } => {
                let (s, b) = (o.window.inner_size(), 5.0 * o.window.scale_factor());
                let (l, r, t, d) = (p.x < b, p.x > s.width as f64 - b, p.y < b, p.y > s.height as f64 - b);
                use ResizeDirection::*;
                let edge = match (l, r, t, d) {
                    _ if o.window.is_maximized() => None,
                    (true, _, true, _) => Some(NorthWest),
                    (_, true, true, _) => Some(NorthEast),
                    (true, _, _, true) => Some(SouthWest),
                    (_, true, _, true) => Some(SouthEast),
                    (true, ..) => Some(West),
                    (_, true, ..) => Some(East),
                    (_, _, true, _) => Some(North),
                    (_, _, _, true) => Some(South),
                    _ => None,
                };
                if edge != o.edge {
                    o.window.set_cursor(edge.map_or(CursorIcon::Default, CursorIcon::from));
                    o.edge = edge;
                }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                if let Some(d) = o.edge {
                    let _ = o.window.drag_resize_window(d);
                    return;
                }
            }
            _ => {}
        }
        let resized = matches!(e, WindowEvent::Resized(_));
        if o.input.on_window_event(&o.window, &e).repaint || resized {
            self.wake_at(Instant::now());
        }
        if resized {
            self.draw(el); // keep up while the edge is being dragged
        }
    }
}
