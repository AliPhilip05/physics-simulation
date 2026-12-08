use crate::nbody::{
    PARTICLE_STUDY_TIME, PLUMMER_SOFTENING, ParticleCloud, ParticleCountResult, TimestepResult,
    VALIDATION_TIME,
};
use crate::{
    presentation::{self as ui, BLUE, Canvas, DARK, INK, Layout, MUTED, ORANGE},
    typography::{draw_text as text, heading},
};
use macroquad::prelude::*;

pub fn draw(
    cloud: &ParticleCloud,
    updates: u32,
    convergence: &[TimestepResult; 3],
    comparison: &[ParticleCountResult; 4],
) {
    board(cloud, updates, convergence, comparison, &Canvas::screen());
    if is_key_pressed(KeyCode::F12) {
        let metadata = format!(
            "model=Newtonian equal-mass softened N-body\nunits=G=M=R0=1\nsolver=velocity Verlet; Plummer softening\nN={}\nsoftening_R0={PLUMMER_SOFTENING}\ntime_t0={:.16e}\nrms_radius_R0={:.16e}\nenergy_error={:.16e}\noblate={}\nrotating={}\n",
            cloud.particle_count(),
            cloud.elapsed,
            cloud.rms_radius(),
            cloud.absolute_energy_error(),
            cloud.is_oblate(),
            cloud.is_rotating()
        );
        ui::announce_export(ui::export("nbody", &metadata, |c| {
            board(cloud, updates, convergence, comparison, c)
        }));
    }
}
fn board(
    cloud: &ParticleCloud,
    updates: u32,
    convergence: &[TimestepResult; 3],
    comparison: &[ParticleCountResult; 4],
    canvas: &Canvas,
) {
    ui::header(
        canvas,
        "Collisionless gravitational collapse",
        "Three-dimensional N-body experiment · softened pair gravity · normalized units",
        2,
    );
    let l = Layout::new(canvas.width, canvas.height);
    ui::rows(
        l.sidebar,
        "Particle state",
        &[
            (
                "Status",
                cloud
                    .status
                    .unwrap_or(if cloud.paused { "Paused" } else { "Running" })
                    .into(),
            ),
            ("Particles N", cloud.particle_count().to_string()),
            ("Time t / t₀", format!("{:.4}", cloud.elapsed)),
            ("RMS radius / R₀", format!("{:.5}", cloud.rms_radius())),
            (
                "Shape / spin",
                format!(
                    "{} / {}",
                    if cloud.is_oblate() {
                        "Oblate"
                    } else {
                        "Spherical"
                    },
                    if cloud.is_rotating() { "On" } else { "Off" }
                ),
            ),
            (
                "Minor / major principal extent",
                format!("{:.5}", cloud.minor_to_major_axis_ratio()),
            ),
            (
                "Absolute total-energy drift",
                format!("{:.3e}", cloud.absolute_energy_error()),
            ),
            (
                "Center-of-mass offset / R₀",
                format!("{:.3e}", cloud.center_of_mass_offset()),
            ),
            (
                "Total momentum magnitude",
                format!("{:.3e}", cloud.total_momentum_magnitude()),
            ),
            (
                "Total angular momentum",
                format!("{:.3e}", cloud.total_angular_momentum_magnitude()),
            ),
            ("Accepted updates this frame", updates.to_string()),
        ],
    );
    let r = l.scene;
    draw_rectangle(r.x, r.y, r.w, r.h, DARK);
    let distance = (cloud.outer_radius() * 3.5).clamp(0.75, 8.0) as f32;
    set_camera(&Camera3D {
        position: vec3(0.60 * distance, 0.47 * distance, 0.68 * distance),
        target: Vec3::ZERO,
        up: Vec3::Y,
        aspect: Some(r.w / r.h),
        viewport: Some(canvas.viewport(r)),
        render_target: canvas.target.clone(),
        ..Default::default()
    });
    draw_grid(
        8,
        0.25,
        Color::new(0.12, 0.17, 0.23, 1.0),
        Color::new(0.18, 0.23, 0.29, 1.0),
    );
    let radius = (cloud.outer_radius() * 0.025).clamp(0.003, 0.025) as f32;
    for particle in cloud.particles() {
        let p = particle.position();
        draw_sphere_ex(
            vec3(p[0] as f32, p[1] as f32, p[2] as f32),
            radius,
            None,
            Color::new(1.0, 0.68, 0.31, 1.0),
            DrawSphereParams {
                rings: 12,
                slices: 16,
                ..Default::default()
            },
        );
    }
    canvas.activate();
    heading(
        "a  Spatial particle distribution",
        r.x + 17.0,
        r.y + 27.0,
        18.0,
        WHITE,
    );
    text(
        "Equal masses · true 3D positions · adaptive view scale",
        r.x + 17.0,
        r.y + 49.0,
        14.0,
        LIGHTGRAY,
    );
    text(
        format!("Plummer softening ε = {PLUMMER_SOFTENING:.3} R₀"),
        r.x + 17.0,
        r.y + r.h - 16.0,
        13.0,
        WHITE,
    );
    let history = cloud.diagnostic_history();
    let start = history.front().map_or(0.0, |s| s.time);
    let end = history.back().map_or(0.2, |s| s.time).max(start + 0.2);
    let ymax = history.iter().map(|s| s.rms_radius).fold(1.0_f64, f64::max) * 1.05;
    let a = ui::axes(
        l.plot_a,
        "b  Radius and principal shape",
        "Model time t / t₀",
        "",
        (start, end),
        (0.0, ymax),
    );
    crate::typography::vertical(
        "Value (dimensionless)",
        l.plot_a.x + 16.0,
        a.y + a.h / 2.0,
        12.0,
        INK,
    );
    // R0 is the fixed initial outer radius; never renormalize a rolling window
    // to its first sample, which would change the meaning of the ordinate.
    for (before, after) in history.iter().zip(history.iter().skip(1)) {
        for shape in [false, true] {
            let value = |s: &crate::nbody::DiagnosticSample| {
                if shape {
                    s.minor_to_major_ratio
                } else {
                    s.rms_radius
                }
            };
            let p = ui::project(a, (before.time, value(before)), (start, end), (0.0, ymax));
            let q = ui::project(a, (after.time, value(after)), (start, end), (0.0, ymax));
            if shape {
                ui::dashed(p, q, ORANGE);
            } else {
                ui::line(p, q, BLUE, 1.8);
            }
        }
    }
    ui::key_line(
        "RMS / R₀",
        l.plot_a.x + 70.0,
        l.plot_a.y + 47.0,
        BLUE,
        false,
    );
    ui::key_line(
        "Minor / major",
        l.plot_a.x + 190.0,
        l.plot_a.y + 47.0,
        ORANGE,
        true,
    );
    let r = l.plot_b;
    ui::panel(r, "c  Numerical validation");
    let gap = 15.0;
    let half = (r.w - 3.0 * gap) / 2.0;
    let left = r.x + gap;
    let right = left + half + gap;
    text(
        format!("Timestep · t/t₀={VALIDATION_TIME:.1}"),
        left,
        r.y + 53.0,
        13.0,
        MUTED,
    );
    text(
        format!("Finite N · t/t₀={PARTICLE_STUDY_TIME:.1}"),
        right,
        r.y + 53.0,
        13.0,
        MUTED,
    );
    text("Δt/t₀", left, r.y + 79.0, 13.0, INK);
    ui::right("RMS error", left + half, r.y + 79.0, 13.0, INK);
    text("N", right, r.y + 79.0, 13.0, INK);
    ui::right("ΔRMS", right + half, r.y + 79.0, 13.0, INK);
    for (i, c) in convergence.iter().enumerate() {
        let y = r.y + 104.0 + i as f32 * 24.0;
        text(format!("{:.4}", c.dt), left, y, 14.0, INK);
        ui::right(
            &format!("{:.2e}", c.rms_radius_error),
            left + half,
            y,
            14.0,
            INK,
        );
    }
    for (i, c) in comparison.iter().enumerate() {
        let y = r.y + 104.0 + i as f32 * 24.0;
        text(c.count.to_string(), right, y, 14.0, INK);
        ui::right(
            &format!("{:.2e}", c.rms_radius_difference),
            right + half,
            y,
            14.0,
            INK,
        );
    }
    text(
        "Largest N is a finite reference, not a continuum solution.",
        r.x + 15.0,
        r.y + r.h - 15.0,
        12.0,
        MUTED,
    );
    ui::footer(
        canvas,
        "Model scope: collisionless Newtonian particles, not a fluid star or a relativistic black-hole calculation.",
        "G = M = R₀ = 1; t₀ = √(R₀³ / GM). Equal-mass tracers, fixed softening, no pressure or radiation transport.",
        "A  sphere/oblate     V  rotation     N  particle count     Space  play/pause     R  reset     F12  4K figure",
    );
}
