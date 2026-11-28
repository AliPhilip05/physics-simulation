use macroquad::prelude::*;

use crate::blackhole::{DISK_INNER_RADIUS, DISK_OUTER_RADIUS, EVENT_HORIZON_RADIUS};
use crate::relativity::{
    FREE_FALL_TIME, INITIAL_COMPACTNESS, MIN_DISPLAY_SCALE, RelativisticCollapse,
};

const MIN_CAMERA_DISTANCE: f32 = 2.2;
const MAX_CAMERA_DISTANCE: f32 = 14.0;
const ORBIT_SENSITIVITY: f32 = 0.008;
const KEYBOARD_ORBIT_SPEED: f32 = 1.6;
const POST_HORIZON_VISUAL_SECONDS: f32 = 2.4;
const STAR_TEXTURE_WIDTH: u16 = 384;
const STAR_TEXTURE_HEIGHT: u16 = 192;

#[derive(Debug, Clone, Copy)]
pub(crate) struct OrbitCamera {
    yaw: f32,
    elevation: f32,
    distance: f32,
    previous_pointer: Option<Vec2>,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            yaw: 0.72,
            elevation: 0.34,
            distance: 5.7,
            previous_pointer: None,
        }
    }
}

impl OrbitCamera {
    pub(crate) fn reset(&mut self) {
        *self = Self::default();
    }

    pub(crate) fn update(&mut self, dt: f32) {
        let pointer = vec2(mouse_position().0, mouse_position().1);
        if is_mouse_button_down(MouseButton::Left) {
            if let Some(previous) = self.previous_pointer {
                let delta = pointer - previous;
                self.yaw =
                    (self.yaw - delta.x * ORBIT_SENSITIVITY).rem_euclid(std::f32::consts::TAU);
                self.elevation = (self.elevation + delta.y * ORBIT_SENSITIVITY).clamp(-1.52, 1.52);
            }
            self.previous_pointer = Some(pointer);
        } else {
            self.previous_pointer = None;
        }

        let horizontal = axis(
            is_key_down(KeyCode::Right) || is_key_down(KeyCode::D),
            is_key_down(KeyCode::Left) || is_key_down(KeyCode::A),
        );
        let vertical = axis(
            is_key_down(KeyCode::Up) || is_key_down(KeyCode::W),
            is_key_down(KeyCode::Down) || is_key_down(KeyCode::S),
        );
        self.yaw =
            (self.yaw + horizontal * KEYBOARD_ORBIT_SPEED * dt).rem_euclid(std::f32::consts::TAU);
        self.elevation = (self.elevation + vertical * KEYBOARD_ORBIT_SPEED * dt).clamp(-1.52, 1.52);

        let (_, wheel_y) = mouse_wheel();
        self.distance = (self.distance * (-wheel_y * 0.12).exp())
            .clamp(MIN_CAMERA_DISTANCE, MAX_CAMERA_DISTANCE);
    }

    pub(crate) fn camera_position(self) -> Vec3 {
        let horizontal_distance = self.distance * self.elevation.cos();
        vec3(
            horizontal_distance * self.yaw.sin(),
            self.distance * self.elevation.sin(),
            horizontal_distance * self.yaw.cos(),
        )
    }
}

fn axis(positive: bool, negative: bool) -> f32 {
    if positive == negative {
        0.0
    } else if positive {
        1.0
    } else {
        -1.0
    }
}

#[derive(Default)]
pub struct RelativisticView {
    camera: OrbitCamera,
    star_texture: Option<Texture2D>,
    post_horizon_elapsed: f32,
    disk_rotation: f32,
}

impl RelativisticView {
    pub fn update_controls(&mut self, collapse: &RelativisticCollapse) {
        if is_key_pressed(KeyCode::C) {
            self.camera.reset();
        }
        let frame_dt = get_frame_time().min(0.05);
        self.camera.update(frame_dt);
        if collapse.horizon_crossed() {
            self.post_horizon_elapsed =
                (self.post_horizon_elapsed + frame_dt).min(POST_HORIZON_VISUAL_SECONDS);
            self.disk_rotation =
                (self.disk_rotation + frame_dt * 0.8).rem_euclid(std::f32::consts::TAU);
        }
    }

    pub fn reset_scene(&mut self) {
        self.camera.reset();
        self.post_horizon_elapsed = 0.0;
        self.disk_rotation = 0.0;
    }

