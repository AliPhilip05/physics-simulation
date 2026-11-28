//! Schwarzschild black-hole image model in geometrized units (G = c = 1).
//! Here the black-hole mass length is M = 1, so Rs = 2M.

use std::f64::consts::{FRAC_PI_2, PI};
use std::sync::atomic::{AtomicBool, Ordering};

pub const MASS_LENGTH: f64 = 1.0;
pub const EVENT_HORIZON_RADIUS: f64 = 2.0 * MASS_LENGTH;
pub const PHOTON_SPHERE_RADIUS: f64 = 3.0 * MASS_LENGTH;
pub const CRITICAL_IMPACT_PARAMETER: f64 = 5.196_152_422_706_632 * MASS_LENGTH;
pub const DISK_INNER_RADIUS: f64 = 6.0 * MASS_LENGTH;
pub const DISK_OUTER_RADIUS: f64 = 20.0 * MASS_LENGTH;
pub const OBSERVER_RADIUS: f64 = 40.0 * MASS_LENGTH;
pub const IMAGE_WIDTH: u16 = 640;
pub const IMAGE_HEIGHT: u16 = 450;
const VERTICAL_FIELD_OF_VIEW: f64 = PI / 3.0;
const INITIAL_GEODESIC_STEP: f64 = 0.025;
const MIN_GEODESIC_STEP: f64 = 1.0e-5;
const MAX_GEODESIC_STEP: f64 = 0.04;
const ABSOLUTE_TOLERANCE: f64 = 1.0e-10;
const RELATIVE_TOLERANCE: f64 = 1.0e-9;
const MAX_AZIMUTH: f64 = 64.0;
const MAX_GEODESIC_STEPS: usize = 200_000;
const STRONG_LENSING_THRESHOLD: f64 = 0.1;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ImageSummary {
    pub captured_rays: usize,
    pub disk_rays: usize,
    pub higher_order_disk_rays: usize,
    pub escaped_rays: usize,
    pub strongly_lensed_rays: usize,
    pub critical_rays: usize,
}

pub struct BlackHoleImage {
    pub width: u16,
    pub height: u16,
    pub rgba: Vec<u8>,
    pub summary: ImageSummary,
}

#[derive(Clone, Copy, Debug)]
enum RayOutcome {
    Captured,
    Escaped {
        source_direction: [f64; 3],
        deflection: f64,
    },
    DiskHit {
        radius: f64,
        azimuth: f64,
        redshift: f64,
        crossing_order: u8,
    },
    Critical,
}

/// Render a Schwarzschild shadow, lensed star field, and thin emitting disk.
/// Inclination is measured from the disk's rotation axis. Cancellation is
/// checked between image rows so obsolete frames stop promptly.
pub fn render_image_cancellable(
    width: u16,
    height: u16,
    inclination_degrees: f64,
    cancelled: &AtomicBool,
) -> BlackHoleImage {
    let width_usize = usize::from(width.max(1));
    let height_usize = usize::from(height.max(1));
    let inclination = inclination_degrees.to_radians().clamp(0.0, FRAC_PI_2);
    let sin_inclination = inclination.sin();
    let cos_inclination = inclination.cos();
    let half_tangent = (VERTICAL_FIELD_OF_VIEW * 0.5).tan();
    let mut rgba = vec![0_u8; width_usize * height_usize * 4];
    let mut summary = ImageSummary {
        captured_rays: 0,
        disk_rays: 0,
        higher_order_disk_rays: 0,
        escaped_rays: 0,
        strongly_lensed_rays: 0,
        critical_rays: 0,
    };

    for pixel_y in 0..height_usize {
        if cancelled.load(Ordering::Relaxed) {
            break;
        }
        for pixel_x in 0..width_usize {
            let screen_x = (2.0 * (pixel_x as f64 + 0.5) / width_usize as f64 - 1.0)
                * width_usize as f64
                / height_usize as f64;
            let screen_y = 1.0 - 2.0 * (pixel_y as f64 + 0.5) / height_usize as f64;
            let screen_radius = screen_x.hypot(screen_y);
            let image_angle = (half_tangent * screen_radius).atan();
            let impact_parameter = OBSERVER_RADIUS * image_angle.sin()
                / (1.0 - 2.0 * MASS_LENGTH / OBSERVER_RADIUS).sqrt();
            let azimuth = screen_y.atan2(screen_x);
            let outcome = trace_ray(impact_parameter, azimuth, sin_inclination, cos_inclination);
            let color = match outcome {
                RayOutcome::Captured => {
                    summary.captured_rays += 1;
                    [0, 0, 0]
                }
                RayOutcome::Escaped {
                    source_direction, ..
                } => {
                    summary.escaped_rays += 1;
                    if let RayOutcome::Escaped { deflection, .. } = outcome
                        && deflection >= STRONG_LENSING_THRESHOLD
                    {
                        summary.strongly_lensed_rays += 1;
                    }
                    background_color(source_direction)
                }
                RayOutcome::DiskHit {
                    radius,
                    azimuth,
                    redshift,
                    crossing_order,
                } => {
                    summary.disk_rays += 1;
                    if crossing_order > 1 {
                        summary.higher_order_disk_rays += 1;
                    }
                    disk_color(radius, azimuth, redshift, crossing_order)
                }
                RayOutcome::Critical => {
                    summary.critical_rays += 1;
                    [255, 190, 86]
                }
            };
            let offset = 4 * (pixel_y * width_usize + pixel_x);
            rgba[offset..offset + 4].copy_from_slice(&[color[0], color[1], color[2], 255]);
        }
    }

    BlackHoleImage {
        width,
        height,
        rgba,
        summary,
    }
}

