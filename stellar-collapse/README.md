# Stellar Collapse

An interactive Rust application for inspecting idealized gravitational
collapse, with separate analytic, Newtonian, particle, and optical models.
Physical calculations use `f64`; drawing converts values to `f32`.

The solar preset is a hypothetical unsupported uniform sphere. It is not a
prediction that the real Sun will become a black hole. The models omit pressure
support, nuclear evolution, and realistic radiation transport.

## Screenshots

Captured from the desktop application running with
`cargo run --release --locked -p stellar-collapse`. Each image shows a separate
model; the optics view is not the rendered outcome of the dust or particle models.
Click an image to inspect the full-resolution screenshot.

### Physical-units dust collapse — keys 1 / 4

The paused solar analogue at its initial state, with the three-dimensional
areal-radius diagram, physical state, and analytic trajectory plots. Surface
texture and color are illustrative.

![Physical-units dust-collapse view showing the hypothetical solar analogue, SI state values, and surface trajectory plots](docs/images/dust-collapse.jpg)

### Newtonian shells — key 2

Sixteen ordered material boundaries during collapse, alongside the numerical
trajectory, analytic reference, energy drift, and timestep convergence study.

![Newtonian spherical-collapse view paused at t/t0 = 0.332, showing material boundaries, trajectory comparison, and convergence diagnostics](docs/images/newtonian-shells.jpg)

### Particle collapse — key 3

A 64-particle collisionless Newtonian experiment, paused during evolution. The
panels show the spatial distribution, radius and shape history, conservation
diagnostics, and numerical validation.

![Three-dimensional particle-collapse view with 64 particles, radius and shape histories, and conservation and convergence diagnostics](docs/images/particle-collapse.jpg)

### Black-hole optics — key 5

The separate static Schwarzschild ray tracer at a 65-degree viewing inclination,
showing the disk, black-hole shadow, lensed starfield, and light-bending schematic.

![Static Schwarzschild optics view at a 65-degree inclination, showing a luminous disk, black-hole shadow, background stars, and light-bending schematic](docs/images/black-hole-optics.jpg)

### Compact dust benchmark — key 6

The dimensionless analytic benchmark with initial compactness 0.1, paused during
collapse. The surface trajectory is plotted against the Schwarzschild radius.

![Compact relativistic dust benchmark with a three-dimensional sphere, dimensionless state values, and surface and Schwarzschild radius plot](docs/images/compact-dust.jpg)

## Run

From the repository root or this directory:

```sh
cargo run --locked
```

The default opens a paused physical-units dust model. Press **Space** to run.
A desktop session is required. `cargo run --release --locked` improves rendering
and ray-tracing speed. The root workspace lockfile controls dependency versions.
Use stable Rust with edition 2024 support (Rust 1.85 or newer). From the root,
`cargo run --locked -p stellar-collapse` selects this application explicitly.

## Models

| Key | View | Scientific interpretation |
| --- | --- | --- |
| 1 or 4 | Physical-units dust collapse | Exact Oppenheimer–Snyder surface and horizon evolution; three-dimensional areal-radius diagram |
| 2 | Newtonian shells | Ordered material boundaries, velocity Verlet, energy diagnostics, and analytic trajectory comparison |
| 3 | Particle collapse | Three-dimensional collisionless tracers with softened Newtonian gravity; conservation and finite-N studies |
| 5 | Black-hole optics | Separate static Schwarzschild ray tracer; existing appearance and controls preserved |
| 6 | Compact dust benchmark | Dimensionless analytic collapse at initial compactness 0.1 |

The non-optical views share an academic figure layout: model/state sidebar,
separate spatial panel, labeled diagnostic panels, and readable sans-serif
text. See the [scientific presentation review](docs/scientific-presentation.md)
for model boundaries, conventions, sources, and verification details.

## Controls

