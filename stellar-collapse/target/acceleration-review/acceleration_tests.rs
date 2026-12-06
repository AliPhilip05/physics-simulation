#[allow(dead_code)]
#[path = "/Users/aliphilip/Projects/Physics Simulation/src/simulation.rs"]
mod simulation;

#[test]
fn acceleration_matches_inverse_square_reference_values() {
    for (radius, expected) in [(1.0, -1.0), (0.5, -4.0), (2.0, -0.25), (0.25, -16.0)] {
        let star = simulation::Star { radius, ..simulation::Star::default() };
        let actual = star.radial_acceleration();
        assert!((actual - expected).abs() < 1e-12,
                "radius={radius}, expected={expected}, got={actual}");
    }
}