fn trace_ray(
    impact: f64,
    screen_azimuth: f64,
    sin_inclination: f64,
    cos_inclination: f64,
) -> RayOutcome {
    if impact <= f64::EPSILON {
        return RayOutcome::Captured;
    }
    let inverse_radius_start = 1.0 / OBSERVER_RADIUS;
    let radial_term = 1.0 / impact.powi(2) - inverse_radius_start.powi(2)
        + 2.0 * MASS_LENGTH * inverse_radius_start.powi(3);
    if radial_term <= 0.0 {
        return RayOutcome::Captured;
    }

    // u = 1/r obeys u'' + u = 3 M u² for a Schwarzschild null geodesic.
    let mut inverse_radius = inverse_radius_start;
    let mut derivative = radial_term.sqrt();
    let mut phi = 0.0;
    // Static observer position and local image-plane basis, expressed in the
    // disk frame. The ray's orbital plane is spanned by observer and pixel.
    let observer = [0.0, -sin_inclination, cos_inclination];
    let screen_tangent = [
        screen_azimuth.cos(),
        screen_azimuth.sin() * cos_inclination,
        screen_azimuth.sin() * sin_inclination,
    ];
    let mut step = INITIAL_GEODESIC_STEP;
    let mut plane_crossings = 0_u8;

    for _ in 0..MAX_GEODESIC_STEPS {
        if phi >= MAX_AZIMUTH {
            break;
        }
        step = step.min(MAX_AZIMUTH - phi);

        // Step doubling estimates local RK4 error. Halve steps automatically
        // where curvature changes rapidly, especially near the photon sphere.
        let full = rk4_step(inverse_radius, derivative, step);
        let first_half = rk4_step(inverse_radius, derivative, step * 0.5);
        let two_half = rk4_step(first_half.0, first_half.1, step * 0.5);
        let error_u = (two_half.0 - full.0).abs() / 15.0;
        let error_du = (two_half.1 - full.1).abs() / 15.0;
        let tolerance_u =
            ABSOLUTE_TOLERANCE + RELATIVE_TOLERANCE * inverse_radius.abs().max(two_half.0.abs());
        let tolerance_du =
            ABSOLUTE_TOLERANCE + RELATIVE_TOLERANCE * derivative.abs().max(two_half.1.abs());
        let normalized_error = (error_u / tolerance_u).max(error_du / tolerance_du);
        let accepted = normalized_error <= 1.0 || step <= MIN_GEODESIC_STEP;

        if accepted {
            let previous_phi = phi;
            let previous_radius = 1.0 / inverse_radius;
            let previous_z = previous_radius
                * (observer[2] * previous_phi.cos() + screen_tangent[2] * previous_phi.sin());
            inverse_radius = two_half.0;
            derivative = two_half.1;
            phi += step;
            if !inverse_radius.is_finite() || !derivative.is_finite() {
                return RayOutcome::Captured;
            }
            if inverse_radius <= 0.0 {
                if derivative < 0.0 && phi > FRAC_PI_2 {
                    let phi_at_infinity = phi - inverse_radius / derivative;
                    let source_direction = std::array::from_fn(|axis| {
                        observer[axis] * phi_at_infinity.cos()
                            + screen_tangent[axis] * phi_at_infinity.sin()
                    });
                    let observer_sine = impact * (1.0 - 2.0 * MASS_LENGTH / OBSERVER_RADIUS).sqrt()
                        / OBSERVER_RADIUS;
                    let deflection =
                        (phi_at_infinity - PI + observer_sine.clamp(-1.0, 1.0).asin()).max(0.0);
                    return RayOutcome::Escaped {
                        source_direction,
                        deflection,
                    };
                }
                return RayOutcome::Captured;
            }
            if inverse_radius >= 1.0 / EVENT_HORIZON_RADIUS {
                return RayOutcome::Captured;
            }

            let radius = 1.0 / inverse_radius;
            let z = radius * (observer[2] * phi.cos() + screen_tangent[2] * phi.sin());
            if (previous_z > 0.0 && z <= 0.0) || (previous_z < 0.0 && z >= 0.0) {
                plane_crossings = plane_crossings.saturating_add(1);
                let fraction = previous_z / (previous_z - z);
                let disk_radius = previous_radius + fraction * (radius - previous_radius);
                if (DISK_INNER_RADIUS..=DISK_OUTER_RADIUS).contains(&disk_radius) {
                    let hit_phi = previous_phi + fraction * step;
                    let position: [f64; 3] = std::array::from_fn(|axis| {
                        disk_radius
                            * (observer[axis] * hit_phi.cos()
                                + screen_tangent[axis] * hit_phi.sin())
                    });
                    let disk_azimuth = position[1].atan2(position[0]);
                    let disk_azimuth_direction = [-disk_azimuth.sin(), disk_azimuth.cos(), 0.0];
                    let orbital_plane_tangent = std::array::from_fn(|axis| {
                        -observer[axis] * hit_phi.sin() + screen_tangent[axis] * hit_phi.cos()
                    });
                    let tangent_projection = dot(disk_azimuth_direction, orbital_plane_tangent);
                    let redshift = disk_redshift(disk_radius, impact, tangent_projection);
                    return RayOutcome::DiskHit {
                        radius: disk_radius,
                        azimuth: disk_azimuth,
                        redshift,
                        crossing_order: plane_crossings,
                    };
                }
            }

            step *= if normalized_error == 0.0 {
                2.0
            } else {
                (0.9 * normalized_error.powf(-0.2)).clamp(0.2, 2.0)
            };
        } else {
            step *= (0.9 * normalized_error.powf(-0.2)).clamp(0.1, 0.5);
        }
        step = step.clamp(MIN_GEODESIC_STEP, MAX_GEODESIC_STEP);
    }
    RayOutcome::Critical
}

