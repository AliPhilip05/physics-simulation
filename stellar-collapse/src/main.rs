mod blackhole;
mod nbody;
mod presentation;
mod relativity;
mod simulation;
mod typography;
mod view;
mod view_3d;
mod view_blackhole;
mod view_relativistic;
mod view_stellar;

use macroquad::prelude::*;
use nbody::{PARTICLE_COUNTS, ParticleCloud, particle_number_report, timestep_convergence_report};
use relativity::RelativisticCollapse;
use simulation::{Simulation, radius_convergence_report};
use stellar_collapse::stellar::StellarCollapse;
use view_blackhole::BlackHoleView;
use view_relativistic::RelativisticView;
use view_stellar::StellarView;

// Model time units (t / t0) per update; one real running second maps to one model unit.
const FIXED_DT: f64 = 0.002;

enum Model {
    Stellar(StellarCollapse),
    Spherical(Simulation),
    ThreeDimensional(ParticleCloud),
    Relativistic(RelativisticCollapse),
    BlackHole,
}

impl Model {
    fn is_paused(&self) -> bool {
        match self {
            Self::Stellar(collapse) => collapse.paused,
            Self::Spherical(simulation) => simulation.paused,
            Self::ThreeDimensional(cloud) => cloud.paused,
            Self::Relativistic(collapse) => collapse.paused,
            Self::BlackHole => true,
        }
    }

    fn is_stopped(&self) -> bool {
        match self {
            Self::Stellar(collapse) => collapse.finished(),
            Self::Spherical(simulation) => simulation.status.is_some(),
            Self::ThreeDimensional(cloud) => cloud.status.is_some(),
            Self::Relativistic(collapse) => collapse.status.is_some(),
            Self::BlackHole => false,
        }
    }

    fn toggle_pause(&mut self) {
        match self {
            Self::Stellar(collapse) => collapse.paused = !collapse.paused,
            Self::Spherical(simulation) => simulation.paused = !simulation.paused,
            Self::ThreeDimensional(cloud) => cloud.paused = !cloud.paused,
            Self::Relativistic(collapse) => collapse.paused = !collapse.paused,
            Self::BlackHole => {}
        }
    }

    fn reset(&mut self) {
        *self = match self {
            Self::Stellar(collapse) => Self::Stellar(StellarCollapse::new(collapse.preset)),
            Self::Spherical(_) => Self::Spherical(Simulation::default()),
            Self::ThreeDimensional(cloud) => Self::ThreeDimensional(cloud.fresh_initial_state()),
            Self::Relativistic(_) => Self::Relativistic(RelativisticCollapse::default()),
            Self::BlackHole => Self::BlackHole,
        };
    }

