//! Diagrammatic 3D areal-radius view. Not a camera image or radiative transfer.
use crate::view_relativistic::{
    OrbitCamera, draw_accretion_disk, draw_wire_sphere, make_star_texture,
};
use macroquad::prelude::*;
use stellar_collapse::stellar::{
    Clock, Preset, SOLAR_MASS, SOLAR_RADIUS, StellarCollapse, write_csv,
};

const BG: Color = Color::new(0.018, 0.025, 0.047, 1.0);
const PANEL: Color = Color::new(0.037, 0.052, 0.078, 0.97);
const MUTED: Color = Color::new(0.48, 0.57, 0.66, 1.0);
const INK: Color = Color::new(0.88, 0.91, 0.94, 1.0);
const TEAL: Color = Color::new(0.27, 0.87, 0.78, 1.0);
const AMBER: Color = Color::new(1.0, 0.65, 0.30, 1.0);

pub struct StellarView {
    camera: OrbitCamera,
    texture: Option<Texture2D>,
    pub cutaway: bool,
    pub follow: bool,
    pub message: Option<(String, f64)>,
}

impl Default for StellarView {
    fn default() -> Self {
        Self {
            camera: OrbitCamera::default(),
            texture: None,
            cutaway: false,
            follow: true,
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
        let pointer = vec2(mouse_position().0, mouse_position().1);
        let timeline = timeline_rect();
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
        } else if pointer.x > sidebar_width() && pointer.y < screen_height() - 148.0 {
            self.camera.update(get_frame_time().min(0.05));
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
        clear_background(BG);
        self.scene(model);
        let w = screen_width();
        let h = screen_height();
        let side = sidebar_width();
        draw_rectangle(0.0, 0.0, w, 80.0, BG);
        label("STELLAR / COLLAPSE LAB", 28.0, 31.0, 15.0, TEAL);
        label("A star, across the horizon", 27.0, 63.0, 29.0, INK);
        label("01  PHYSICAL COLLAPSE", w - 245.0, 32.0, 14.0, MUTED);
        label("EXACT RELATIVISTIC DUST MODEL", w - 245.0, 56.0, 12.0, TEAL);
        draw_rectangle(18.0, 94.0, side - 18.0, h - 256.0, PANEL);
        let p = model.parameters();
        let s = model.snapshot();
        let x = 34.0;
        label("INITIAL CONDITIONS", x, 119.0, 12.0, MUTED);
        label(model.preset.name(), x, 146.0, 17.0, INK);
        label(
            &format!(
                "{:.0} M_sun    /    {:.3} R_sun",
                p.mass_kg() / SOLAR_MASS,
                p.initial_radius_m() / SOLAR_RADIUS
            ),
            x,
            171.0,
            15.0,
            AMBER,
        );
        let status = if model.finished() {
            "BLACK HOLE / COLLAPSE COMPLETE"
        } else if s.compactness >= 1.0 - 1e-12 {
            "SURFACE INSIDE HORIZON"
        } else if s.event_horizon_m.is_some() {
            "INTERIOR HORIZON GROWING"
        } else if model.paused {
            if model.progress() == 0.0 {
                "PAUSED / READY TO RELEASE"
            } else {
                "PAUSED / FREE-FALL TRAJECTORY"
            }
        } else {
            "PRESSURELESS FREE FALL"
        };
        draw_rectangle(
            x,
            191.0,
            side - 50.0,
            27.0,
            Color::new(0.06, 0.17, 0.18, 1.0),
        );
        label(status, x + 9.0, 210.0, 13.0, TEAL);
        readout("SURFACE AREAL RADIUS", &length(s.radius_m), x, 250.0, AMBER);
        readout(
            "SCHWARZSCHILD RADIUS / FIXED",
            &length(p.schwarzschild_radius_m()),
            x,
            308.0,
            TEAL,
        );
        readout(
            "COMPACTNESS / Rs : R",
            &format!("{:.6}", s.compactness),
            x,
            366.0,
            INK,
        );
        readout(
            "COMOVING PROPER TIME",
            &format!("{:.9} s", s.proper_time_s),
            x,
            424.0,
            INK,
        );
        readout(
            "TIME REMAINING TO SINGULARITY",
            &duration(s.remaining_s),
            x,
            482.0,
            TEAL,
        );
        if h > 730.0 {
            readout(
                "UNIFORM DUST DENSITY",
                &format!("{:.4e} kg/m3", s.density_kg_m3),
                x,
                540.0,
                INK,
            );
        }
        if h > 805.0 {
            let shift = s
                .radial_photon_shift
                .map(|g| format!("{g:.5} E_emit"))
                .unwrap_or_else(|| "NO ESCAPING SURFACE LIGHT".into());
            label("OUTWARD RADIAL PHOTON / E_INFINITY", x, 594.0, 11.0, MUTED);
            label(&shift, x, 615.0, 15.0, AMBER);
        }
        if h > 850.0 {
            label(
                &format!(
                    "Locally trapped mass: {:.2}%",
                    s.trapped_mass_fraction * 100.0
                ),
                x,
                646.0,
                14.0,
                MUTED,
            );
        }
        // Scene annotations stay in screen coordinates; physical geometry is linear.
        let scene_left = side + 24.0;
        label(
            if self.cutaway {
                "INTERIOR SHELLS / CAUSAL DIAGRAM"
            } else if s.compactness >= 1.0 {
                "3D BLACK HOLE / ORBITABLE DISK"
            } else {
                "3D AREAL-RADIUS DIAGRAM"
            },
            scene_left,
            111.0,
            12.0,
            MUTED,
        );
        label(
            if self.follow {
                "CAMERA: FOLLOWING PHYSICAL SCALE [Z]"
            } else {
                "CAMERA: FIXED INITIAL SCALE [Z]"
            },
            scene_left,
            133.0,
            11.0,
            TEAL,
        );
        label(
            &format!(
                "Field scale: {}   |   R/R0 = {:.3e}",
                length(scene_scale(model, self.follow)),
                s.scale
            ),
            scene_left,
            h - 181.0,
            13.0,
            INK,
        );
        label(
            if s.compactness > 1.0 && !self.cutaway {
                "3D geometry / illustrative disk 3-10 Rs. Mode 5: calculated light bending."
            } else {
                "Amber: matter    Teal: event horizon    Blue: Rs reference"
            },
            scene_left,
            h - 160.0,
            12.0,
            MUTED,
        );
        let plot = if w < 1250.0 {
            Rect::new(w - 218.0, 150.0, 190.0, 130.0)
        } else {
            Rect::new(w - 287.0, 160.0, 258.0, 174.0)
        };
        self.chart(model, plot);
        // Persistent, explicit scientific scope, including before first play.
        draw_rectangle(
            18.0,
            h - 137.0,
            w - 36.0,
            36.0,
            Color::new(0.15, 0.105, 0.060, 1.0),
        );
        label(
            if model.preset == Preset::Sun {
                "HYPOTHETICAL SUN: all support removed. The real Sun becomes a white dwarf; it cannot naturally form a black hole."
            } else {
                "IDEALIZED DUST: no pressure, fusion, rotation, supernova, or radiation transport. Not a realistic stellar-evolution calculation."
            },
            30.0,
            h - 114.0,
            13.0,
            AMBER,
        );
        self.timeline(model);
        label(
            "Space: play/pause   R: reset   P: preset   T: clock   +/-: speed   J/K: step   B: horizon   H: interior   E: CSV",
            26.0,
            h - 28.0,
            13.0,
            INK,
        );
        label(
            "Drag: orbit   Wheel: zoom   C: camera   1/4: star collapse   2: shells   3: particles   5: ray tracer   6: compact demo   Esc: close",
            26.0,
            h - 9.0,
            12.0,
            MUTED,
        );
        if let Some((message, at)) = &self.message
            && get_time() - at < 6.0
        {
            draw_rectangle(side + 18.0, 146.0, w - side - 36.0, 28.0, PANEL);
            label(message, side + 26.0, 165.0, 13.0, TEAL);
        }
    }

    fn scene(&self, model: &StellarCollapse) {
        let s = model.snapshot();
        let p = model.parameters();
        let scale = scene_scale(model, self.follow);
        let radius = (s.radius_m / scale) as f32;
        let rs = (p.schwarzschild_radius_m() / scale) as f32;
        let side = sidebar_width();
        let available = screen_width() - side;
        let view_height = (screen_height() - 310.0).max(100.0);
        let dpi = screen_dpi_scale();
        // OpenGL viewports use physical pixels, with their origin at the bottom.
        // Macroquad's drawing coordinates use logical pixels on Retina displays.
        let viewport = (
            (side * dpi) as i32,
            (195.0 * dpi) as i32,
            (available * dpi) as i32,
            (view_height * dpi) as i32,
        );
        set_camera(&Camera3D {
            position: self.camera.camera_position(),
            target: Vec3::ZERO,
            up: Vec3::Y,
            aspect: Some(available / view_height),
            viewport: Some(viewport),
            ..Default::default()
        });
        // Far procedural stars give camera motion depth, with no assets required.
        for i in 0..100 {
            let y = 1.0 - 2.0 * (i as f32 + 0.5) / 100.0;
            let angle = i as f32 * 2.399_963_1;
            let ring = (1.0 - y * y).sqrt();
            draw_cube(
                vec3(
                    22.0 * ring * angle.cos(),
                    22.0 * y,
                    22.0 * ring * angle.sin(),
                ),
                vec3(0.035, 0.035, 0.035),
                None,
                Color::new(0.4, 0.53, 0.7, 0.55),
            );
        }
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
            draw_sphere_ex(
                Vec3::ZERO,
                radius,
                self.texture.as_ref(),
                surface_color(s.radial_photon_shift.unwrap_or(0.0)),
                DrawSphereParams {
                    rings: 48,
                    slices: 96,
                    ..Default::default()
                },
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
            if !self.cutaway && s.compactness >= 1.0 - 1e-12 {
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
        set_default_camera();
    }

    fn timeline(&self, model: &StellarCollapse) {
        let r = timeline_rect();
        label(
            &format!(
                "{}   |   {:.3}x   |   {:.1}%",
                if model.paused { "PAUSED" } else { "PLAYING" },
                model.speed,
                model.progress() * 100.0
            ),
            r.x,
            r.y - 9.0,
            12.0,
            TEAL,
        );
        label(
            match model.clock {
                Clock::LogRadius => "LOG RADIUS / NONUNIFORM PHYSICAL CLOCK",
                Clock::ProperTime => "UNIFORM COMOVING PROPER TIME",
            },
            r.x + r.w - 340.0,
            r.y - 9.0,
            12.0,
            MUTED,
        );
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.12, 0.16, 0.21, 1.0));
        draw_rectangle(r.x, r.y, r.w * model.progress() as f32, r.h, TEAL);
        let p = model.parameters();
        let horizon = p.progress_at_scale(p.initial_compactness(), model.clock) as f32;
        let birth = p
            .event_horizon_birth()
            .map(|s| p.progress_at_scale(s.scale, model.clock))
            .unwrap_or(0.0) as f32;
        for progress in [birth, horizon] {
            draw_line(
                r.x + r.w * progress,
                r.y - 3.0,
                r.x + r.w * progress,
                r.y + r.h + 3.0,
                1.0,
                AMBER,
            );
        }
        draw_circle(
            r.x + r.w * model.progress() as f32,
            r.y + r.h / 2.0,
            5.0,
            INK,
        );
    }

    fn chart(&self, model: &StellarCollapse, r: Rect) {
        draw_rectangle(r.x, r.y, r.w, r.h, PANEL);
        label(
            "SURFACE / LOG10(R / Rs)",
            r.x + 12.0,
            r.y + 22.0,
            12.0,
            MUTED,
        );
        let p = model.parameters();
        let max = (1.0 / p.initial_compactness()).log10();
        let point = |progress: f64, ratio: f64| {
            vec2(
                r.x + 14.0 + progress as f32 * (r.w - 28.0),
                r.y + 36.0 + ((max - ratio.log10()) / (max + 1.0)) as f32 * (r.h - 54.0),
            )
        };
        let a = point(0.0, 1.0);
        let b = point(1.0, 1.0);
        draw_line(a.x, a.y, b.x, b.y, 1.0, TEAL);
        label("Rs", a.x + 2.0, a.y - 5.0, 11.0, TEAL);
        for i in 0..100 {
            let q0 = i as f64 / 100.0;
            let q1 = (i + 1) as f64 / 100.0;
            let s0 = p.sample(q0, model.clock).unwrap();
            let s1 = p.sample(q1, model.clock).unwrap();
            let a = point(q0, 1.0 / s0.compactness);
            let b = point(q1, 1.0 / s1.compactness);
            draw_line(
                a.x,
                a.y,
                b.x,
                b.y,
                1.5,
                if q1 <= model.progress() { AMBER } else { MUTED },
            );
        }
        let dot = point(model.progress(), 1.0 / model.snapshot().compactness);
        draw_circle(dot.x, dot.y, 4.0, AMBER);
        label(
            "presentation progress",
            r.x + 65.0,
            r.y + r.h - 6.0,
            11.0,
            MUTED,
        );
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
fn sidebar_width() -> f32 {
    (screen_width() * 0.285).clamp(325.0, 390.0)
}
fn timeline_rect() -> Rect {
    Rect::new(28.0, screen_height() - 74.0, screen_width() - 56.0, 8.0)
}
fn label(text: &str, x: f32, y: f32, size: f32, color: Color) {
    draw_text(text, x, y, size, color);
}
fn readout(title: &str, value: &str, x: f32, y: f32, color: Color) {
    label(title, x, y, 11.0, MUTED);
    label(value, x, y + 27.0, 25.0, color);
}
fn length(meters: f64) -> String {
    if meters >= 1e9 {
        format!("{:.3} million km", meters / 1e9)
    } else if meters >= 1000.0 {
        format!("{:.3} km", meters / 1000.0)
    } else {
        format!("{meters:.3} m")
    }
}
fn duration(seconds: f64) -> String {
    if seconds >= 1.0 {
        format!("{seconds:.9} s")
    } else if seconds >= 1e-3 {
        format!("{:.6} ms", seconds * 1e3)
    } else if seconds >= 1e-6 {
        format!("{:.6} us", seconds * 1e6)
    } else {
        format!("{:.6} ns", seconds * 1e9)
    }
}
fn chrono_free_stamp() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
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

fn export_directory() -> std::io::Result<std::path::PathBuf> {
    let cwd = std::env::current_dir()?;
    if cwd.join("Cargo.toml").is_file() {
        return Ok(cwd.join("output"));
    }
    // Finder-launched applications often start at /, which is read-only.
    if let Some(home) = std::env::var_os("HOME") {
        return Ok(std::path::PathBuf::from(home).join("Documents/Stellar Collapse"));
    }
    Ok(cwd.join("output"))
}