    fn ensure_star_texture(&mut self) {
        if self.star_texture.is_none() {
            self.star_texture = Some(make_star_texture());
        }
    }

    pub fn draw(&mut self, collapse: &RelativisticCollapse, steps_this_frame: u32) {
        self.ensure_star_texture();
        clear_background(Color::from_rgba(4, 7, 18, 255));
        let transition = smoothstep(self.post_horizon_elapsed / POST_HORIZON_VISUAL_SECONDS);
        draw_3d_collapse_scene(
            collapse,
            self.camera,
            self.star_texture.as_ref(),
            transition,
            self.disk_rotation,
        );
        let height = screen_height();

        let status = if collapse.horizon_crossed() && transition >= 1.0 {
            "3D BLACK HOLE FORMED | DISK VISIBLE"
        } else if collapse.horizon_crossed() {
            "HORIZON CROSSED | STAR TRANSFORMING"
        } else if let Some(reason) = collapse.status {
            reason
        } else if collapse.paused {
            "PAUSED"
        } else {
            "COLLAPSING"
        };
        draw_rectangle(16.0, 14.0, 530.0, 326.0, Color::from_rgba(7, 12, 25, 226));
        draw_text("OPPENHEIMER–SNYDER DUST COLLAPSE", 29.0, 42.0, 22.0, WHITE);
        draw_text(status, 29.0, 72.0, 17.0, SKYBLUE);
        draw_text(
            format!("SURFACE R / R0: {:.4}", collapse.surface_radius_ratio()),
            29.0,
            108.0,
            18.0,
            GOLD,
        );
        draw_text(
            format!(
                "SCHWARZSCHILD Rs / R0: {:.3}",
                collapse.schwarzschild_radius_ratio()
            ),
            29.0,
            133.0,
            18.0,
            SKYBLUE,
        );
        draw_text(
            format!(
                "SURFACE COMPACTNESS 2GM/(Rc²): {:.3}",
                collapse.compactness()
            ),
            29.0,
            158.0,
            17.0,
            GOLD,
        );
        draw_text(
            format!("COMOVING PROPER TIME t/t0: {:.3}", collapse.elapsed),
            29.0,
            183.0,
            17.0,
            WHITE,
        );
        draw_text(
            format!(
                "SURFACE HORIZON-CROSSING TIME: {:.3} t0",
                RelativisticCollapse::horizon_crossing_time()
            ),
            29.0,
            208.0,
            15.0,
            WHITE,
        );
        draw_text(
            format!("ACCEPTED UPDATES THIS FRAME: {steps_this_frame}"),
            29.0,
            233.0,
            15.0,
            GRAY,
        );
        draw_text(
            format!(
                "CAMERA AZ / ELEV / DIST: {:.0}° / {:.0}° / {:.1}",
                self.camera.yaw.to_degrees(),
                self.camera.elevation.to_degrees(),
                self.camera.distance
            ),
            29.0,
            258.0,
            14.0,
            SKYBLUE,
        );
        draw_text(
            "Textured 3D dust star | analytic collapse | illustrative BH disk",
            29.0,
            282.0,
            14.0,
            GRAY,
        );
        draw_text(
            format!("Display stops at R/R0 = {MIN_DISPLAY_SCALE:.2}, before singularity"),
            29.0,
            306.0,
            14.0,
            GRAY,
        );

        draw_surface_history(collapse);
        draw_text(
            "Drag: orbit | Wheel: zoom | A/D or ←/→: orbit | W/S or ↑/↓: tilt | C: camera | Space: pause | R: reset",
            22.0,
            height - 20.0,
            15.0,
            WHITE,
        );
        draw_text(
            "4: replay collapse | 5: ray-traced BH image | 2: shells | 3: particles | Esc: close",
            22.0,
            height - 42.0,
            14.0,
            GRAY,
        );
    }
}