| Input | Action |
| --- | --- |
| Space | Play / pause |
| R | Reset the active model and pause |
| F12 | Pause and export the current scientific view as a native 3840 × 2400 PNG with state metadata |
| Number keys or scientific-view tabs | Select a model |
| Escape | Close |
| P, in physical dust | Cycle solar analogue, unsupported massive core, and massive dust sphere |
| T, in physical dust | Toggle logarithmic-radius presentation / uniform proper time |
| = / + / −, in physical dust | Adjust playback speed from 0.125× to 16× |
| J / K, in physical dust | Step backward / forward and pause |
| B, in physical dust | Seek exactly to surface horizon crossing |
| Timeline, in physical dust | Seek and pause |
| H, in physical dust | Toggle interior material boundaries and horizon |
| I, in physical dust | Toggle the illustrative disk overlay |
| Z, in physical dust | Toggle fixed / adaptive view scale |
| Drag / arrows, in dust 3D views | Orbit / tilt the camera |
| Wheel / C, in dust 3D views | Zoom / reset camera |
| E, in physical dust | Export the deterministic CSV trajectory |
| A / V / N, in particles | Toggle spherical/oblate start, rotation, or particle count |
| A/D or left/right, in optics | Change the existing ray-traced viewing inclination |

The disk, surface texture, and stellar colors are illustrative. They are not
calculated hydrodynamic or spectral observables. Mode 5 separately computes
light bending; the three-dimensional dust diagram does not.

To inspect collapse around the horizon, press **B** in the physical-units view,
then use **J / K** for small presentation steps. **T** changes the playback clock;
the diagnostic plots retain physical proper-time coordinates. The logarithmic
presentation slows the final approach visually, so equal playback intervals do
not imply equal elapsed physical time. The displayed trajectory ends at a finite
radius before the mathematical singularity.

## Figures and data

F12 exports go to `stellar-collapse/output/` during development, with unique
filenames. The PNG is rendered at 3840 × 2400 independently of window size,
with lossless pixels, 300-dpi metadata, and a model/state text sidecar.
The dpi tag describes print scale; the native pixel dimensions supply the detail.
The physical-units dust view also exports editable SVG diagnostic curves and
CSV samples. Export notices do not appear in the figure.
F12 applies to modes 1/4, 2, 3, and 6; the standalone optics view keeps its own
rendering and controls.

A 2048 × 1024 procedural texture and denser surface geometry preserve stellar
detail in large figures. Newtonian circle outlines use 192 segments. Native
rendering quality is distinct from the accuracy of the physical model.

The CSV report can be reproduced without opening a window:

```sh
cargo run --locked --bin collapse_report -- --preset sun --samples 2001 --output solar.csv
cargo run --locked --bin collapse_report -- --preset core --samples 2001 --output core.csv
cargo run --locked --bin collapse_report -- --preset massive --samples 2001 --output massive.csv
```

Presets are `sun`, `core`, and `massive`; `--samples` accepts 2 through 1,000,000.
Without `--output`, CSV goes to standard output. Rows use logarithmic-radius
sampling: read `proper_time_s` for elapsed physical time. An empty photon-shift
field means the outward surface photon does not escape, rather than a zero shift.
Run `cargo run --locked --bin collapse_report -- --help` for the CLI reference.

## API documentation

Public library functions have concise Rust doc comments that explain their inputs,
results, and intended use. Generate and open the browsable API reference with:

```sh
cargo doc --locked -p stellar-collapse --no-deps --open
```

The longer equations, assumptions, controls, and scientific caveats remain in
[the collapse guide](docs/collapse-lab.md), keeping implementation files focused.

## Validation

```sh
cargo fmt --check
cargo doc --locked -p stellar-collapse --no-deps
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --bins
```

Review the numerical evidence and the desktop/exported figures separately.
Scientific tests cover analytic reference values, horizon behavior, conservation,
convergence studies, deterministic sampling, and figure-export integrity.
GitHub Actions runs these commands on Linux and macOS, then exports all three
physical presets using the headless report tool. Visual review should include
the smaller-window layout, separate axis labels and legends, and the saved PNG.
The [detailed collapse guide](docs/collapse-lab.md) records equations and units;
older session notes under `docs/sessions/` document the project's development.

## Source organization

`src/stellar.rs`, `simulation.rs`, `nbody.rs`, and `relativity.rs` contain the
physical models. `src/blackhole.rs` contains the optical model. The `view*`
modules render them; `presentation.rs` and `typography.rs` provide the common
scientific layout. `figures.rs` provides physical plot coordinates and exports.
Bundled Source Sans 3 fonts retain their [open font license](assets/fonts/LICENSE.md).
