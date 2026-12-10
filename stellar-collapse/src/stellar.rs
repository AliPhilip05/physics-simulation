//! Exact homogeneous Oppenheimer–Snyder dust collapse in SI units.
//!
//! A solar preset is a counterfactual removal of ALL pressure support, not a
//! prediction for the Sun. No equation of state, fusion, neutrinos, rotation,
//! radiation transport, or numerical Einstein evolution is included.
use std::f64::consts::PI;
use std::io::{self, Write};

/// Gravitational constant in m³ kg⁻¹ s⁻² (CODATA 2018 value used by this model).
pub const G: f64 = 6.674_30e-11; // m^3 kg^-1 s^-2, CODATA 2018
/// Speed of light in vacuum, in m/s (exact SI value).
pub const C: f64 = 299_792_458.0; // m/s, exact
/// Adopted reference solar mass in kg; used for the built-in presets.
pub const SOLAR_MASS: f64 = 1.988_47e30; // kg, adopted reference value
/// IAU nominal solar radius in metres; used for the solar-analogue preset.
pub const SOLAR_RADIUS: f64 = 6.957e8; // m, IAU nominal solar radius
/// Finite display endpoint in Schwarzschild radii; this is not a singularity.
pub const END_RADIUS_RS: f64 = 0.2; // regular display endpoint, NOT a singularity
/// Wall-clock presentation duration, in seconds, at playback speed 1.
pub const PRESENTATION_SECONDS: f64 = 48.0;
/// Fraction of logarithmic-radius presentation elapsed at surface horizon crossing.
pub const SURFACE_CROSSING_PROGRESS: f64 = 0.8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Built-in unsupported-dust starting conditions for the collapse model.
pub enum Preset {
    /// Hypothetical solar-mass, solar-radius sphere with pressure support removed.
    Sun,
    /// Hypothetical 10-solar-mass unsupported core, initially 3,000 km in radius.
    Core,
    /// 30-solar-mass unsupported dust sphere, initially ten nominal solar radii wide.
    Massive,
}

impl Preset {
    /// Presets in the order used by cycling controls and reports.
    pub const ALL: [Self; 3] = [Self::Sun, Self::Core, Self::Massive];

    /// Human-readable label for this preset.
    pub fn name(self) -> &'static str {
        match self {
            Self::Sun => "Solar analogue / hypothetical",
            Self::Core => "10 solar-mass unsupported core",
            Self::Massive => "30 solar-mass dust star",
        }
    }

    /// Stable lowercase key used by the report command-line interface.
    pub fn key(self) -> &'static str {
        match self {
            Self::Sun => "sun",
            Self::Core => "core",
            Self::Massive => "massive",
        }
    }

    /// Build the validated mass and initial radius for this preset.
    pub fn parameters(self) -> Parameters {
        let (mass, radius) = match self {
            Self::Sun => (SOLAR_MASS, SOLAR_RADIUS),
            Self::Core => (10.0 * SOLAR_MASS, 3.0e6),
            Self::Massive => (30.0 * SOLAR_MASS, 10.0 * SOLAR_RADIUS),
        };
        Parameters::new(mass, radius).expect("built-in physical scales are valid")
    }

    /// Return the next built-in preset, wrapping from last to first.
    pub fn next(self) -> Self {
        Self::ALL[(Self::ALL.iter().position(|&p| p == self).unwrap() + 1) % 3]
    }
}

#[derive(Clone, Copy, Debug)]
/// Physical inputs and analytic helpers for a homogeneous, pressureless sphere.
///
/// Construct with [`Parameters::new`] to validate the initial compactness and
/// keep the derived SI quantities finite.
pub struct Parameters {
    mass_kg: f64,
    initial_radius_m: f64,
}

