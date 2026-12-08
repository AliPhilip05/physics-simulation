//! Figure layout primitives; the physics model does not depend on these.
use crate::typography::{draw_text as text, heading, width};
use macroquad::{camera::Camera, prelude::*};

pub const PAPER: Color = Color::new(0.96, 0.965, 0.975, 1.0);
pub const INK: Color = Color::new(0.10, 0.14, 0.19, 1.0);
pub const MUTED: Color = Color::new(0.34, 0.39, 0.45, 1.0);
pub const RULE: Color = Color::new(0.82, 0.85, 0.88, 1.0);
pub const BLUE: Color = Color::new(0.0, 0.447, 0.698, 1.0);
pub const ORANGE: Color = Color::new(0.835, 0.369, 0.0, 1.0);
pub const DARK: Color = Color::new(0.025, 0.038, 0.055, 1.0);

#[derive(Clone)]
pub struct Canvas {
    pub width: f32,
    pub height: f32,
    pub density: f32,
    pub target: Option<RenderTarget>,
}
impl Canvas {
    pub fn screen() -> Self {
        // Fit the entire scientific canvas in smaller windows; responsive
        // layout never lets labels collide or disappear beyond the window.
        let fit = (screen_width() / 1120.0)
            .min(screen_height() / 850.0)
            .min(1.0);
        Self {
            width: screen_width() / fit,
            height: screen_height() / fit,
            density: screen_dpi_scale() * fit,
            target: None,
        }
    }
    pub fn activate(&self) {
        set_camera(&FigureCamera(self.clone()));
    }
    pub fn viewport(&self, r: Rect) -> (i32, i32, i32, i32) {
        (
            (r.x * self.density).round() as i32,
            ((self.height - r.y - r.h) * self.density).round() as i32,
            (r.w * self.density).round() as i32,
            (r.h * self.density).round() as i32,
        )
    }
}
struct FigureCamera(Canvas);
impl Camera for FigureCamera {
    fn matrix(&self) -> Mat4 {
        Mat4::orthographic_rh_gl(0.0, self.0.width, self.0.height, 0.0, -1.0, 1.0)
    }
    fn depth_enabled(&self) -> bool {
        false
    }
    fn render_pass(&self) -> Option<macroquad::texture::RenderPass> {
        self.0.target.as_ref().map(|t| t.render_pass.clone())
    }
    fn viewport(&self) -> Option<(i32, i32, i32, i32)> {
        None
    }
}

pub struct Layout {
    pub sidebar: Rect,
    pub scene: Rect,
    pub plot_a: Rect,
    pub plot_b: Rect,
    pub timeline: Rect,
}
impl Layout {
    pub fn new(w: f32, h: f32) -> Self {
        let margin = 24.0;
        let gap = 18.0;
        let side = (w * 0.235).clamp(270.0, 326.0);
        let right = margin + side + gap;
        let available = (w - right - margin).max(400.0);
        let plot_h = (h * 0.265).clamp(186.0, 280.0);
        let plot_y = h - 152.0 - plot_h;
        let scene_h = (plot_y - 144.0 - gap).max(200.0);
        Self {
            sidebar: Rect::new(margin, 144.0, side, h - 296.0),
            scene: Rect::new(right, 144.0, available, scene_h),
            plot_a: Rect::new(right, plot_y, (available - gap) / 2.0, plot_h),
            plot_b: Rect::new(
                right + (available + gap) / 2.0,
                plot_y,
                (available - gap) / 2.0,
                plot_h,
            ),
            timeline: Rect::new(margin + 12.0, h - 77.0, w - 2.0 * margin - 24.0, 8.0),
        }
    }
}