fn rk4_step(u: f64, du: f64, step: f64) -> (f64, f64) {
    let acceleration =
        |inverse_radius: f64| 3.0 * MASS_LENGTH * inverse_radius.powi(2) - inverse_radius;
    let k1_u = du;
    let k1_du = acceleration(u);
    let k2_u = du + 0.5 * step * k1_du;
    let k2_du = acceleration(u + 0.5 * step * k1_u);
    let k3_u = du + 0.5 * step * k2_du;
    let k3_du = acceleration(u + 0.5 * step * k2_u);
    let k4_u = du + step * k3_du;
    let k4_du = acceleration(u + step * k3_u);
    (
        u + step * (k1_u + 2.0 * k2_u + 2.0 * k3_u + k4_u) / 6.0,
        du + step * (k1_du + 2.0 * k2_du + 2.0 * k3_du + k4_du) / 6.0,
    )
}

fn disk_redshift(radius: f64, impact: f64, tangent_projection: f64) -> f64 {
    // Circular geodesic emitter measured against a local static observer;
    // g = nu_observer / nu_emitter includes gravitational and Doppler shifts.
    let lapse = (1.0 - 2.0 * MASS_LENGTH / radius).sqrt();
    let orbital_speed = (MASS_LENGTH / (radius - 2.0 * MASS_LENGTH)).sqrt();
    let gamma = 1.0 / (1.0 - orbital_speed.powi(2)).sqrt();
    let local_angular_component = impact * lapse / radius * tangent_projection;
    let toward_observer = -orbital_speed * local_angular_component;
    lapse / (gamma * (1.0 - toward_observer))
}