impl Parameters {
    /// Start outside the Schwarzschild radius. Bounds also exclude scales for
    /// which the derived SI quantities underflow or overflow f64.
    pub fn new(mass_kg: f64, initial_radius_m: f64) -> Result<Self, &'static str> {
        if !mass_kg.is_finite()
            || mass_kg <= 0.0
            || !initial_radius_m.is_finite()
            || initial_radius_m <= 0.0
        {
            return Err("Mass and initial radius must be finite and positive");
        }
        let p = Self {
            mass_kg,
            initial_radius_m,
        };
        let compactness = p.initial_compactness();
        let cutoff_density = p.density_at_radius(END_RADIUS_RS * p.schwarzschild_radius_m());
        if !(0.0..1.0).contains(&compactness)
            || compactness == 0.0
            || !p.free_fall_seconds().is_finite()
            || p.free_fall_seconds() <= 0.0
            || !cutoff_density.is_finite()
            || cutoff_density <= 0.0
        {
            return Err("Require representable physical scales and 0 < Rs/R0 < 1");
        }
        Ok(p)
    }

    /// Gravitational mass in kilograms.
    pub fn mass_kg(self) -> f64 {
        self.mass_kg
    }
    /// Initial areal radius in metres.
    pub fn initial_radius_m(self) -> f64 {
        self.initial_radius_m
    }
    /// Schwarzschild radius `2GM/c²`, in metres.
    pub fn schwarzschild_radius_m(self) -> f64 {
        2.0 * G * self.mass_kg / (C * C)
    }
    /// Initial compactness `Rs/R0`, dimensionless and between zero and one.
    pub fn initial_compactness(self) -> f64 {
        self.schwarzschild_radius_m() / self.initial_radius_m
    }
    /// Analytic time scale `sqrt(R0³/(2GM))`, in seconds.
    pub fn time_scale_seconds(self) -> f64 {
        self.initial_radius_m * (self.initial_radius_m / (2.0 * G * self.mass_kg)).sqrt()
    }
    /// Surface proper time from rest to the idealized zero-radius endpoint, in seconds.
    pub fn free_fall_seconds(self) -> f64 {
        PI * self.time_scale_seconds() / 2.0
    }
    /// Uniform density `3M/(4πr³)`, in kg/m³, at the supplied positive radius.
    pub fn density_at_radius(self, radius_m: f64) -> f64 {
        (self.mass_kg / radius_m) / radius_m / radius_m * (3.0 / (4.0 * PI))
    }
    /// Snapshot when the sphere's surface reaches its Schwarzschild radius.
    pub fn crossing(self) -> Snapshot {
        self.at_scale(self.initial_compactness())
    }
    /// None if this model's event horizon already exists on the initial slice.
    /// First slice containing the interior event horizon, or `None` if it
    /// already exists at the initial radius.
    pub fn event_horizon_birth(self) -> Option<Snapshot> {
        let chi0 = self.initial_compactness().sqrt().asin();
        if 3.0 * chi0 > PI {
            None
        } else {
            Some(self.at_scale((1.5 * chi0).sin().powi(2)))
        }
    }

    /// Sample a positive R/R0 through collapse; eta is a conformal parameter.
    /// A near-singularity remaining-time series avoids subtracting two ~1800 s
    /// times to resolve microseconds at a solar-mass horizon.
    fn at_scale(self, scale: f64) -> Snapshot {
        let delta = 2.0 * scale.sqrt().asin(); // pi - eta, accurate at tiny radii
        let eta = PI - delta;
        let remaining_s = self.time_scale_seconds() * delta_minus_sin(delta) / 2.0;
        let proper_time_s = if scale > 0.5 {
            let eta = 2.0 * (1.0 - scale).sqrt().asin();
            self.time_scale_seconds() * (eta + eta.sin()) / 2.0
        } else {
            self.free_fall_seconds() - remaining_s
        };
        let radius_m = self.initial_radius_m * scale;
        let compactness = self.initial_compactness() / scale;
        let chi0 = self.initial_compactness().sqrt().asin();
        let horizon_chi = 3.0 * chi0 - delta;
        let event_horizon_m = if scale <= self.initial_compactness() {
            Some(self.schwarzschild_radius_m())
        } else if horizon_chi > 0.0 {
            Some(radius_m * horizon_chi.sin() / chi0.sin())
        } else {
            None
        };
        let areal_rate_m_s =
            -(2.0 * G * self.mass_kg / self.initial_radius_m * ((1.0 - scale) / scale)).sqrt();
        let energy = (1.0 - self.initial_compactness()).sqrt();
        let radial_photon_shift = if compactness < 1.0 {
            Some((1.0 - compactness) / (energy - areal_rate_m_s / C))
        } else {
            None
        };
        Snapshot {
            eta,
            scale,
            proper_time_s,
            remaining_s,
            radius_m,
            compactness,
            density_kg_m3: self.density_at_radius(radius_m),
            areal_rate_m_s,
            event_horizon_m,
            radial_photon_shift,
            trapped_mass_fraction: if compactness > 1.0 {
                1.0 - compactness.powf(-1.5)
            } else {
                0.0
            },
        }
    }

    /// Uniform proper time is useful for timing; logarithmic radius expands
    /// the otherwise almost invisible strong-field finale. Both sample the
    /// SAME analytic trajectory. Progress is a presentation coordinate only.
    /// Sample the analytic trajectory at presentation progress in `0..=1`.
    ///
    /// `LogRadius` stretches the strong-field finale; `ProperTime` advances
    /// uniformly in comoving proper time. Returns an error for invalid progress.
    pub fn sample(self, progress: f64, clock: Clock) -> Result<Snapshot, &'static str> {
        if !progress.is_finite() || !(0.0..=1.0).contains(&progress) {
            return Err("Presentation progress must be finite and in [0, 1]");
        }
        let cutoff = END_RADIUS_RS * self.initial_compactness();
        let scale = match clock {
            Clock::LogRadius => {
                if progress <= SURFACE_CROSSING_PROGRESS {
                    self.initial_compactness()
                        .powf((progress / SURFACE_CROSSING_PROGRESS).powi(2))
                } else {
                    self.initial_compactness()
                        * END_RADIUS_RS.powf(
                            (progress - SURFACE_CROSSING_PROGRESS)
                                / (1.0 - SURFACE_CROSSING_PROGRESS),
                        )
                }
            }
            Clock::ProperTime => {
                // Invert remaining time rather than total time; keep the
                // near-horizon endpoint accurate even when tau rounds to t_ff.
                let end_delta = 2.0 * cutoff.sqrt().asin();
                let target = PI * (1.0 - progress) + delta_minus_sin(end_delta) * progress;
                let (mut low, mut high) = (end_delta, PI);
                for _ in 0..80 {
                    let mid = (low + high) / 2.0;
                    if delta_minus_sin(mid) < target {
                        low = mid;
                    } else {
                        high = mid;
                    }
                }
                ((low + high) / 4.0).sin().powi(2)
            }
        };
        Ok(self.at_scale(if progress == 0.0 {
            1.0
        } else if progress == 1.0 {
            cutoff
        } else {
            scale
        }))
    }

    /// Convert dimensionless radius `R/R0` to presentation progress, clamped to `0..=1`.
    pub fn progress_at_scale(self, scale: f64, clock: Clock) -> f64 {
        match clock {
            Clock::LogRadius => {
                if scale >= self.initial_compactness() {
                    SURFACE_CROSSING_PROGRESS
                        * (scale.ln() / self.initial_compactness().ln()).sqrt()
                } else {
                    SURFACE_CROSSING_PROGRESS
                        + (1.0 - SURFACE_CROSSING_PROGRESS)
                            * (scale / self.initial_compactness()).ln()
                            / END_RADIUS_RS.ln()
                }
            }
            Clock::ProperTime => {
                let end = self.at_scale(END_RADIUS_RS * self.initial_compactness());
                self.at_scale(scale).proper_time_s / end.proper_time_s
            }
        }
        .clamp(0.0, 1.0)
    }
}

