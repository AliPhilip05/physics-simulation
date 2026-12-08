//! Scientific figure layout for the analytic Oppenheimer–Snyder model.
use crate::presentation::{
    self as ui, BLUE, Canvas, DARK, INK, Layout, MUTED, ORANGE, PAPER, RULE,
};
use crate::typography::{self, draw_text as text, heading};
use crate::view_relativistic::{
    OrbitCamera, draw_accretion_disk, draw_textured_star, draw_wire_sphere, make_star_texture,
};
use macroquad::prelude::*;
use stellar_collapse::{
    figures::{self, Plot},
    stellar::{Clock, Preset, StellarCollapse, write_csv},
};

pub struct StellarView {
    camera: OrbitCamera,
    texture: Option<Texture2D>,
    pub cutaway: bool,
    pub follow: bool,
    show_disk: bool,
    export_requested: bool,
    pub message: Option<(String, f64)>,
}
impl Default for StellarView {
    fn default() -> Self {
        Self {
            camera: OrbitCamera::default(),
            texture: None,
            cutaway: false,
            follow: true,
            show_disk: true,
            export_requested: false,
            message: None,
        }
    }
}
impl StellarView {
    pub fn reset_scene(&mut self) {
        self.camera.reset();
        self.cutaway = false;
        self.follow = true;
        self.message = None;
    }
    pub fn update(&mut self, model: &mut StellarCollapse) {
        let canvas = Canvas::screen();
        let pointer =
            vec2(mouse_position().0, mouse_position().1) * (canvas.width / screen_width());
        let layout = Layout::new(canvas.width, canvas.height);
        let timeline = layout.timeline;
        if is_key_pressed(KeyCode::C) {
            self.camera.reset();
        }
        if is_key_pressed(KeyCode::H) {
            self.cutaway = !self.cutaway;
        }
        if is_key_pressed(KeyCode::Z) {
            self.follow = !self.follow;
        }
        if is_key_pressed(KeyCode::P) {
            *model = StellarCollapse::new(model.preset.next());
            self.reset_scene();
        }
        if is_key_pressed(KeyCode::T) {
            model.toggle_clock();
        }
        if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) {
            model.speed = (model.speed * 2.0).min(16.0);
        }
        if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) {
            model.speed = (model.speed / 2.0).max(0.125);
        }
        if is_key_pressed(KeyCode::J) || is_key_pressed(KeyCode::K) {
            model.paused = true;
            let direction = if is_key_pressed(KeyCode::K) {
                1.0
            } else {
                -1.0
            };
            let _ = model.seek((model.progress() + direction * 0.005).clamp(0.0, 1.0));
        }
        if is_key_pressed(KeyCode::B) {
            model.seek_horizon();
        }
        if is_mouse_button_down(MouseButton::Left) && timeline.contains(pointer) {
            model.paused = true;
            let _ = model.seek(f64::from(
                ((pointer.x - timeline.x) / timeline.w).clamp(0.0, 1.0),
            ));
        } else if layout.scene.contains(pointer) {
            self.camera.update(get_frame_time().min(0.05));
        }
        if is_key_pressed(KeyCode::I) {
            self.show_disk = !self.show_disk;
        }
        if is_key_pressed(KeyCode::F12) {
            model.paused = true;
            self.export_requested = true;
        }
        if is_key_pressed(KeyCode::E) {
            let result = (|| -> std::io::Result<String> {
                let directory = export_directory()?;
                std::fs::create_dir_all(&directory)?;
                let path = directory.join(format!(
                    "collapse-{}-{}.csv",
                    model.preset.key(),
                    chrono_free_stamp()
                ));
                let file = std::fs::OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .open(&path)?;
                write_csv(std::io::BufWriter::new(file), model.preset, 2001)?;
                Ok(path.display().to_string())
            })();
            self.message = Some((
                match result {
                    Ok(path) => format!("Exported {path}"),
                    Err(err) => format!("Export failed: {err}"),
                },
                get_time(),
            ));
        }
    }

    pub fn draw(&mut self, model: &StellarCollapse) {
        if self.texture.is_none() {
            self.texture = Some(make_star_texture());
        }
        self.board(model, &Canvas::screen());
        if self.export_requested {
            self.export_requested = false;
            let result = self.export_figure(model);
            self.message = Some((
                match result {
                    Ok(p) => format!("Figure exported: {p}"),
                    Err(e) => format!("Export failed: {e}"),
                },
                get_time(),
            ));
        }
    }
    fn board(&self, model: &StellarCollapse, canvas: &Canvas) {
        canvas.activate();
        clear_background(PAPER);
        let w = canvas.width;
        let h = canvas.height;
        let l = Layout::new(w, h);
        heading("Relativistic dust collapse", 24.0, 44.0, 31.0, INK);
        text(
            "Oppenheimer–Snyder solution · homogeneous sphere released from rest",
            25.0,
            72.0,
            17.0,
            MUTED,
        );
        ui::right(
            "ANALYTIC MODEL  /  SI UNITS  /  f64",
            w - 24.0,
            36.0,
            13.0,
            MUTED,
        );
        ui::right(
            "3D geometry + physical diagnostics",
            w - 24.0,
            61.0,
            16.0,
            INK,
        );
        draw_line(24.0, 89.0, w - 24.0, 89.0, 1.0, RULE);
        for (i, (key, label)) in [
            ("1 / 4", "Dust collapse"),
            ("2", "Newtonian shells"),
            ("3", "N-body model"),
            ("5", "Schwarzschild optics"),
            ("6", "Compact dust"),
        ]
        .iter()
        .enumerate()
        {
            let x = 24.0 + i as f32 * ((w - 48.0) / 5.0);
            if i == 0 {
                draw_rectangle(x, 99.0, (w - 48.0) / 5.0 - 12.0, 30.0, WHITE);
                draw_line(x, 130.0, x + (w - 48.0) / 5.0 - 12.0, 130.0, 2.0, BLUE);
            }
            text(
                format!("{key}   {label}"),
                x + 10.0,
                120.0,
                15.0,
                if i == 0 { INK } else { MUTED },
            );
        }
        self.sidebar(model, l.sidebar);
        draw_rectangle(l.scene.x, l.scene.y, l.scene.w, l.scene.h, DARK);
        self.scene(model, canvas, l.scene);
        self.scene_annotations(model, l.scene);
        draw_rectangle_lines(l.scene.x, l.scene.y, l.scene.w, l.scene.h, 1.0, RULE);
        self.plot(model, Plot::Trajectory, l.plot_a, "b  Surface trajectory");
        self.plot(model, Plot::FinalApproach, l.plot_b, "c  Final approach");
        let footer_y = h - 134.0;
        text(
            if model.preset == Preset::Sun {
                "Model scope: hypothetical solar analogue; the real Sun does not collapse into a black hole."
            } else {
                "Model scope: homogeneous, pressureless, nonrotating dust. No equation of state, fusion, or radiation transport."
            },
            24.0,
            footer_y,
            14.0,
            INK,
        );
        text(
            "The 3D view is an areal-radius diagram. Color is illustrative. The disk is an optional external overlay, not a collapse prediction.",
            24.0,
            footer_y + 20.0,
            13.0,
            MUTED,
        );
        self.timeline(model, l.timeline);
        text(
            "Space  play/pause     R  reset     P  preset     T  clock     J/K  step     B  surface crossing     E  CSV     F12  4K figure",
            24.0,
            h - 30.0,
            14.0,
            INK,
        );
        text(
            "Drag / arrows  orbit     Wheel  zoom     C  camera     H  interior     I  disk overlay     Z  fixed/follow scale     Esc  close",
            24.0,
            h - 10.0,
            13.0,
            MUTED,
        );
        if canvas.target.is_none()
            && let Some((message, at)) = &self.message
            && get_time() - at < 7.0
        {
            draw_rectangle(l.scene.x, l.scene.y + 57.0, l.scene.w, 27.0, DARK);
            text(
                typography::elide(message, 13.0, l.scene.w - 24.0),
                l.scene.x + 12.0,
                l.scene.y + 75.0,
                13.0,
                WHITE,
            );
        }
    }
    fn sidebar(&self, model: &StellarCollapse, r: Rect) {
        ui::panel(r, "Model specification");
        let p = model.parameters();
        let s = model.snapshot();
        let x = r.x + 18.0;
        let right = r.x + r.w - 18.0;
        text(
            match model.preset {
                Preset::Sun => "Solar analogue · hypothetical",
                Preset::Core => "Unsupported massive core",
                Preset::Massive => "Massive dust sphere",
            },
            x,
            r.y + 54.0,
            17.0,
            INK,
        );
        for (i, (key, value)) in [
            ("Mass M", format!("{:.4e} kg", p.mass_kg())),
            (
                "Initial radius R₀",
                format!("{:.4e} m", p.initial_radius_m()),
            ),
            (
                "Initial compactness",
                format!("{:.3e}", p.initial_compactness()),
            ),
            ("Pressure / rotation", "0 / 0".into()),
        ]
        .iter()
        .enumerate()
        {
            text(key, x, r.y + 86.0 + i as f32 * 25.0, 14.0, MUTED);
            ui::right(value, right, r.y + 86.0 + i as f32 * 25.0, 15.0, INK);
        }
        let divider = r.y + 177.0;
        draw_line(x, divider, right, divider, 1.0, RULE);
        heading("Current physical state", x, divider + 29.0, 18.0, INK);
        let status = if model.finished() {
            "Display endpoint · R = 0.2 Rs"
        } else if s.compactness >= 1.0 {
            "Surface at / inside Rs"
        } else if s.event_horizon_m.is_some() {
            "Event horizon inside matter"
        } else if model.paused {
            "Paused"
        } else {
            "Free fall"
        };
        text(status, x, divider + 53.0, 15.0, INK);
        let row = (r.h - 275.0).clamp(260.0, 430.0) / 6.0;
        for (i, (key, value)) in [
            ("Surface radius R", ui::length(s.radius_m)),
            (
                "Schwarzschild radius Rs",
                ui::length(p.schwarzschild_radius_m()),
            ),
            ("Compactness Rs / R", format!("{:.4e}", s.compactness)),
            ("Comoving proper time τ", ui::time(s.proper_time_s)),
            ("Time remaining Δτ", ui::time(s.remaining_s)),
            (
                "Uniform density ρ",
                format!("{:.4e} kg m⁻³", s.density_kg_m3),
            ),
        ]
        .iter()
        .enumerate()
        {
            let y = divider + 86.0 + i as f32 * row;
            text(key, x, y, 13.0, MUTED);
            heading(value, x, y + 25.0, 23.0, INK);
        }
        if r.h > 680.0 {
            let residual =
                (4.0 * std::f64::consts::PI / 3.0 * s.density_kg_m3 * s.radius_m.powi(3)
                    / p.mass_kg()
                    - 1.0)
                    .abs();
            text(
                format!("Mass consistency residual  {residual:.1e}"),
                x,
                r.y + r.h - 20.0,
                13.0,
                MUTED,
            );
        }
    }
    fn scene_annotations(&self, model: &StellarCollapse, r: Rect) {
        heading(
            "a  Three-dimensional areal-radius view",
            r.x + 17.0,
            r.y + 27.0,
            18.0,
            WHITE,
        );
        text(
            if self.cutaway {
                "Interior material boundaries and event horizon"
            } else if model.snapshot().compactness >= 1.0 {
                "Black horizon · schematic external disk"
            } else {
                "Emitting surface · illustrative granulation"
            },
            r.x + 17.0,
            r.y + 49.0,
            14.0,
            Color::new(0.74, 0.78, 0.84, 1.0),
        );
        let scale = scene_scale(model, self.follow);
        let distance = self.camera.camera_position().length();
        let pixels_per_world = r.h / (2.0 * distance * (std::f32::consts::PI / 8.0).tan());
        let desired = scale * f64::from(105.0 / pixels_per_world);
        let magnitude = 10.0_f64.powf(desired.log10().floor());
        let bar = [1.0, 2.0, 5.0, 10.0]
            .into_iter()
            .map(|m| m * magnitude)
            .min_by(|a, b| (a - desired).abs().total_cmp(&(b - desired).abs()))
            .unwrap();
        let length = (bar / scale) as f32 * pixels_per_world;
        let start = vec2(r.x + 20.0, r.y + r.h - 35.0);
        ui::line(start, start + vec2(length, 0.0), WHITE, 2.0);
        for dx in [0.0, length] {
            ui::line(start + vec2(dx, -4.0), start + vec2(dx, 4.0), WHITE, 1.0);
        }
        text(
            format!("{} at center plane", ui::length(bar)),
            start.x,
            start.y + 21.0,
            12.0,
            WHITE,
        );
        ui::right(
            if self.follow {
                "Adaptive view scale · Z to fix"
            } else {
                "Fixed initial scale"
            },
            r.x + r.w - 16.0,
            r.y + r.h - 15.0,
            13.0,
            WHITE,
        );
        ui::right(
            if self.show_disk {
                "I  Disk overlay: on"
            } else {
                "I  Disk overlay: off"
            },
            r.x + r.w - 16.0,
            r.y + 27.0,
            13.0,
            WHITE,
        );
    }
    fn plot(&self, model: &StellarCollapse, kind: Plot, r: Rect, title: &str) {
        ui::panel(r, title);
        let d = figures::data(model, kind);
        let area = Rect::new(r.x + 60.0, r.y + 48.0, r.w - 78.0, r.h - 104.0);
        let point = |p: (f64, f64)| {
            let (x, y) = d.project(p);
            vec2(area.x + x as f32 * area.w, area.y + y as f32 * area.h)
        };
        draw_line(area.x, area.y, area.x, area.y + area.h, 1.0, INK);
        draw_line(
            area.x,
            area.y + area.h,
            area.x + area.w,
            area.y + area.h,
            1.0,
            INK,
        );
        let step = if d.log_x {
            ((d.x_limits.1 - d.x_limits.0) / 3.0).ceil()
        } else {
            0.25
        };
        let mut tick = d.x_limits.0;
        while tick <= d.x_limits.1 + 1e-9 {
            let p = point((tick, d.y_limits.0));
            draw_line(p.x, p.y, p.x, p.y + 5.0, 1.0, INK);
            ui::centered(
                &if d.log_x {
                    format!("1e{tick:.0}")
                } else {
                    format!("{tick:.2}")
                },
                p.x,
                p.y + 20.0,
                12.0,
                INK,
            );
            tick += step;
        }
        for exponent in d.y_limits.0.ceil() as i32..=d.y_limits.1.floor() as i32 {
            let p = point((d.x_limits.0, f64::from(exponent)));
            draw_line(area.x - 5.0, p.y, area.x, p.y, 1.0, INK);
            ui::right(
                &format!("1e{exponent}"),
                area.x - 10.0,
                p.y + 4.0,
                12.0,
                INK,
            );
        }
        let hy = point((0.0, d.horizon_y)).y;
        ui::dashed(vec2(area.x, hy), vec2(area.x + area.w, hy), INK);
        text("Rs", area.x + 6.0, hy - 5.0, 12.0, INK);
        // Only draw segments wholly within the plot; the near-horizon panel
        // has deliberate limits instead of compressing early-time values.
        for pair in d.points.windows(2) {
            let a = point(pair[0]);
            let b = point(pair[1]);
            if area.contains(a) && area.contains(b) {
                ui::line(a, b, BLUE, 1.8);
            }
        }
        let dot = point(d.current);
        if area.contains(dot) {
            draw_circle(dot.x, dot.y, 4.0, ORANGE);
            draw_circle_lines(dot.x, dot.y, 4.8, 1.0, WHITE);
        }
        ui::centered(
            d.x_label,
            area.x + area.w / 2.0,
            r.y + r.h - 15.0,
            13.0,
            INK,
        );
        text("R / Rs (log)", area.x, area.y - 9.0, 12.0, MUTED);
    }
    fn timeline(&self, model: &StellarCollapse, r: Rect) {
        heading(
            if model.paused { "Paused" } else { "Running" },
            r.x,
            r.y - 15.0,
            16.0,
            INK,
        );
        text(
            format!(
                "{:.3}× playback   ·   {:.1}% presentation",
                model.speed,
                model.progress() * 100.0
            ),
            r.x + 76.0,
            r.y - 15.0,
            14.0,
            MUTED,
        );
        ui::right(
            match model.clock {
                Clock::LogRadius => "Log-radius presentation · nonuniform physical time",
                Clock::ProperTime => "Uniform comoving proper time",
            },
            r.x + r.w,
            r.y - 15.0,
            14.0,
            INK,
        );
        draw_rectangle(r.x, r.y, r.w, r.h, RULE);
        draw_rectangle(r.x, r.y, r.w * model.progress() as f32, r.h, BLUE);
        let p = model.parameters();
        let crossing = p.progress_at_scale(p.initial_compactness(), model.clock) as f32;
        let x = r.x + crossing * r.w;
        draw_line(x, r.y - 4.0, x, r.y + r.h + 4.0, 1.5, INK);
        draw_circle(r.x + model.progress() as f32 * r.w, r.y + 4.0, 5.0, ORANGE);
    }
    fn export_figure(&self, model: &StellarCollapse) -> std::io::Result<String> {
        let directory = export_directory()?;
        std::fs::create_dir_all(&directory)?;
        let stem = directory.join(format!(
            "figure-{}-{}",
            model.preset.key(),
            chrono_free_stamp()
        ));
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
        typography::raster_scale(canvas.density / screen_dpi_scale());
        self.board(model, &canvas);
        // Flush queued geometry before reading this off-screen render target.
        unsafe {
            get_internal_gl().flush();
        }
        let image = target.texture.get_texture_data();
        let metadata = format!(
            "{}camera_render_position={:?}\ninterior={}\ndisk_overlay={}\nimage_pixels=3840x2400\n",
            figures::metadata(model),
            self.camera.camera_position(),
            self.cutaway,
            self.show_disk
        );
        let create = |suffix: &str| {
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(stem.with_extension(suffix))
        };
        let result = (|| {
            figures::write_png(create("png")?, 3840, 2400, &image.bytes, true, &metadata)?;
            figures::write_svg(create("svg")?, model)?;
            write_csv(std::io::BufWriter::new(create("csv")?), model.preset, 2001)?;
            std::fs::write(stem.with_extension("txt"), metadata)?;
            Ok::<_, std::io::Error>(stem.display().to_string())
        })();
        typography::raster_scale(1.0);
        set_default_camera();
        result
    }
    fn scene(&self, model: &StellarCollapse, canvas: &Canvas, area: Rect) {
        let s = model.snapshot();
        let p = model.parameters();
        let scale = scene_scale(model, self.follow);
        let radius = (s.radius_m / scale) as f32;
        let rs = (p.schwarzschild_radius_m() / scale) as f32;
        set_camera(&Camera3D {
            position: self.camera.camera_position(),
            target: Vec3::ZERO,
            up: Vec3::Y,
            aspect: Some(area.w / area.h),
            viewport: Some(canvas.viewport(area)),
            render_target: canvas.target.clone(),
            ..Default::default()
        });
        if self.cutaway {
            // Equal Misner-Sharp mass boundaries, not Euclidean proper volumes.
            for i in 1..=10 {
                let fraction = (i as f64 / 10.0).cbrt();
                draw_wire_sphere(
                    Vec3::ZERO,
                    radius * fraction as f32,
                    8,
                    6,
                    Color::new(1.0, 0.52, 0.15, 0.10 + 0.5 * (i as f32 / 10.0)),
                );
            }
        } else if s.compactness < 1.0 - 1e-12 {
            // Draw the opaque surface before transparent glow; the default 3D
            // material writes depth even for translucent geometry.
            draw_textured_star(
                radius,
                surface_color(s.radial_photon_shift.unwrap_or(0.0)),
                self.texture.as_ref(),
                self.camera.camera_position(),
            );
            for i in 1..=5 {
                draw_sphere_ex(
                    Vec3::ZERO,
                    radius * (1.0 + i as f32 * 0.024),
                    None,
                    Color::new(1.0, 0.24, 0.025, 0.018),
                    DrawSphereParams {
                        rings: 24,
                        slices: 48,
                        ..Default::default()
                    },
                );
            }
        }
        if let Some(horizon) = s.event_horizon_m {
            let hr = (horizon / scale) as f32;
            if !self.cutaway && s.compactness >= 1.0 - 1e-12 {
                draw_sphere_ex(
                    Vec3::ZERO,
                    hr,
                    None,
                    BLACK,
                    DrawSphereParams {
                        rings: 40,
                        slices: 80,
                        ..Default::default()
                    },
                );
            }
            if self.cutaway {
                draw_wire_sphere(
                    Vec3::ZERO,
                    hr * 1.003,
                    20,
                    12,
                    Color::new(0.2, 0.85, 0.75, 0.7),
                );
            }
            if !self.cutaway && self.show_disk && s.compactness >= 1.0 - 1e-12 {
                // The camera remains the same 3D orbit camera through collapse.
                // Disk motion is presentation styling tied to progress, so
                // pause and seeking freeze/reverse it along with the surface.
                let progress = disk_progress(model);
                draw_accretion_disk(
                    hr,
                    3.0 * hr,
                    10.0 * hr,
                    progress,
                    (model.progress() * std::f64::consts::TAU * 12.0) as f32,
                );
                draw_horizon_outline(hr, self.camera.camera_position());
            }
        }
        if rs > 0.003 && rs < 12.0 && (self.cutaway || s.compactness < 1.0) {
            // A fixed mass radius is only a REFERENCE until the horizon reaches it.
            draw_wire_sphere(
                Vec3::ZERO,
                rs * 1.008,
                8,
                4,
                Color::new(0.22, 0.4, 0.8, 0.25),
            );
        }
        canvas.activate();
    }
}

