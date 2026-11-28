use macroquad::prelude::*;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use crate::blackhole::{
    BlackHoleImage, CRITICAL_IMPACT_PARAMETER, DISK_INNER_RADIUS, DISK_OUTER_RADIUS,
    EVENT_HORIZON_RADIUS, IMAGE_HEIGHT, IMAGE_WIDTH, MASS_LENGTH, OBSERVER_RADIUS,
    PHOTON_SPHERE_RADIUS, render_image_cancellable,
};

pub struct BlackHoleView {
    image: Texture2D,
    inclination_degrees: f64,
    summary: crate::blackhole::ImageSummary,
    render_receiver: Option<Receiver<(f64, BlackHoleImage)>>,
    render_cancel: Option<Arc<AtomicBool>>,
    ready: bool,
}

impl Default for BlackHoleView {
    fn default() -> Self {
        Self::new(65.0)
    }
}

impl BlackHoleView {
    pub fn new(inclination_degrees: f64) -> Self {
        let inclination_degrees = inclination_degrees.clamp(0.0, 90.0);
        let empty_pixels = vec![0; usize::from(IMAGE_WIDTH) * usize::from(IMAGE_HEIGHT) * 4];
        let image = Texture2D::from_rgba8(IMAGE_WIDTH, IMAGE_HEIGHT, &empty_pixels);
        image.set_filter(FilterMode::Linear);
        let mut view = Self {
            image,
            inclination_degrees,
            summary: crate::blackhole::ImageSummary::default(),
            render_receiver: None,
            render_cancel: None,
            ready: false,
        };
        view.request_render();
        view
    }

    pub fn adjust_inclination(&mut self, change_degrees: f64) {
        let inclination = (self.inclination_degrees + change_degrees).clamp(0.0, 90.0);
        if (inclination - self.inclination_degrees).abs() > f64::EPSILON {
            self.inclination_degrees = inclination;
            self.request_render();
        }
    }

    pub fn reset(&mut self) {
        self.inclination_degrees = 65.0;
        self.request_render();
    }

    fn request_render(&mut self) {
        if let Some(cancelled) = self.render_cancel.take() {
            cancelled.store(true, Ordering::Relaxed);
        }
        let inclination = self.inclination_degrees;
        let cancelled = Arc::new(AtomicBool::new(false));
        let worker_cancelled = Arc::clone(&cancelled);
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let frame =
                render_image_cancellable(IMAGE_WIDTH, IMAGE_HEIGHT, inclination, &worker_cancelled);
            let _ = sender.send((inclination, frame));
        });
        self.render_receiver = Some(receiver);
        self.render_cancel = Some(cancelled);
    }

    fn receive_render(&mut self) {
        let Some(receiver) = self.render_receiver.take() else {
            return;
        };
        match receiver.try_recv() {
            Ok((inclination, frame)) if (inclination - self.inclination_degrees).abs() < 1e-9 => {
                self.image = Texture2D::from_rgba8(frame.width, frame.height, &frame.rgba);
                self.image.set_filter(FilterMode::Linear);
                self.summary = frame.summary;
                self.ready = true;
                self.render_cancel = None;
            }
            Ok(_) | Err(TryRecvError::Disconnected) => self.render_cancel = None,
            Err(TryRecvError::Empty) => self.render_receiver = Some(receiver),
        }
    }

    /// Share the calculated exterior with the formation scene, without its HUD.
    /// This is a static exterior preview, not time-dependent stellar optics.
    pub fn draw_scene(&mut self, bounds: Rect, opacity: f32) -> bool {
        self.receive_render();
        if !self.ready {
            return false;
        }
        if opacity <= 0.0 {
            return true;
        }
        let ratio = f32::from(IMAGE_WIDTH) / f32::from(IMAGE_HEIGHT);
        let width = bounds.w.min(bounds.h * ratio);
        let height = width / ratio;
        draw_texture_ex(
            &self.image,
            bounds.x + (bounds.w - width) / 2.0,
            bounds.y + (bounds.h - height) / 2.0,
            Color::new(1.0, 1.0, 1.0, opacity),
            DrawTextureParams {
                dest_size: Some(vec2(width, height)),
                ..Default::default()
            },
        );
        true
    }

    pub fn draw(&mut self) {
        self.receive_render();
        clear_background(Color::from_rgba(2, 3, 9, 255));
        let source_ratio = f32::from(IMAGE_WIDTH) / f32::from(IMAGE_HEIGHT);
        let screen_ratio = screen_width() / screen_height().max(1.0);
        let (draw_width, draw_height) = if screen_ratio > source_ratio {
            (screen_height() * source_ratio, screen_height())
        } else {
            (screen_width(), screen_width() / source_ratio)
        };
        draw_texture_ex(
            &self.image,
            (screen_width() - draw_width) * 0.5,
            (screen_height() - draw_height) * 0.5,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(draw_width, draw_height)),
                ..Default::default()
            },
        );

        draw_rectangle(16.0, 14.0, 510.0, 252.0, Color::from_rgba(5, 9, 20, 226));
        draw_text("BLACK HOLE  /  SCHWARZSCHILD", 29.0, 42.0, 20.0, WHITE);
        draw_text(
            "BACKWARD-TRACED LIGHT • STATIC VIEW",
            29.0,
            62.0,
            13.0,
            GRAY,
        );
        draw_text(
            format!(
                "Horizon  {:.1}M     Photon sphere  {:.1}M",
                EVENT_HORIZON_RADIUS / MASS_LENGTH,
                PHOTON_SPHERE_RADIUS / MASS_LENGTH
            ),
            28.0,
            87.0,
            14.0,
            SKYBLUE,
        );
        draw_text(
            format!(
                "Shadow edge  b = {:.3}M     Disk  {:.0}–{:.0}M",
                CRITICAL_IMPACT_PARAMETER / MASS_LENGTH,
                DISK_INNER_RADIUS / MASS_LENGTH,
                DISK_OUTER_RADIUS / MASS_LENGTH
            ),
            28.0,
            110.0,
            14.0,
            GOLD,
        );
        draw_text(
            format!(
                "View angle  {:.0}°     Observer  {:.0}M",
                self.inclination_degrees,
                OBSERVER_RADIUS / MASS_LENGTH
            ),
            28.0,
            133.0,
            14.0,
            WHITE,
        );
        draw_text(
            format!(
                "Rays  {} captured · {} disk ({} higher order)",
                self.summary.captured_rays,
                self.summary.disk_rays,
                self.summary.higher_order_disk_rays
            ),
            28.0,
            153.0,
            13.0,
            GRAY,
        );
        draw_text(
            format!(
                "Rays  {} escaped · {} strongly lensed · {} near-critical{}",
                self.summary.escaped_rays,
                self.summary.strongly_lensed_rays,
                self.summary.critical_rays,
                if self.render_receiver.is_some() {
                    " · rendering"
                } else {
                    ""
                }
            ),
            28.0,
            174.0,
            13.0,
            GRAY,
        );
        draw_text(
            "Disk: Newtonian flux · relativistic g⁴ transfer · textured",
            28.0,
            195.0,
            12.0,
            GRAY,
        );
        draw_text(
            "Background: synthetic spherical starfield mapped at infinity",
            28.0,
            215.0,
            12.0,
            GRAY,
        );
        draw_text(
            format!(
                "Render {}×{} px  ·  adaptive RK4 light paths",
                IMAGE_WIDTH, IMAGE_HEIGHT
            ),
            28.0,
            236.0,
            12.0,
            GRAY,
        );
        draw_curvature_inset();
        draw_text(
            "5 black hole   4 collapse   A/D or ←/→ viewing angle   R reset   Esc close",
            22.0,
            screen_height() - 18.0,
            14.0,
            WHITE,
        );
    }
}

