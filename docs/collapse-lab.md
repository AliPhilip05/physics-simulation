# Physical collapse lab

Run `cargo run --locked` (or `cargo run --release --locked` for faster ray
tracing). The default window starts paused on a bright, textured solar analogue.
Press **Space** to watch it contract, redden, cross its horizon, and reveal a
**fully orbitable 3D black hole and glowing disk**. The same camera works before
and after collapse. Mode **4**, and its alias **1**, return to this full sequence.
Mode **5** separately computes a lensed Schwarzschild image. No images need downloading.

This is a substantial end-to-end educational milestone, not a claim that four
months of research or realistic stellar-evolution modeling have been completed.
The real Sun cannot naturally form a black hole: it becomes a white dwarf.
The solar preset asks what a solar-mass, solar-radius *uniform dust sphere*
would do if all pressure support were removed at once. The other presets also
start from unsupported dust, not from a stellar-evolution calculation.

## Controls

| Input | Action |
| --- | --- |
| Space | Play/pause; final state stays stopped until reset or seek backward |
| R | Reset the selected preset, physical clock, camera, and surface view; pause |
| P | Cycle solar analogue, 10-solar-mass core, 30-solar-mass dust star; pause |
| T | Toggle logarithmic-radius playback / uniform proper-time playback, preserving physical state |
| + / - | Double / halve playback speed, from 0.125x to 16x |
| Timeline click/drag | Seek; pauses the run |
| J / K | Step backward / forward by 0.5% of the presentation timeline; pause |
| B | Seek exactly to surface horizon crossing; pause |
| H | Toggle interior shell/horizon diagram, including after surface crossing |
| Z | Toggle automatic camera scale / fixed initial scale |
| Left drag / wheel | Orbit / zoom the star, black hole, and disk at every stage |
| A/D, W/S, arrows | Orbit / tilt the 3D camera while the pointer is over the scene |
| C | Reset only the camera |
| E | Export 2,001 deterministic samples as a timestamped CSV |
| 1 or 4 | Bright star through collapse to orbitable 3D black hole and disk |
| 2 | Earlier Newtonian spherical material-boundary model |
| 3 | Earlier softened Newtonian particle model |
| 5 | Standalone Schwarzschild ray-traced exterior and inclination controls |
| 6 | Earlier dimensionless compact dust / orbit-camera experiment |
| Escape | Close |

A window of at least about 1,100 x 720 logical pixels is recommended; the
default is 1,360 x 900. Smaller windows omit secondary readouts. Retina rendering
uses physical pixels for the 3D viewport and logical pixels for the HUD.

CSV files go to `output/` when launched from the repository. When launched as
a macOS app with a different working directory, they go to
`~/Documents/Stellar Collapse/`. Filenames are unique and existing files are not
overwritten by the in-window export. The notification reports the full path.

## Physical scales and exact solution

All physical state is `f64`, in SI units. Rendering alone converts to `f32`.
The independent model lives in `src/stellar.rs`; it imports no graphics API.
Mass denotes the constant gravitational (ADM) mass, not a Euclidean-volume
integral of proper rest mass. The latter differs for a curved interior.

Adopted constants:

| Quantity | Value |
| --- | --- |
| G | 6.67430e-11 m3 kg-1 s-2 |
| c | 299792458 m/s |
| Reference solar mass | 1.98847e30 kg |
| Nominal solar radius | 6.957e8 m |
| Solar analogue | 1 reference solar mass, 1 nominal solar radius |
| Unsupported core | 10 reference solar masses, initial radius 3,000 km |
| Massive dust star | 30 reference solar masses, initial radius 10 nominal solar radii |

The chosen solar mass and G are adopted numerical values, not exact IAU mass
parameters. Derived values below follow these particular constants.

For initial areal radius R0, mass M, and conformal parameter 0 <= eta < pi:

```text
Rs       = 2 G M / c^2
C0       = Rs / R0
A        = sqrt(R0^3 / (2 G M))
a        = R / R0 = cos(eta/2)^2
tau      = (A/2) (eta + sin eta)
tau_ff   = pi A / 2
rho      = 3 M / (4 pi R^3)
dR/dtau  = -sqrt(2 G M (1/R - 1/R0))
```

The surface worldline is a radial timelike geodesic matched to a Schwarzschild
exterior. `dR/dtau` is the rate of change of *areal radius*, not a local
observer's measured velocity; it can exceed c inside the horizon without a
local faster-than-light motion. This exact dust surface trajectory also has
the same radius/proper-time form as the Newtonian pressureless reference.
Agreement of that trajectory alone does not establish relativistic causality.

Interior matter boundaries have fixed enclosed Misner-Sharp gravitational mass
fraction f and areal radius `R f^(1/3)`. They stay ordered and contract
homologously. The visualization uses ten equal gravitational-mass boundaries.
This is not a numerical hydrodynamic shell solver.

For the solar analogue:

| Observable | Value |
| --- | --- |
| Initial radius | 695,700 km |
| Schwarzschild radius | 2.953339382 km |
| Initial compactness | approximately 4.245e-6 |
| Initial density | 1,409.8224559 kg/m3 |
| Proper time to singularity | 1,769.194175050 s (29.48657 minutes) |
| Remaining proper time at surface crossing | 6.567528223 microseconds |

The model **stops at R = 0.2 Rs**, a finite radius inside the horizon. This is a
display endpoint; it is not a singularity, a quantum bounce, or a final stellar
equilibrium. The exterior mass and horizon radius remain fixed.

## Horizon and escaping light

The constant `Rs` reference is not labeled as an event horizon throughout the
pre-collapse star. Instead the model follows the outgoing null generator of
the true event horizon inside the homogeneous dust:

```text
chi0       = asin(sqrt(C0))
eta_h      = pi - 2 chi0
chi_EH     = chi0 + eta - eta_h       (before surface crossing)
R_EH       = R sin(chi_EH) / sin(chi0)
eta_birth  = eta_h - chi0
```

Before `eta_birth` there is no horizon on that comoving slice. After surface
crossing the exterior event horizon stays at Rs. The API can also represent a
horizon that already exists on a highly compact initial slice. In interior
mode, teal marks the horizon and blue marks the constant Rs reference.

For an outward radial photon emitted from the falling surface, the escaping
energy ratio is

```text
E_infinity/E_emit = (1 - Rs/R) /
    (sqrt(1-C0) + sqrt(Rs/R - C0)),    R > Rs.
```

This includes the surface motion as well as the exterior gravitational shift.
The code uses the rationalized form to avoid cancellation near the horizon.
At or inside Rs there is no escaping outward surface photon, represented by
an empty CSV field. This one-ray energy calculation does not model escape
cones, integrated luminosity, spectra, reception times, or a time-dependent
image. Orange/red surface color is visual styling informed by that ratio.

Local trapped shells satisfy `Rs/R * f^(2/3) > 1`. Their gravitational mass
fraction is `1 - (Rs/R)^(-3/2)` after surface crossing, zero beforehand. An
event horizon and a local trapped surface are distinct geometric objects.

## Time, zoom, and the 3D transition

Default playback lasts 48 running wall seconds at 1x. Its dimensionless
progress p maps to

```text
R/R0 = C0^((p/0.8)^2)                    for p <= 0.8
R/R0 = C0 * 0.2^((p-0.8)/0.2)            for p > 0.8
```

This logarithmic-radius presentation deliberately stretches the microsecond
finale into the last 9.6 presentation seconds; it is not uniform physical time.
The surface crosses at 80% of the default timeline. The HUD always shows comoving proper
time and independently calculated time remaining. `T` selects uniform proper
time, for which almost all of a solar-mass object's strong-field collapse
happens in the final presentation frame. Slowdown, pause, seeking, and frame
stepping make that contrast inspectable. Neither clock is a distant observer's
Schwarzschild coordinate time.