    fn step(&mut self, dt: f64) -> Result<(), &'static str> {
        match self {
            Self::Stellar(collapse) => collapse.step(dt),
            Self::Spherical(simulation) => simulation.step(dt),
            Self::ThreeDimensional(cloud) => cloud.step(dt),
            Self::Relativistic(collapse) => collapse.step(dt),
            Self::BlackHole => Ok(()),
        }
    }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Physics Simulation | Stellar Collapse".to_owned(),
        window_width: 1520,
        window_height: 1000,
        window_resizable: true,
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    typography::init();
    // The 3D annulus exceeds Macroquad's default 5,000-index draw-call limit.
    // Reserve enough for the complete mesh instead of silently clipping rings.
    gl_set_drawcall_buffer_capacity(16_384, 65_536);
    let mut model = Model::Stellar(StellarCollapse::default());
    let spherical_convergence = radius_convergence_report();
    let particle_convergence = timestep_convergence_report()
        .expect("the built-in 3D timestep benchmark uses valid parameters");
    let particle_number_comparison =
        particle_number_report().expect("the built-in finite-particle study uses valid parameters");
    let mut black_hole_view: Option<BlackHoleView> = None;
    let mut relativistic_view = RelativisticView::default();
    let mut stellar_view = StellarView::default();
    let mut accumulator: f64 = 0.0;
    loop {
        let mut steps_this_frame: u32 = 0;
        let canvas = presentation::Canvas::screen();
        let pointer =
            vec2(mouse_position().0, mouse_position().1) * (canvas.width / screen_width());
        let clicked_mode = if !matches!(model, Model::BlackHole)
            && is_mouse_button_pressed(MouseButton::Left)
            && (99.0..130.0).contains(&pointer.y)
            && (24.0..canvas.width - 24.0).contains(&pointer.x)
        {
            Some(((pointer.x - 24.0) / ((canvas.width - 48.0) / 5.0)) as usize)
        } else {
            None
        };
        if is_key_pressed(KeyCode::Key1) || clicked_mode == Some(0) {
            model = Model::Stellar(StellarCollapse::default());
            stellar_view.reset_scene();
            accumulator = 0.0;
        }
        if is_key_pressed(KeyCode::Key3) || clicked_mode == Some(2) {
            model = Model::ThreeDimensional(ParticleCloud::default());
            accumulator = 0.0;
        }
        if is_key_pressed(KeyCode::Key4) {
            model = Model::Stellar(StellarCollapse::default());
            stellar_view.reset_scene();
            accumulator = 0.0;
        }
        if is_key_pressed(KeyCode::Key6) || clicked_mode == Some(4) {
            model = Model::Relativistic(RelativisticCollapse::default());
            relativistic_view.reset_scene();
            accumulator = 0.0;
        }
        if is_key_pressed(KeyCode::Key5) || clicked_mode == Some(3) {
            model = Model::BlackHole;
            if black_hole_view.is_none() {
                black_hole_view = Some(BlackHoleView::default());
            }
            accumulator = 0.0;
        }
        if is_key_pressed(KeyCode::Key2) || clicked_mode == Some(1) {
            model = Model::Spherical(Simulation::default());
            accumulator = 0.0;
        }
        if is_key_pressed(KeyCode::A) {
            let new_shape = match &model {
                Model::ThreeDimensional(cloud) => Some(!cloud.is_oblate()),
                Model::Stellar(_) | Model::Spherical(_) => None,
                Model::Relativistic(_) => None,
                Model::BlackHole => None,
            };
            if let Some(oblate) = new_shape {
                if let Model::ThreeDimensional(cloud) = &model {
                    model = Model::ThreeDimensional(cloud.with_oblate_initial_shape(oblate));
                }
                accumulator = 0.0;
            }
        }
        if is_key_pressed(KeyCode::V) {
            let new_rotation = match &model {
                Model::ThreeDimensional(cloud) => Some(!cloud.is_rotating()),
                Model::Stellar(_) | Model::Spherical(_) => None,
                Model::Relativistic(_) => None,
                Model::BlackHole => None,
            };
            if let Some(rotating) = new_rotation {
                if let Model::ThreeDimensional(cloud) = &model {
                    model = Model::ThreeDimensional(cloud.with_rotation_enabled(rotating));
                }
                accumulator = 0.0;
            }
        }
        if is_key_pressed(KeyCode::N) {
            let next_count = match &model {
                Model::ThreeDimensional(cloud) => {
                    let current = cloud.particle_count();
                    let index = PARTICLE_COUNTS
                        .iter()
                        .position(|&count| count == current)
                        .unwrap_or(0);
                    Some(PARTICLE_COUNTS[(index + 1) % PARTICLE_COUNTS.len()])
                }
                Model::Stellar(_) | Model::Spherical(_) => None,
                Model::Relativistic(_) => None,
                Model::BlackHole => None,
            };
            if let Some(count) = next_count {
                if let Model::ThreeDimensional(cloud) = &model {
                    model = Model::ThreeDimensional(
                        cloud
                            .with_particle_count(count)
                            .expect("the selectable particle counts are valid"),
                    );
                }
                accumulator = 0.0;
            }
        }
        if matches!(&model, Model::BlackHole) {
            if (is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A))
                && let Some(view) = &mut black_hole_view
            {
                view.adjust_inclination(-5.0);
            }
            if (is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D))
                && let Some(view) = &mut black_hole_view
            {
                view.adjust_inclination(5.0);
            }
        }
        if is_key_pressed(KeyCode::F12) && !model.is_paused() {
            model.toggle_pause();
        }
        if is_key_pressed(KeyCode::Space) && !model.is_stopped() {
            model.toggle_pause();
        }
        if is_key_pressed(KeyCode::R) {
            model.reset();
            if matches!(&model, Model::Stellar(_)) {
                stellar_view.reset_scene();
            }
            if matches!(&model, Model::Relativistic(_)) {
                relativistic_view.reset_scene();
            }
            if matches!(&model, Model::BlackHole)
                && let Some(view) = &mut black_hole_view
            {
                view.reset();
            }
            accumulator = 0.0;
        }
        if let Model::Stellar(collapse) = &mut model {
            stellar_view.update(collapse);
            if collapse.paused {
                accumulator = 0.0;
            }
        }
        if !model.is_paused() {
            // A suspended or dragged window must not cause an unbounded catch-up
            // loop. At most 125 fixed updates are admitted in a rendering frame.
            accumulator += f64::from(get_frame_time().min(0.25));
            while accumulator >= FIXED_DT {
                match model.step(FIXED_DT) {
                    Ok(()) => {
                        steps_this_frame += 1;
                        accumulator -= FIXED_DT;
                        if model.is_stopped() {
                            accumulator = 0.0;
                            break;
                        }
                    }
                    Err(_) => {
                        accumulator = 0.0;
                        break;
                    }
                }
            }
        }
        if let Model::Relativistic(collapse) = &model {
            relativistic_view.update_controls(collapse);
        }
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        // Scientific panels use their own canvas. Restore the ordinary screen
        // camera before dispatch so the standalone optics view stays unchanged.
        set_default_camera();
        match &model {
            Model::Stellar(collapse) => stellar_view.draw(collapse),
            Model::Spherical(simulation) => {
                view::draw(simulation, steps_this_frame, &spherical_convergence)
            }
            Model::ThreeDimensional(cloud) => view_3d::draw(
                cloud,
                steps_this_frame,
                &particle_convergence,
                &particle_number_comparison,
            ),
            Model::Relativistic(collapse) => relativistic_view.draw(collapse, steps_this_frame),
            Model::BlackHole => {
                if let Some(view) = &mut black_hole_view {
                    view.draw();
                }
            }
        }
        next_frame().await;
    }
}