fn draw_curvature_inset() {
    let panel_width = 266.0;
    let panel_height = 204.0;
    let left = (screen_width() - panel_width - 18.0).max(12.0);
    let top = (screen_height() - panel_height - 42.0).max(192.0);
    draw_rectangle(
        left,
        top,
        panel_width,
        panel_height,
        Color::from_rgba(5, 9, 20, 224),
    );
    draw_text("LIGHT BENDING", left + 12.0, top + 22.0, 15.0, WHITE);
    draw_text(
        "spacetime curvature • schematic",
        left + 12.0,
        top + 39.0,
        11.0,
        GRAY,
    );

    let area_left = left + 12.0;
    let area_top = top + 49.0;
    let area_width = panel_width - 24.0;
    let area_height = panel_height - 62.0;
    let center = vec2(area_left + area_width * 0.5, area_top + area_height * 0.52);
    let core_radius = 17.0;

    // The displaced grid is an explanatory sketch, not the computed image above.
    for row in 0..=6 {
        let base_y = area_top + row as f32 * area_height / 6.0;
        let mut previous: Option<Vec2> = None;
        for step in 0..=48 {
            let x = area_left + step as f32 * area_width / 48.0;
            let distance = (x - center.x).hypot(base_y - center.y).max(core_radius);
            let displacement = 260.0 / distance;
            let y = base_y + (center.y - base_y) * displacement / distance;
            if let Some(start) = previous {
                draw_line(
                    start.x,
                    start.y,
                    x,
                    y,
                    0.8,
                    Color::from_rgba(69, 105, 145, 112),
                );
            }
            previous = Some(vec2(x, y));
        }
    }
    for column in 0..=8 {
        let base_x = area_left + column as f32 * area_width / 8.0;
        let mut previous: Option<Vec2> = None;
        for step in 0..=48 {
            let y = area_top + step as f32 * area_height / 48.0;
            let distance = (base_x - center.x).hypot(y - center.y).max(core_radius);
            let displacement = 260.0 / distance;
            let x = base_x + (center.x - base_x) * displacement / distance;
            if let Some(start) = previous {
                draw_line(
                    start.x,
                    start.y,
                    x,
                    y,
                    0.8,
                    Color::from_rgba(69, 105, 145, 112),
                );
            }
            previous = Some(vec2(x, y));
        }
    }

    // Two incoming paths curve toward and around the central mass.
    for (offset, color) in [(-42.0_f32, SKYBLUE), (42.0_f32, GOLD)] {
        let mut previous: Option<Vec2> = None;
        for step in 0..=48 {
            let t = step as f32 / 48.0;
            let x = area_left + t * area_width;
            let lensing = (-((x - center.x) / 43.0).powi(2)).exp();
            let y = center.y + offset - offset.signum() * 23.0 * lensing;
            if let Some(start) = previous {
                draw_line(start.x, start.y, x, y, 2.0, color);
            }
            previous = Some(vec2(x, y));
        }
    }
    draw_circle(
        center.x,
        center.y,
        core_radius * 1.48,
        Color::from_rgba(75, 177, 255, 42),
    );
    draw_circle(
        center.x,
        center.y,
        core_radius,
        Color::from_rgba(0, 0, 5, 255),
    );
    draw_circle_lines(
        center.x,
        center.y,
        core_radius * 1.48,
        1.2,
        Color::from_rgba(111, 204, 255, 200),
    );
}