Near the endpoint, computing `tau_ff - tau` loses precision. The model instead
uses `delta = pi - eta = 2 asin(sqrt(R/R0))` and a series for
`delta - sin(delta)` to retain the remaining time. Proper-time inversion uses
this remaining-time expression rather than subtracting two large clocks.

Automatic camera scale follows `R0 * (R/R0)^0.9`, with a minimum tied to Rs
that grows from 2.4 Rs to 6 Rs while the illustrative disk appears.
The star therefore visibly contracts while the camera follows across five
orders of magnitude in physical size. `Z` locks the original scale to show the
full contraction; the final horizon then becomes subpixel for a solar start.
The field scale is always displayed. Camera controls do not alter the physics.

After surface crossing, a black 3D sphere marks the horizon and a glowing,
triangulated disk appears from 3 to 10 Rs. A thin teal silhouette marks the
horizon radius; it is not a calculated photon ring or shadow. The same orbit
camera remains active, including while paused and at the final endpoint.
Drag to view the disk from above, the side, or below. Stars in the surrounding
3D background move with the camera. Seeking back restores the luminous star.
Disk emergence and color motion depend on presentation progress, so pausing
freezes them and seeking reverses them. `H` reveals the interior diagram.

The external disk is an **illustrative supplied emitter**, not mass expelled
from the dust sphere or an accretion flow generated by collapse. A perfectly
nonrotating homogeneous dust model does not produce a disk. Mode 4 is a 3D
areal-radius diagram with depth occlusion, not a calculation of curved light
paths or photons through the evolving interior. Mode 5 remains the separate
adaptive RK4 Schwarzschild ray tracer for calculated light bending, disk
lensing, and shadow appearance. It is loaded only when selected; the 3D
sequence no longer waits for or crossfades to a fixed camera image.

## Reproduce the numerical evidence without a window

```sh
cargo run --locked --bin collapse_report -- --help
cargo run --locked --bin collapse_report -- --preset sun --samples 2001 --output solar.csv
cargo run --locked --bin collapse_report -- --preset core --samples 2001 --output core.csv
cargo run --locked --bin collapse_report -- --preset massive --samples 2001 --output massive.csv
```

Omit `--output` to write CSV to stdout; summary messages go to stderr. Each CSV
row contains progress, eta, proper time, independently stable remaining time,
mass, surface radius, Rs, compactness, density, areal-radius rate, event-horizon
radius when present, escaping radial-photon energy ratio when present, and
locally trapped gravitational-mass fraction. Sampling is deterministic and
bounded to 2 through 1,000,000 rows. CLI output paths are explicit and may be
overwritten; invalid argument counts are rejected before opening the file.

Validation commands:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --bins
git diff --check
```

The regression suite checks initial physical scales against separately
evaluated high-precision constants, all presets' monotonic trajectories and
mass conservation, ordered homologous boundaries, the interior null-horizon
generator, finite-difference geodesic rates, surface energy conservation,
photon limits, frame-independent playback, both clocks, invalid-input atomicity,
and deterministic exports. Existing Newtonian convergence and ray-tracing
tests remain in place. CI repeats builds, linting, tests, and exports on macOS
and Linux; it does not claim desktop visual coverage.

## Primary references

- [Oppenheimer and Snyder (1939), On Continued Gravitational Contraction](https://journals.aps.org/pr/abstract/10.1103/PhysRev.56.455).
- [Staley et al. (2011), Oppenheimer-Snyder Collapse in Moving-Puncture Coordinates, section 2.1](https://arxiv.org/pdf/1109.0546), including the matched interior, density, mass and proper-time relations.
- [IAU 2015 Resolution B3](https://www.iau.org/static/resolutions/IAU2015_English.pdf), nominal radius conventions.
- [NASA, Inside a Black Hole](https://www.nasa.gov/podcasts/curious-universe/inside-a-black-hole/), explaining why the Sun cannot naturally become a black hole.

The learner-owned README still describes the early clock checkpoint. Suggested
updates for its owner: current default mode, controls above, links to this guide,
the hypothetical Sun caveat, and the distinction between dust formation and the
static lensed exterior.