fn disk_color(radius: f64, azimuth: f64, redshift: f64, _crossing_order: u8) -> [u8; 3] {
    // Zero-torque Newtonian thin-disk profile with relativistic bolometric
    // transfer I_obs = g^4 I_emit. Fine structure is display styling only.
    let emitted = (radius.powi(-3) * (1.0 - (DISK_INNER_RADIUS / radius).sqrt()).max(0.0)
        / 0.00027)
        .clamp(0.0, 1.0);
    let turbulence = 0.91
        + 0.045 * (azimuth * 37.0 + radius * 1.7).sin()
        + 0.025 * (azimuth * 83.0 - radius * 4.2).sin()
        + 0.02 * (azimuth * 13.0 + radius * 7.0).cos();
    let brightness = (emitted * redshift.powi(4) * turbulence).clamp(0.0, 1.0);
    let blue_fraction = ((redshift - 0.72) / 0.62).clamp(0.0, 1.0);
    let red = 255.0 * brightness * (1.0 - 0.68 * blue_fraction);
    let green = 74.0 * brightness + 142.0 * brightness * blue_fraction;
    let blue = 21.0 * brightness + 210.0 * brightness * blue_fraction;
    [red as u8, green as u8, blue as u8]
}

fn background_color(direction: [f64; 3]) -> [u8; 3] {
    // A fixed procedural celestial sphere gives lensing a coherent background:
    // every camera ray samples the direction it actually reaches at infinity.
    let longitude = direction[0].atan2(direction[2]).rem_euclid(2.0 * PI);
    let latitude = direction[1].clamp(-1.0, 1.0).asin();
    let longitude_cells = 320_i32;
    let latitude_cells = 160_i32;
    let grid_x = ((longitude / (2.0 * PI) * f64::from(longitude_cells)).floor() as i32)
        .rem_euclid(longitude_cells);
    let grid_y = ((latitude / PI + 0.5) * f64::from(latitude_cells)).floor() as i32;
    let hash = hash_cell(grid_x, grid_y);
    let local_x = longitude / (2.0 * PI) * f64::from(longitude_cells);
    let local_y = (latitude / PI + 0.5) * f64::from(latitude_cells);
    let jitter_x = ((hash & 0xffff) as f64 / 65535.0) * 0.76 + 0.12;
    let jitter_y = (((hash >> 16) & 0xffff) as f64 / 65535.0) * 0.76 + 0.12;
    let dx = (local_x.fract() - jitter_x) * (2.0 * PI / f64::from(longitude_cells));
    let dy = (local_y.fract() - jitter_y) * (PI / f64::from(latitude_cells));
    let star_radius = 0.001_5 + f64::from(hash % 7) * 0.000_35;
    let star = if hash.is_multiple_of(17) && (dx * latitude.cos()).hypot(dy) < star_radius {
        let temperature = 185.0 + f64::from((hash >> 8) % 70);
        [temperature, temperature * 0.93, temperature * 0.78]
    } else {
        [0.0, 0.0, 0.0]
    };
    let nebula = ((longitude * 5.7 + latitude.sin() * 2.1).sin()
        * (latitude * 8.3 - longitude * 1.7).cos()
        + (longitude * 12.1 - latitude * 6.4).sin())
    .max(0.0)
        * 2.4;
    [
        (2.0 + nebula * 1.25 + star[0]).min(255.0) as u8,
        (4.0 + nebula * 1.55 + star[1]).min(255.0) as u8,
        (11.0 + nebula * 3.3 + star[2]).min(255.0) as u8,
    ]
}

fn dot(left: [f64; 3], right: [f64; 3]) -> f64 {
    left[0] * right[0] + left[1] * right[1] + left[2] * right[2]
}

