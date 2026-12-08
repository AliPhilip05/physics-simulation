use crate::simulation::{SHELL_COUNT, SURFACE_CUTOFF, Simulation, analytic_surface_radius};
use crate::{
    presentation::{self as ui, BLUE, Canvas, DARK, INK, Layout, MUTED, ORANGE},
    typography::{draw_text as text, heading},
};
use macroquad::prelude::*;

pub fn draw(simulation: &Simulation, updates: u32, convergence: &[(f64, f64); 3]) {
    board(simulation, updates, convergence, &Canvas::screen());
    if is_key_pressed(KeyCode::F12) {
        let metadata = format!(
            "model=Newtonian spherical material boundaries\nsolver=velocity Verlet\nunits=G=M=R0=1; t0=sqrt(R0^3/(GM))\ntime_t0={:.16e}\nsurface_radius_R0={:.16e}\nsurface_velocity_v0={:.16e}\ncutoff_R0={SURFACE_CUTOFF}\nmax_specific_energy_error={:.16e}\n",
            simulation.elapsed,
            simulation.surface().radius(),
            simulation.surface().radial_velocity(),
            simulation.max_specific_energy_error()
        );
        ui::announce_export(ui::export("newtonian-shells", &metadata, |c| {
            board(simulation, updates, convergence, c)
        }));
    }
}
fn board(s: &Simulation, updates: u32, convergence: &[(f64, f64); 3], canvas: &Canvas) {
    ui::header(
        canvas,
        "Newtonian spherical collapse",
        "Pressureless material boundaries · velocity Verlet · normalized units",
        1,
    );
    let l = Layout::new(canvas.width, canvas.height);
    let surface = s.surface();
    ui::rows(
        l.sidebar,
        "Numerical state",
        &[
            (
                "Status",
                s.status
                    .unwrap_or(if s.paused { "Paused" } else { "Running" })
                    .into(),
            ),
            ("Time t / t₀", format!("{:.4}", s.elapsed)),
            ("Surface radius R / R₀", format!("{:.5}", surface.radius())),
            (
                "Radial velocity v / v₀",
                format!("{:.5}", surface.radial_velocity()),
            ),
            (
                "Acceleration a / a₀",
                format!("{:.5}", surface.radial_acceleration()),
            ),
            ("Material boundaries", SHELL_COUNT.to_string()),
            (
                "Maximum specific-energy drift",
                format!("{:.3e}", s.max_specific_energy_error()),
            ),
            (
                "Surface integration cutoff",
                format!("{SURFACE_CUTOFF:.2} R₀"),
            ),
            ("Accepted updates this frame", updates.to_string()),
        ],
    );
    let r = l.scene;
    draw_rectangle(r.x, r.y, r.w, r.h, DARK);
    let center = vec2(r.x + r.w / 2.0, r.y + r.h / 2.0 + 14.0);
    let scale = r.h * 0.34;
    draw_poly(
        center.x,
        center.y,
        192,
        surface.radius() as f32 * scale,
        0.0,
        Color::new(0.87, 0.48, 0.16, 1.0),
    );
    for shell in s.shells() {
        draw_poly_lines(
            center.x,
            center.y,
            192,
            shell.radius() as f32 * scale,
            0.0,
            1.1,
            Color::new(1.0, 0.82, 0.52, 0.9),
        );
    }
    heading(
        "a  Ordered spherical material boundaries",
        r.x + 17.0,
        r.y + 27.0,
        18.0,
        WHITE,
    );
    text(
        "Cross-section · fixed initial scale · outer radius initially R₀ = 1",
        r.x + 17.0,
        r.y + 49.0,
        14.0,
        LIGHTGRAY,
    );
    draw_line(
        r.x + 20.0,
        r.y + r.h - 28.0,
        r.x + 20.0 + scale,
        r.y + r.h - 28.0,
        2.0,
        WHITE,
    );
    text("1 R₀", r.x + 20.0, r.y + r.h - 10.0, 12.0, WHITE);
    let tmax = std::f64::consts::PI / 8.0_f64.sqrt();
    let a = ui::axes(
        l.plot_a,
        "b  Surface trajectory",
        "Model time t / t₀",
        "Radius R / R₀",
        (0.0, tmax),
        (0.0, 1.0),
    );
    let mut previous = None;
    for i in 0..=240 {
        let t = tmax * i as f64 / 240.0;
        let point = ui::project(
            a,
            (t, analytic_surface_radius(t).unwrap()),
            (0.0, tmax),
            (0.0, 1.0),
        );
        if let Some(p) = previous
            && i % 4 < 2
        {
            ui::line(p, point, ORANGE, 1.5);
        }
        previous = Some(point);
    }
    for pair in s.trajectory().windows(2) {
        ui::line(
            ui::project(a, (pair[0].time, pair[0].radius), (0.0, tmax), (0.0, 1.0)),
            ui::project(a, (pair[1].time, pair[1].radius), (0.0, tmax), (0.0, 1.0)),
            BLUE,
            2.0,
        );
    }
    ui::key_line(
        "Analytic",
        l.plot_a.x + l.plot_a.w - 187.0,
        l.plot_a.y + 27.0,
        ORANGE,
        true,
    );
    ui::key_line(
        "Verlet",
        l.plot_a.x + l.plot_a.w - 93.0,
        l.plot_a.y + 27.0,
        BLUE,
        false,
    );
    let r = l.plot_b;
    ui::panel(r, "c  Timestep convergence");
    text(
        "Common time: t / t₀ = 0.5",
        r.x + 18.0,
        r.y + 53.0,
        14.0,
        MUTED,
    );
    text("Δt / t₀", r.x + 18.0, r.y + 83.0, 14.0, INK);
    text(
        "Absolute radius error",
        r.x + r.w * 0.29,
        r.y + 83.0,
        14.0,
        INK,
    );
    ui::right("Error ratio", r.x + r.w - 18.0, r.y + 83.0, 14.0, INK);
    for (i, (dt, error)) in convergence.iter().enumerate() {
        let y = r.y + 111.0 + i as f32 * 25.0;
        text(format!("{dt:.4}"), r.x + 18.0, y, 15.0, INK);
        text(format!("{error:.3e}"), r.x + r.w * 0.29, y, 15.0, INK);
        ui::right(
            &if i == 0 {
                "—".into()
            } else {
                format!("{:.3}", convergence[i - 1].1 / error)
            },
            r.x + r.w - 18.0,
            y,
            15.0,
            INK,
        );
    }
    text(
        "Second-order convergence predicts a ratio near 4.",
        r.x + 18.0,
        r.y + r.h - 17.0,
        13.0,
        MUTED,
    );
    ui::footer(
        canvas,
        "Model scope: spherical Newtonian dust; this model does not establish black-hole formation.",
        "G = M = R₀ = 1;  t₀ = √(R₀³ / GM),  v₀ = R₀ / t₀. The numerical cutoff is not a horizon.",
        "Space  play/pause     R  reset     F12  export native 4K figure",
    );
}
