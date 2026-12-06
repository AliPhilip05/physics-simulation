#[allow(dead_code)]
#[path = "/Users/aliphilip/Projects/Physics Simulation/src/simulation.rs"]
mod simulation;

#[test]
fn first_step_radius_matches_reference() {
    let next = simulation::Star::default().velocity_verlet(0.01);
    assert!((next.radius - 0.99995).abs() < 1e-12,
            "expected radius=0.99995, got {}", next.radius);
}

#[test]
fn first_step_velocity_matches_reference() {
    let next = simulation::Star::default().velocity_verlet(0.01);
    assert!((next.radial_velocity - (-0.0100005000375025)).abs() < 1e-12,
            "expected velocity approximately -0.0100005000375025, got {}", next.radial_velocity);
}