fn scene_scale(model: &StellarCollapse, follow: bool) -> f64 {
    let p = model.parameters();
    if follow {
        (p.initial_radius_m() * model.snapshot().scale.powf(0.90))
            .max((2.4 + 3.6 * f64::from(disk_progress(model))) * p.schwarzschild_radius_m())
            / 1.35
    } else {
        p.initial_radius_m() / 1.35
    }
}
fn chrono_free_stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}
pub(crate) fn export_directory() -> std::io::Result<std::path::PathBuf> {
    let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if project.join("Cargo.toml").is_file() {
        return Ok(project.join("output"));
    }
    let cwd = std::env::current_dir()?;
    if cwd.join("Cargo.toml").is_file() {
        return Ok(cwd.join("output"));
    }
    if let Ok(executable) = std::env::current_exe() {
        for ancestor in executable.ancestors() {
            if ancestor.join("Cargo.toml").is_file() {
                return Ok(ancestor.join("output"));
            }
        }
    }
    Ok(cwd.join("output"))
}
fn disk_progress(model: &StellarCollapse) -> f32 {
    let t = (model.snapshot().compactness.ln() / 5.0_f64.ln()).clamp(0.0, 1.0) as f32;
    t * t * (3.0 - 2.0 * t)
}

/// A diagrammatic silhouette marker on the areal-radius horizon; no photon
/// ring or lensed shadow is implied. Mode 5 computes those light paths.
fn draw_horizon_outline(radius: f32, camera: Vec3) {
    let normal = camera.normalize();
    let horizontal = normal.cross(Vec3::Y).normalize();
    let vertical = normal.cross(horizontal);
    for i in 0..128 {
        let angle0 = i as f32 / 128.0 * std::f32::consts::TAU;
        let angle1 = (i + 1) as f32 / 128.0 * std::f32::consts::TAU;
        let point =
            |angle: f32| radius * 1.005 * (horizontal * angle.cos() + vertical * angle.sin());
        draw_line_3d(
            point(angle0),
            point(angle1),
            Color::new(0.3, 0.85, 0.77, 0.6),
        );
    }
}

/// Color styling informed by outward radial photon energy loss. This is NOT
/// spectral radiative transfer, nor a distant-observer reception-time image.
fn surface_color(photon_shift: f64) -> Color {
    let g = photon_shift.clamp(0.0, 1.0) as f32;
    let brightness = 0.15 + 0.85 * g.powf(0.30);
    Color::new(
        brightness,
        0.93 * brightness * g.powf(0.22),
        0.78 * brightness * g.sqrt(),
        1.0,
    )
}