fn delta_minus_sin(delta: f64) -> f64 {
    if delta.abs() < 0.1 {
        let x2 = delta * delta;
        delta * x2 / 6.0 * (1.0 - x2 / 20.0 * (1.0 - x2 / 42.0 * (1.0 - x2 / 72.0)))
    } else {
        delta - delta.sin()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Mapping from presentation progress to points on the same physical trajectory.
pub enum Clock {
    /// Logarithmic radius, which makes the near-horizon phase visible.
    LogRadius,
    /// Uniform comoving proper time; most solar-analogue collapse occurs near the end.
    ProperTime,
}

#[derive(Clone, Copy, Debug)]
/// Physical state and derived diagnostics at one point in the collapse.
pub struct Snapshot {
    /// Oppenheimer–Snyder conformal parameter, in radians.
    pub eta: f64,
    /// Surface radius divided by initial radius, `R/R0`.
    pub scale: f64,
    /// Elapsed comoving surface proper time, in seconds.
    pub proper_time_s: f64,
    /// Analytic proper time remaining to the zero-radius idealization, in seconds.
    pub remaining_s: f64,
    /// Surface areal radius, in metres.
    pub radius_m: f64,
    /// Instantaneous compactness `Rs/R`.
    pub compactness: f64,
    /// Homogeneous density, in kg/m³.
    pub density_kg_m3: f64,
    /// dR/dtau for AREAL radius. Not a local observer's measured speed.
    pub areal_rate_m_s: f64,
    /// Interior outgoing null ray, then Rs in the Schwarzschild exterior.
    pub event_horizon_m: Option<f64>,
    /// E_infinity/E_emitted for an outward RADIAL photon from the moving surface.
    /// None means it cannot escape. This is not a full distant-observer image.
    pub radial_photon_shift: Option<f64>,
    /// Fraction of Misner–Sharp gravitational mass in locally trapped shells.
    /// Fraction of Misner–Sharp gravitational mass in locally trapped shells.
    pub trapped_mass_fraction: f64,
}

#[derive(Debug)]
/// Stateful, seekable playback of one built-in homogeneous-dust collapse.
///
/// Create it with [`StellarCollapse::new`], then advance it with
/// [`StellarCollapse::step`] or move it with [`StellarCollapse::seek`].
pub struct StellarCollapse {
    /// Initial-condition preset used by this model.
    pub preset: Preset,
    /// Presentation clock used to map progress to the physical trajectory.
    pub clock: Clock,
    /// Whether playback is currently paused.
    pub paused: bool,
    /// Playback speed multiplier; must remain finite and positive when stepping.
    pub speed: f64,
    progress: f64,
    snapshot: Snapshot,
}

impl Default for StellarCollapse {
    fn default() -> Self {
        Self::new(Preset::Sun)
    }
}

impl StellarCollapse {
    /// Create a paused model at the initial state for `preset`.
    pub fn new(preset: Preset) -> Self {
        Self {
            preset,
            clock: Clock::LogRadius,
            paused: true,
            speed: 1.0,
            progress: 0.0,
            snapshot: preset.parameters().sample(0.0, Clock::LogRadius).unwrap(),
        }
    }
    /// Return the physical parameters associated with the active preset.
    pub fn parameters(&self) -> Parameters {
        self.preset.parameters()
    }
    /// Copy the most recently sampled physical state and diagnostics.
    pub fn snapshot(&self) -> Snapshot {
        self.snapshot
    }
    /// Current presentation progress in the inclusive range `0..=1`.
    pub fn progress(&self) -> f64 {
        self.progress
    }
    /// Whether playback has reached its finite presentation endpoint.
    pub fn finished(&self) -> bool {
        self.progress >= 1.0
    }
    /// Seek to progress, updating state atomically; invalid progress leaves it unchanged.
    pub fn seek(&mut self, progress: f64) -> Result<(), &'static str> {
        let snapshot = self.parameters().sample(progress, self.clock)?;
        self.progress = progress;
        self.snapshot = snapshot;
        if self.finished() {
            self.paused = true;
        }
        Ok(())
    }
    /// Advance by `dt` wall-clock seconds scaled by [`Self::speed`].
    /// Returns an error for non-positive or non-finite time step or speed.
    pub fn step(&mut self, dt: f64) -> Result<(), &'static str> {
        if !dt.is_finite() || dt <= 0.0 || !self.speed.is_finite() || self.speed <= 0.0 {
            return Err("Playback timestep and speed must be finite and positive");
        }
        self.seek((self.progress + dt * self.speed / PRESENTATION_SECONDS).min(1.0))
    }
    /// Switch presentation clocks while preserving the current physical radius.
    pub fn toggle_clock(&mut self) {
        self.clock = match self.clock {
            Clock::LogRadius => Clock::ProperTime,
            Clock::ProperTime => Clock::LogRadius,
        };
        // Preserve the physical state while switching presentation clocks.
        self.progress = self
            .parameters()
            .progress_at_scale(self.snapshot.scale, self.clock);
    }

    /// Jump to surface horizon crossing and pause playback.
    pub fn seek_horizon(&mut self) {
        self.snapshot = self.parameters().crossing();
        self.progress = self
            .parameters()
            .progress_at_scale(self.snapshot.scale, self.clock);
        self.paused = true;
    }
}