pub fn panel(r: Rect, title: &str) {
    draw_rectangle(r.x, r.y, r.w, r.h, WHITE);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, RULE);
    heading(title, r.x + 17.0, r.y + 27.0, 18.0, INK);
}
pub fn centered(s: &str, x: f32, y: f32, size: f32, color: Color) {
    text(s, x - width(s, size) / 2.0, y, size, color);
}
pub fn right(s: &str, x: f32, y: f32, size: f32, color: Color) {
    text(s, x - width(s, size), y, size, color);
}
pub fn dashed(a: Vec2, b: Vec2, color: Color) {
    let distance = a.distance(b);
    let direction = (b - a).normalize_or_zero();
    let mut d = 0.0;
    while d < distance {
        let end = (d + 5.0).min(distance);
        let p = a + direction * d;
        let q = a + direction * end;
        draw_line(p.x, p.y, q.x, q.y, 1.3, color);
        d += 9.0;
    }
}
pub fn line(a: Vec2, b: Vec2, color: Color, thickness: f32) {
    draw_line(a.x, a.y, b.x, b.y, thickness, color);
}
pub fn time(seconds: f64) -> String {
    if seconds == 0.0 {
        "0 s".into()
    } else if seconds >= 1.0 {
        format!("{seconds:.4} s")
    } else if seconds >= 1e-3 {
        format!("{:.4} ms", seconds * 1e3)
    } else if seconds >= 1e-6 {
        format!("{:.4} µs", seconds * 1e6)
    } else {
        format!("{:.3} ns", seconds * 1e9)
    }
}
pub fn length(m: f64) -> String {
    if m >= 1e7 {
        format!("{:.4e} km", m / 1000.0)
    } else if m >= 1000.0 {
        format!("{:.4} km", m / 1000.0)
    } else {
        format!("{m:.4} m")
    }
}

pub fn header(canvas: &Canvas, title: &str, subtitle: &str, active: usize) {
    canvas.activate();
    clear_background(PAPER);
    heading(title, 24.0, 44.0, 30.0, INK);
    text(subtitle, 24.0, 73.0, 16.0, MUTED);
    right(
        "COMPUTATIONAL PHYSICS / f64",
        canvas.width - 24.0,
        37.0,
        13.0,
        MUTED,
    );
    draw_line(24.0, 89.0, canvas.width - 24.0, 89.0, 1.0, RULE);
    for (i, label) in [
        "1/4   Dust collapse",
        "2   Newtonian shells",
        "3   N-body model",
        "5   Black-hole optics",
        "6   Compact dust",
    ]
    .iter()
    .enumerate()
    {
        let cell = (canvas.width - 48.0) / 5.0;
        let x = 24.0 + i as f32 * cell;
        if i == active {
            draw_rectangle(x, 99.0, cell - 12.0, 30.0, WHITE);
            draw_line(x, 130.0, x + cell - 12.0, 130.0, 2.0, BLUE);
        }
        text(
            label,
            x + 10.0,
            120.0,
            15.0,
            if i == active { INK } else { MUTED },
        );
    }
}
pub fn rows(r: Rect, title: &str, items: &[(&str, String)]) {
    panel(r, title);
    let row = (r.h - 60.0) / items.len().max(1) as f32;
    for (i, (key, value)) in items.iter().enumerate() {
        let y = r.y + 54.0 + i as f32 * row;
        text(key, r.x + 18.0, y, 13.0, MUTED);
        let size = if width(value, 20.0) > r.w - 36.0 {
            16.0
        } else {
            20.0
        };
        let displayed = crate::typography::elide(value, size, r.w - 36.0);
        heading(&displayed, r.x + 18.0, y + 23.0, size, INK);
    }
}
pub fn footer(canvas: &Canvas, scope: &str, details: &str, controls: &str) {
    text(scope, 24.0, canvas.height - 132.0, 14.0, INK);
    text(details, 24.0, canvas.height - 111.0, 13.0, MUTED);
    text(controls, 24.0, canvas.height - 30.0, 14.0, INK);
    text(
        "1/4  dust collapse     2  shells     3  particles     5  black-hole optics     6  compact dust     F12  4K figure     Esc  close",
        24.0,
        canvas.height - 10.0,
        13.0,
        MUTED,
    );
    EXPORT_NOTICE.with(|notice| {
        if canvas.target.is_none()
            && let Some(message) = notice.borrow().as_ref()
        {
            text(message, 24.0, canvas.height - 71.0, 13.0, BLUE);
        }
    });
}
/// Axes stay outside the data rectangle. No labels are drawn over the scene.
pub fn axes(
    r: Rect,
    title: &str,
    x_label: &str,
    y_label: &str,
    xlim: (f64, f64),
    ylim: (f64, f64),
) -> Rect {
    panel(r, title);
    let a = Rect::new(r.x + 60.0, r.y + 53.0, r.w - 82.0, r.h - 110.0);
    draw_line(a.x, a.y, a.x, a.y + a.h, 1.0, INK);
    draw_line(a.x, a.y + a.h, a.x + a.w, a.y + a.h, 1.0, INK);
    for i in 0..=4 {
        let t = i as f32 / 4.0;
        let x = a.x + t * a.w;
        let y = a.y + (1.0 - t) * a.h;
        draw_line(x, a.y + a.h, x, a.y + a.h + 5.0, 1.0, INK);
        draw_line(a.x - 5.0, y, a.x, y, 1.0, INK);
        centered(
            &format!("{:.2}", xlim.0 + f64::from(t) * (xlim.1 - xlim.0)),
            x,
            a.y + a.h + 20.0,
            12.0,
            INK,
        );
        right(
            &format!("{:.2}", ylim.0 + f64::from(t) * (ylim.1 - ylim.0)),
            a.x - 9.0,
            y + 4.0,
            12.0,
            INK,
        );
    }
    text(y_label, a.x, a.y - 12.0, 13.0, MUTED);
    centered(x_label, a.x + a.w / 2.0, r.y + r.h - 15.0, 13.0, INK);
    a
}
pub fn project(a: Rect, p: (f64, f64), x: (f64, f64), y: (f64, f64)) -> Vec2 {
    vec2(
        a.x + ((p.0 - x.0) / (x.1 - x.0)) as f32 * a.w,
        a.y + (1.0 - (p.1 - y.0) / (y.1 - y.0)) as f32 * a.h,
    )
}
pub fn key_line(label: &str, x: f32, y: f32, color: Color, dash: bool) {
    if dash {
        dashed(vec2(x, y - 4.0), vec2(x + 22.0, y - 4.0), color);
    } else {
        draw_line(x, y - 4.0, x + 22.0, y - 4.0, 2.0, color);
    }
    text(label, x + 29.0, y, 12.0, INK);
}
thread_local! {static EXPORT_NOTICE: std::cell::RefCell<Option<String>>=const {std::cell::RefCell::new(None)};}