fn draw_3d_collapse_scene(
    collapse: &RelativisticCollapse,
    orbit: OrbitCamera,
    star_texture: Option<&Texture2D>,
    transformation: f32,
    disk_rotation: f32,
) {
    let surface_radius = (1.35 * collapse.surface_radius_ratio()) as f32;
    let horizon_radius = (1.35 * INITIAL_COMPACTNESS) as f32;
    set_camera(&Camera3D {
        position: orbit.camera_position(),
        target: vec3(0.0, 0.0, 0.0),
        up: vec3(0.0, 1.0, 0.0),
        ..Default::default()
    });

    draw_starfield_3d();
    draw_grid(
        18,
        0.5,
        Color::from_rgba(21, 32, 51, 110),
        Color::from_rgba(31, 43, 64, 150),
    );
    if collapse.horizon_crossed() {
        let disk_inner = horizon_radius * (DISK_INNER_RADIUS / EVENT_HORIZON_RADIUS) as f32;
        let disk_outer = horizon_radius * (DISK_OUTER_RADIUS / EVENT_HORIZON_RADIUS) as f32;
        draw_accretion_disk(
            horizon_radius,
            disk_inner,
            disk_outer,
            transformation,
            disk_rotation,
        );
        draw_sphere(
            vec3(0.0, 0.0, 0.0),
            horizon_radius,
            None,
            Color::from_rgba(0, 0, 5, 255),
        );
        if transformation < 1.0 {
            let star_alpha = 1.0 - smoothstep(transformation);
            draw_textured_star(
                horizon_radius * 1.01,
                Color::new(1.0, 0.92, 0.76, star_alpha),
                star_texture,
            );
        }
        draw_wire_sphere(
            vec3(0.0, 0.0, 0.0),
            horizon_radius * 1.5,
            16,
            12,
            Color::new(0.18, 0.62, 1.0, 0.25 + transformation * 0.65),
        );
    } else {
        let temperature = (1.0 - collapse.surface_radius_ratio() as f32).clamp(0.0, 1.0);
        for layer in (1..=5).rev() {
            let glow_radius = surface_radius * (1.0 + layer as f32 * 0.035);
            draw_sphere(
                vec3(0.0, 0.0, 0.0),
                glow_radius,
                None,
                Color::new(1.0, 0.2 + temperature * 0.24, 0.02, 0.025),
            );
        }
        let color = Color::new(1.0, 0.72 - temperature * 0.18, 0.78, 1.0);
        draw_textured_star(surface_radius, color, star_texture);
        draw_wire_sphere(
            vec3(0.0, 0.0, 0.0),
            surface_radius * 1.003,
            18,
            14,
            Color::from_rgba(255, 220, 147, 105),
        );
        draw_wire_sphere(
            vec3(0.0, 0.0, 0.0),
            horizon_radius,
            14,
            10,
            Color::from_rgba(111, 205, 255, 210),
        );
    }
    set_default_camera();
}

fn draw_textured_star(radius: f32, color: Color, texture: Option<&Texture2D>) {
    if let Some(texture) = texture {
        draw_sphere_ex(
            Vec3::ZERO,
            radius,
            Some(texture),
            color,
            DrawSphereParams {
                rings: 48,
                slices: 96,
                ..Default::default()
            },
        );
    } else {
        draw_sphere(Vec3::ZERO, radius, None, color);
    }
}

pub(crate) fn make_star_texture() -> Texture2D {
    let width = usize::from(STAR_TEXTURE_WIDTH);
    let height = usize::from(STAR_TEXTURE_HEIGHT);
    let mut pixels = vec![0_u8; width * height * 4];
    for y in 0..height {
        let v = y as f32 / height as f32;
        for x in 0..width {
            let u = x as f32 / width as f32;
            let granulation = value_noise(u, v, 24, 12) * 0.52
                + value_noise(u, v, 48, 24) * 0.30
                + value_noise(u, v, 96, 48) * 0.18;
            let latitude = (std::f32::consts::PI * (v - 0.5)).cos();
            let mut brightness = (0.78 + granulation * 0.32 + latitude * 0.08).clamp(0.28, 1.0);
            for &(spot_u, spot_v, spot_radius) in &[
                (0.18_f32, 0.34_f32, 0.025_f32),
                (0.43, 0.68, 0.018),
                (0.72, 0.47, 0.030),
                (0.91, 0.24, 0.016),
            ] {
                let du = (u - spot_u).abs().min(1.0 - (u - spot_u).abs());
                let dv = v - spot_v;
                let spot_distance = (du * du + dv * dv).sqrt();
                if spot_distance < spot_radius {
                    brightness *= 0.48 + 0.42 * (spot_distance / spot_radius);
                }
            }
            let offset = 4 * (y * width + x);
            pixels[offset] = 255;
            pixels[offset + 1] = (118.0 + 94.0 * brightness) as u8;
            pixels[offset + 2] = (15.0 + 52.0 * brightness) as u8;
            pixels[offset + 3] = 255;
        }
    }
    let texture = Texture2D::from_rgba8(STAR_TEXTURE_WIDTH, STAR_TEXTURE_HEIGHT, &pixels);
    texture.set_filter(FilterMode::Linear);
    texture
}