/// Write a deterministic trajectory CSV without opening the graphics application.
///
/// `samples` must be between 2 and 1,000,000. Rows contain sampled physical
/// state and horizon, photon-shift, and trapped-mass diagnostics.
///
/// # Example
/// ```no_run
/// use stellar_collapse::stellar::{write_csv, Preset};
/// let file = std::fs::File::create("solar.csv")?;
/// write_csv(file, Preset::Sun, 2_001)?;
/// # Ok::<(), std::io::Error>(())
/// ```
pub fn write_csv(mut writer: impl Write, preset: Preset, samples: usize) -> io::Result<()> {
    if !(2..=1_000_000).contains(&samples) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "samples must be between 2 and 1000000",
        ));
    }
    writeln!(
        writer,
        "progress,eta_rad,proper_time_s,remaining_to_singularity_s,mass_kg,surface_radius_m,Rs_m,compactness,density_kg_m3,areal_rate_m_s,event_horizon_m,radial_photon_shift,trapped_mass_fraction"
    )?;
    let p = preset.parameters();
    for i in 0..samples {
        let progress = i as f64 / (samples - 1) as f64;
        let s = p
            .sample(progress, Clock::LogRadius)
            .map_err(io::Error::other)?;
        writeln!(
            writer,
            "{progress:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{:.16e},{},{},{:.16e}",
            s.eta,
            s.proper_time_s,
            s.remaining_s,
            p.mass_kg(),
            s.radius_m,
            p.schwarzschild_radius_m(),
            s.compactness,
            s.density_kg_m3,
            s.areal_rate_m_s,
            s.event_horizon_m
                .map(|v| format!("{v:.16e}"))
                .unwrap_or_default(),
            s.radial_photon_shift
                .map(|v| format!("{v:.16e}"))
                .unwrap_or_default(),
            s.trapped_mass_fraction
        )?;
    }
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn close(a: f64, b: f64, tolerance: f64) {
        assert!((a - b).abs() <= tolerance, "{a:e} != {b:e}");
    }

    #[test]
    fn solar_scales_match_independent_reference_values() {
        let p = Preset::Sun.parameters();
        close(p.schwarzschild_radius_m(), 2953.339382066879, 1e-8);
        // Independently evaluated with 45-digit Decimal arithmetic using
        // t_ff = sqrt(3 pi / (32 G rho_initial)).
        close(p.free_fall_seconds(), 1769.1941750504293, 1e-9);
        close(p.density_at_radius(SOLAR_RADIUS), 1409.8224559, 0.001);
        // Near-horizon remaining proper time is ~2 Rs/(3c) in weakly bound collapse.
        close(
            p.crossing().remaining_s / (2.0 * p.schwarzschild_radius_m() / (3.0 * C)),
            1.0,
            2e-6,
        );
    }

    #[test]
    fn invalid_physical_scales_and_progress_are_rejected() {
        for value in [f64::NAN, f64::INFINITY, -1.0, 0.0] {
            assert!(Parameters::new(value, SOLAR_RADIUS).is_err());
            assert!(Parameters::new(SOLAR_MASS, value).is_err());
        }
        assert!(Parameters::new(SOLAR_MASS, 1000.0).is_err());
        assert!(Parameters::new(1e300, 1e308).is_err());
        for progress in [f64::NAN, -0.1, 1.1] {
            assert!(
                Preset::Sun
                    .parameters()
                    .sample(progress, Clock::LogRadius)
                    .is_err()
            );
        }
    }

    #[test]
    fn every_preset_conserves_mass_and_has_ordered_homologous_shells() {
        for preset in Preset::ALL {
            let p = preset.parameters();
            let mut previous_radius = f64::INFINITY;
            let mut previous_time = -1.0;
            let mut previous_remaining = f64::INFINITY;
            for i in 0..=1000 {
                let s = p.sample(i as f64 / 1000.0, Clock::LogRadius).unwrap();
                assert!(s.radius_m <= previous_radius && s.proper_time_s >= previous_time);
                assert!(s.remaining_s < previous_remaining);
                close(
                    4.0 * PI / 3.0 * s.density_kg_m3 * s.radius_m.powi(3) / p.mass_kg(),
                    1.0,
                    2e-14,
                );
                let mut last = 0.0;
                for j in 1..=16 {
                    let fraction = (j as f64 / 16.0).cbrt();
                    let r = s.radius_m * fraction;
                    assert!(r > last);
                    close((r / p.initial_radius_m() / fraction) / s.scale, 1.0, 1e-14);
                    last = r;
                }
                previous_radius = s.radius_m;
                previous_time = s.proper_time_s;
                previous_remaining = s.remaining_s;
            }
        }
    }

    #[test]
    fn event_horizon_is_an_outgoing_interior_null_ray_before_surface_crossing() {
        for preset in Preset::ALL {
            let p = preset.parameters();
            let chi0 = p.initial_compactness().sqrt().asin();
            let eta_h = PI - 2.0 * chi0;
            for fraction in [0.1, 0.4, 0.9] {
                let eta = eta_h - chi0 + fraction * chi0;
                let s = p.at_scale((eta / 2.0).cos().powi(2));
                let chi = (s.event_horizon_m.unwrap() / s.radius_m * chi0.sin()).asin();
                close(chi, eta - eta_h + chi0, 2e-15);
                assert!(s.event_horizon_m.unwrap() < s.radius_m);
                assert!(s.compactness < 1.0);
            }
            close(
                p.crossing().event_horizon_m.unwrap() / p.schwarzschild_radius_m(),
                1.0,
                1e-14,
            );
            let after = p.at_scale(p.initial_compactness() * 0.5);
            close(
                after.event_horizon_m.unwrap(),
                p.schwarzschild_radius_m(),
                1e-10,
            );
            assert!(after.radial_photon_shift.is_none());
        }
    }

    #[test]
    fn physical_time_derivative_and_free_fall_energy_match_the_surface_geodesic() {
        let p = Preset::Core.parameters();
        for eta in [0.2_f64, 1.0, 2.0, 2.8] {
            let h = 1e-5;
            let s = p.at_scale((eta / 2.0).cos().powi(2));
            let left = p.at_scale(((eta - h) / 2.0).cos().powi(2));
            let right = p.at_scale(((eta + h) / 2.0).cos().powi(2));
            let derivative =
                (right.radius_m - left.radius_m) / (right.proper_time_s - left.proper_time_s);
            close(derivative / s.areal_rate_m_s, 1.0, 2e-8);
            let residual = (s.areal_rate_m_s.powi(2) / 2.0 - G * p.mass_kg() / s.radius_m
                + G * p.mass_kg() / p.initial_radius_m())
                / (G * p.mass_kg() / s.radius_m);
            close(residual, 0.0, 1e-14);
        }
    }

    #[test]
    fn uniform_clock_and_logarithmic_clock_describe_the_same_physics() {
        for preset in Preset::ALL {
            let p = preset.parameters();
            let end = p.sample(1.0, Clock::ProperTime).unwrap();
            for progress in [0.0, 0.25, 0.5, 0.9, 1.0] {
                let s = p.sample(progress, Clock::ProperTime).unwrap();
                close(s.proper_time_s / end.proper_time_s, progress, 2e-15);
                let q = p.progress_at_scale(s.scale, Clock::LogRadius);
                let log = p.sample(q, Clock::LogRadius).unwrap();
                close(log.radius_m / s.radius_m, 1.0, 1e-13);
            }
        }
    }

    #[test]
    fn playback_is_frame_independent_seekable_and_rejects_invalid_updates_atomically() {
        let mut a = StellarCollapse::default();
        let mut b = StellarCollapse::default();
        for _ in 0..1200 {
            a.step(0.01).unwrap();
        }
        for _ in 0..120 {
            b.step(0.1).unwrap();
        }
        close(a.snapshot().radius_m / b.snapshot().radius_m, 1.0, 1e-12);
        let before = a.progress();
        assert!(a.step(f64::NAN).is_err());
        assert!(a.seek(-0.1).is_err());
        assert_eq!(a.progress(), before);
        a.seek(1.0).unwrap();
        assert!(a.finished() && a.paused);
        a.seek(0.0).unwrap();
        assert_eq!(a.snapshot().scale, 1.0);
        a.seek(0.5).unwrap();
        let before = a.snapshot().radius_m;
        a.toggle_clock();
        close(a.snapshot().radius_m, before, 0.0);
        a.step(0.002).unwrap();
        assert!(a.snapshot().radius_m < before);
    }

    #[test]
    fn radial_photon_energy_has_static_limit_and_fades_to_zero_at_horizon() {
        let p = Preset::Core.parameters();
        let start = p.sample(0.0, Clock::LogRadius).unwrap();
        close(
            start.radial_photon_shift.unwrap(),
            (1.0 - p.initial_compactness()).sqrt(),
            1e-15,
        );
        let mut previous = 1.0;
        for factor in [10.0, 3.0, 1.1, 1.001] {
            let s = p.at_scale(factor * p.initial_compactness());
            let g = s.radial_photon_shift.unwrap();
            assert!(g > 0.0 && g < previous);
            previous = g;
        }
        assert!(previous < 0.001);
    }

    #[test]
    fn csv_is_deterministic_and_uses_missing_values_for_non_escaping_photons() {
        let mut a = Vec::new();
        let mut b = Vec::new();
        write_csv(&mut a, Preset::Sun, 21).unwrap();
        write_csv(&mut b, Preset::Sun, 21).unwrap();
        assert_eq!(a, b);
        let text = String::from_utf8(a).unwrap();
        assert_eq!(text.lines().count(), 22);
        assert!(text.lines().all(|line| line.split(',').count() == 13));
        assert_eq!(text.lines().last().unwrap().split(',').nth(11), Some(""));
        assert!(write_csv(Vec::new(), Preset::Sun, 1).is_err());
    }

    #[test]
    fn event_horizon_birth_and_locally_trapped_shells_are_distinct() {
        let p = Preset::Sun.parameters();
        let birth = p.event_horizon_birth().unwrap();
        // The horizon starts at the center before the surface is trapped.
        assert!(birth.compactness < 1.0);
        assert_eq!(birth.trapped_mass_fraction, 0.0);
        assert!(birth.event_horizon_m.unwrap_or(0.0).abs() < 1e-7);
        let inside = p.at_scale(p.initial_compactness() / 4.0);
        close(inside.trapped_mass_fraction, 0.875, 1e-15);
        // Initial compactness > 3/4 already contains an event horizon.
        let compact = Parameters::new(SOLAR_MASS, p.schwarzschild_radius_m() / 0.9).unwrap();
        assert!(compact.event_horizon_birth().is_none());
        let start = compact.sample(0.0, Clock::LogRadius).unwrap();
        assert!(start.event_horizon_m.is_some());
        assert_eq!(start.trapped_mass_fraction, 0.0);
    }

    #[test]
    fn exact_horizon_seek_and_presentation_end_are_stable_across_presets() {
        for preset in Preset::ALL {
            let mut model = StellarCollapse::new(preset);
            model.seek_horizon();
            assert_eq!(model.snapshot().compactness, 1.0);
            close(model.progress(), SURFACE_CROSSING_PROGRESS, 2e-15);
            assert!(model.snapshot().radial_photon_shift.is_none());
            assert!(model.paused);
            model.seek(0.0).unwrap();
            model.step(PRESENTATION_SECONDS).unwrap();
            assert!(model.finished() && model.paused);
            close(
                model.snapshot().radius_m / model.parameters().schwarzschild_radius_m(),
                END_RADIUS_RS,
                1e-15,
            );
            let remaining = model.snapshot().remaining_s;
            assert!(remaining > 0.0 && remaining < model.parameters().crossing().remaining_s);
            model.speed = f64::INFINITY;
            assert!(model.step(0.01).is_err());
            assert_eq!(model.snapshot().remaining_s, remaining);
        }
    }
}