pub fn export(
    label: &str,
    metadata: &str,
    mut draw: impl FnMut(&Canvas),
) -> std::io::Result<String> {
    let directory = crate::view_stellar::export_directory()?;
    std::fs::create_dir_all(&directory)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let base = directory.join(format!("figure-{label}-{stamp}"));
    let target = render_target_ex(
        3840,
        2400,
        RenderTargetParams {
            sample_count: 1,
            depth: true,
        },
    );
    let canvas = Canvas {
        width: 1600.0,
        height: 1000.0,
        density: 2.4,
        target: Some(target.clone()),
    };
    crate::typography::raster_scale(canvas.density / screen_dpi_scale());
    draw(&canvas);
    // Same flush used by Macroquad's get_screen_data, for an off-screen target.
    unsafe {
        get_internal_gl().flush();
    }
    let image = target.texture.get_texture_data();
    crate::typography::raster_scale(1.0);
    set_default_camera();
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(base.with_extension("png"))?;
    stellar_collapse::figures::write_png(file, 3840, 2400, &image.bytes, true, metadata)?;
    std::fs::write(base.with_extension("txt"), metadata)?;
    Ok(base
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned())
}
pub fn announce_export(result: std::io::Result<String>) {
    EXPORT_NOTICE.with(|slot| {
        *slot.borrow_mut() = Some(match result {
            Ok(name) => format!("Exported output/{name}.png + state metadata"),
            Err(e) => format!("Figure export failed: {e}"),
        })
    });
}