fn hash_cell(x: i32, y: i32) -> u32 {
    let mut value = (x as u32).wrapping_mul(0x9e37_79b9) ^ (y as u32).wrapping_mul(0x85eb_ca6b);
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    value ^ (value >> 16)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn integrate_fixed_steps(step: f64) -> (f64, f64) {
        let mut u = 0.1;
        let mut du = 0.03;
        let mut angle = 0.0;
        while angle < 1.0 {
            let current_step = step.min(1.0 - angle);
            (u, du) = rk4_step(u, du, current_step);
            angle += current_step;
        }
        (u, du)
    }

    #[test]
    fn rk4_converges_at_fourth_order_for_halved_steps() {
        let reference = integrate_fixed_steps(0.0005);
        let coarse_error = {
            let result = integrate_fixed_steps(0.08);
            (result.0 - reference.0).hypot(result.1 - reference.1)
        };
        let fine_error = {
            let result = integrate_fixed_steps(0.04);
            (result.0 - reference.0).hypot(result.1 - reference.1)
        };

        assert!(coarse_error / fine_error > 12.0);
    }

    #[test]
    fn rays_on_either_side_of_critical_impact_separate() {
        let captured = trace_ray(0.8 * CRITICAL_IMPACT_PARAMETER, 0.0, 0.0, 1.0);
        let escaping = trace_ray(30.0 * MASS_LENGTH, 0.0, 0.0, 1.0);

        assert!(matches!(captured, RayOutcome::Captured));
        match escaping {
            RayOutcome::Escaped { deflection, .. } => {
                assert!((0.08..0.20).contains(&deflection));
            }
            other => panic!("expected a weak-field escaping ray, got {other:?}"),
        }
    }

    #[test]
    fn near_critical_ray_is_classified_as_strongly_bent() {
        let ray = trace_ray(1.001 * CRITICAL_IMPACT_PARAMETER, 0.0, 0.0, 1.0);

        match ray {
            RayOutcome::Escaped { deflection, .. } => assert!(deflection > PI),
            RayOutcome::DiskHit { crossing_order, .. } => assert!(crossing_order > 1),
            RayOutcome::Critical => {}
            other => panic!("near-critical ray was captured: {other:?}"),
        }
    }

    #[test]
    fn circular_orbit_redshift_matches_schwarzschild_face_on_limit() {
        let radius = DISK_INNER_RADIUS;
        let redshift = disk_redshift(radius, 0.0, 0.0);
        let expected = (1.0 - 3.0 * MASS_LENGTH / radius).sqrt();

        assert!((redshift - expected).abs() < 1.0e-12);
    }

    #[test]
    fn approaching_disk_material_is_blueshifted() {
        let radius = 8.0 * MASS_LENGTH;
        let face_on = disk_redshift(radius, 0.0, 0.0);
        let approaching = disk_redshift(radius, 5.0 * MASS_LENGTH, -0.8);

        assert!(approaching > face_on);
    }

    #[test]
    fn spherical_background_is_deterministic_and_directional() {
        let first = background_color([0.0, 0.0, 1.0]);
        let same = background_color([0.0, 0.0, 1.0]);
        let has_directional_detail = (0..24).any(|longitude_step| {
            (0..12).any(|latitude_step| {
                let longitude = f64::from(longitude_step) * 2.0 * PI / 24.0;
                let latitude = (f64::from(latitude_step) / 11.0 - 0.5) * PI;
                let direction = [
                    latitude.cos() * longitude.sin(),
                    latitude.sin(),
                    latitude.cos() * longitude.cos(),
                ];
                background_color(direction) != first
            })
        });

        assert_eq!(first, same);
        assert!(has_directional_detail);
    }

    #[test]
    fn image_buffer_and_ray_counts_match_requested_dimensions() {
        let width = 32;
        let height = 24;
        let cancelled = AtomicBool::new(false);
        let image = render_image_cancellable(width, height, 65.0, &cancelled);
        let classified_rays = image.summary.captured_rays
            + image.summary.disk_rays
            + image.summary.escaped_rays
            + image.summary.critical_rays;

        assert_eq!(image.width, width);
        assert_eq!(image.height, height);
        assert_eq!(
            image.rgba.len(),
            usize::from(width) * usize::from(height) * 4
        );
        assert_eq!(classified_rays, usize::from(width) * usize::from(height));
        assert!(image.summary.higher_order_disk_rays <= image.summary.disk_rays);
        assert!(image.summary.strongly_lensed_rays <= image.summary.escaped_rays);
    }
}