fn value_noise(u: f32, v: f32, cells_x: i32, cells_y: i32) -> f32 {
    let scaled_x = u * cells_x as f32;
    let scaled_y = v * cells_y as f32;
    let x0 = scaled_x.floor() as i32;
    let y0 = scaled_y.floor() as i32;
    let x1 = (x0 + 1) % cells_x;
    let y1 = (y0 + 1).min(cells_y);
    let fade = |value: f32| value * value * (3.0 - 2.0 * value);
    let tx = fade(scaled_x.fract());
    let ty = fade(scaled_y.fract());
    let bottom = interpolate(noise_hash(x0, y0), noise_hash(x1, y0), tx);
    let top = interpolate(noise_hash(x0, y1), noise_hash(x1, y1), tx);
    interpolate(bottom, top, ty)
}

fn interpolate(start: f32, end: f32, amount: f32) -> f32 {
    start + (end - start) * amount
}

fn noise_hash(x: i32, y: i32) -> f32 {
    let mut value = (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    let normalized = (value ^ (value >> 16)) as f32 / u32::MAX as f32;
    2.0 * normalized - 1.0
}

pub(crate) fn draw_accretion_disk(
    horizon_radius: f32,
    inner_radius: f32,
    outer_radius: f32,
    progress: f32,
    rotation: f32,
) {
    let opacity = smoothstep(progress);
    if opacity <= 0.0 {
        return;
    }
    const RADIAL_STEPS: usize = 32;
    const ANGULAR_STEPS: usize = 128;
    let row_width = ANGULAR_STEPS + 1;
    let mut vertices = Vec::with_capacity((RADIAL_STEPS + 1) * row_width);
    let mut indices = Vec::with_capacity(RADIAL_STEPS * ANGULAR_STEPS * 6);

    for radial in 0..=RADIAL_STEPS {
        let fraction = radial as f32 / RADIAL_STEPS as f32;
        let radius = inner_radius + (outer_radius - inner_radius) * fraction;
        for angular in 0..=ANGULAR_STEPS {
            let angle = angular as f32 / ANGULAR_STEPS as f32 * std::f32::consts::TAU;
            let moving_angle = angle + rotation;
            let hot_side = (0.5 + 0.5 * (angle - rotation * 1.7).cos()).clamp(0.0, 1.0);
            // Procedural radial bands and sheared filaments are illustrative
            // emission texture, not a hydrodynamic or Doppler calculation.
            let heat = (1.0 - fraction).powf(0.45);
            let filaments = 0.75 + 0.25 * (18.0 * angle + 42.0 * fraction - 2.0 * rotation).sin();
            let bands = 0.83 + 0.17 * (48.0 * fraction + 3.0 * angle - rotation).sin();
            let emissivity = heat * (0.60 + 0.40 * hot_side) * filaments * bands;
            let ripple = 0.012 * horizon_radius * (3.0 * angle - rotation * 2.0).sin();
            let color = Color::new(
                1.0,
                0.12 + 0.72 * heat + 0.14 * hot_side,
                0.015 + 0.48 * heat.powi(3) + 0.12 * hot_side,
                opacity * emissivity,
            );
            let position = vec3(
                radius * moving_angle.cos(),
                ripple,
                radius * moving_angle.sin(),
            );
            vertices.push(Vertex::new2(
                position,
                vec2(angular as f32 / ANGULAR_STEPS as f32, fraction),
                color,
            ));
        }
    }

    for radial in 0..RADIAL_STEPS {
        for angular in 0..ANGULAR_STEPS {
            let lower_left = (radial * row_width + angular) as u16;
            let lower_right = lower_left + 1;
            let upper_left = lower_left + row_width as u16;
            let upper_right = upper_left + 1;
            indices.extend_from_slice(&[
                lower_left,
                upper_left,
                lower_right,
                lower_right,
                upper_left,
                upper_right,
            ]);
        }
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

fn smoothstep(value: f32) -> f32 {
    let value = value.clamp(0.0, 1.0);
    value * value * (3.0 - 2.0 * value)
}

pub(crate) fn draw_wire_sphere(
    center: Vec3,
    radius: f32,
    longitude_count: usize,
    latitude_count: usize,
    color: Color,
) {
    let segments = 48;
    for latitude_index in 1..latitude_count {
        let latitude = -std::f32::consts::FRAC_PI_2
            + std::f32::consts::PI * latitude_index as f32 / latitude_count as f32;
        for segment in 0..segments {
            let phi0 = std::f32::consts::TAU * segment as f32 / segments as f32;
            let phi1 = std::f32::consts::TAU * (segment + 1) as f32 / segments as f32;
            draw_line_3d(
                sphere_point(center, radius, latitude, phi0),
                sphere_point(center, radius, latitude, phi1),
                color,
            );
        }
    }
    for longitude in 0..longitude_count {
        let phi = std::f32::consts::TAU * longitude as f32 / longitude_count as f32;
        for segment in 0..segments {
            let lat0 = -std::f32::consts::FRAC_PI_2
                + std::f32::consts::PI * segment as f32 / segments as f32;
            let lat1 = -std::f32::consts::FRAC_PI_2
                + std::f32::consts::PI * (segment + 1) as f32 / segments as f32;
            draw_line_3d(
                sphere_point(center, radius, lat0, phi),
                sphere_point(center, radius, lat1, phi),
                color,
            );
        }
    }
}

fn sphere_point(center: Vec3, radius: f32, latitude: f32, longitude: f32) -> Vec3 {
    let horizontal = radius * latitude.cos();
    vec3(
        center.x + horizontal * longitude.cos(),
        center.y + radius * latitude.sin(),
        center.z + horizontal * longitude.sin(),
    )
}

fn draw_starfield_3d() {
    let count = 128;
    let shell_radius = 24.0;
    let golden_angle = 2.399_963_1_f32;
    for index in 0..count {
        let y_direction = 1.0 - 2.0 * (index as f32 + 0.5) / count as f32;
        let ring_radius = (1.0 - y_direction * y_direction).sqrt();
        let angle = index as f32 * golden_angle;
        let x = shell_radius * ring_radius * angle.cos();
        let y = shell_radius * y_direction;
        let z = shell_radius * ring_radius * angle.sin();
        let brightness = 0.35 + (index % 4) as f32 * 0.12;
        draw_sphere(
            vec3(x, y, z),
            0.035 + (index % 3) as f32 * 0.009,
            None,
            Color::new(0.52, 0.72, 1.0, brightness),
        );
    }
}

fn draw_surface_history(collapse: &RelativisticCollapse) {
    let x = screen_width() * 0.61;
    let y = screen_height() * 0.20;
    let width = screen_width() * 0.34;
    let height = screen_height() * 0.57;
    let plot_x = x + 35.0;
    let plot_y = y + 24.0;
    let plot_w = width - 48.0;
    let plot_h = height - 48.0;
    let project = |time: f64, radius: f64| {
        (
            plot_x + (time / FREE_FALL_TIME) as f32 * plot_w,
            plot_y + (1.0 - radius) as f32 * plot_h,
        )
    };

    draw_text("SURFACE RADIUS AND HORIZON", x, y - 10.0, 16.0, WHITE);
    for tick in 0..=4 {
        let radius = tick as f64 * 0.25;
        let (_, tick_y) = project(0.0, radius);
        draw_line(
            x + 35.0,
            tick_y,
            x + width,
            tick_y,
            1.0,
            Color::from_rgba(63, 76, 98, 140),
        );
        draw_text(format!("{radius:.2}"), x, tick_y + 4.0, 12.0, GRAY);
    }
    draw_line(plot_x, plot_y, plot_x, plot_y + plot_h, 1.5, GRAY);
    draw_line(
        plot_x,
        plot_y + plot_h,
        plot_x + plot_w,
        plot_y + plot_h,
        1.5,
        GRAY,
    );
    let (_, horizon_y) = project(0.0, INITIAL_COMPACTNESS);
    draw_line(plot_x, horizon_y, plot_x + plot_w, horizon_y, 1.5, SKYBLUE);

    let mut previous = None;
    for point in collapse.trajectory() {
        let projected = project(point.time, point.radius);
        if let Some((previous_x, previous_y)) = previous {
            draw_line(previous_x, previous_y, projected.0, projected.1, 2.5, GOLD);
        }
        previous = Some(projected);
    }
    draw_text("surface", plot_x + 8.0, plot_y + 18.0, 13.0, GOLD);
    draw_text("Rs", plot_x + 72.0, horizon_y - 4.0, 13.0, SKYBLUE);
    draw_text(
        "comoving proper time / t0",
        plot_x + 48.0,
        plot_y + plot_h + 22.0,
        13.0,
        GRAY,
    );
}
