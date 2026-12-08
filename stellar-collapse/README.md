# Stellar Collapse

An interactive Rust application for inspecting idealized gravitational
collapse, with separate analytic, Newtonian, particle, and optical models.
Physical calculations use `f64`; drawing converts values to `f32`.

The solar preset is a hypothetical unsupported uniform sphere. It is not a
prediction that the real Sun will become a black hole. The models omit pressure
support, nuclear evolution, and realistic radiation transport.

## Run

From the repository root or this directory:

```sh
cargo run --locked
```

The default opens a paused physical-units dust model. Press **Space** to run.
A desktop session is required. `cargo run --release --locked` improves rendering
and ray-tracing speed. The root workspace lockfile controls dependency versions.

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
| + / −, in physical dust | Adjust playback speed |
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

## Figures and data

F12 exports go to `stellar-collapse/output/` during development, with unique
filenames. The PNG is rendered at 3840 × 2400 independently of window size,
with lossless pixels, 300-dpi metadata, and a model/state text sidecar.
The physical-units dust view also exports editable SVG diagnostic curves and
CSV samples. Export notices do not appear in the figure.

A 2048 × 1024 procedural texture and denser surface geometry preserve stellar
detail in large figures. Newtonian circle outlines use 192 segments. Native
rendering quality is distinct from the accuracy of the physical model.

The CSV report can be reproduced without opening a window:

```sh
cargo run --locked --bin collapse_report -- --preset sun --samples 2001 --output solar.csv
cargo run --locked --bin collapse_report -- --preset core --samples 2001 --output core.csv
cargo run --locked --bin collapse_report -- --preset massive --samples 2001 --output massive.csv
```

## Validation

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --bins
```

Review the numerical evidence and the desktop/exported figures separately.
Scientific tests cover analytic reference values, horizon behavior, conservation,
convergence studies, deterministic sampling, and figure-export integrity.
The [detailed collapse guide](docs/collapse-lab.md) records equations and units;
older session notes under `docs/sessions/` document the project's development.

## Source organization

`src/stellar.rs`, `simulation.rs`, `nbody.rs`, and `relativity.rs` contain the
physical models. `src/blackhole.rs` contains the optical model. The `view*`
modules render them; `presentation.rs` and `typography.rs` provide the common
scientific layout. `figures.rs` provides physical plot coordinates and exports.
Bundled Source Sans 3 fonts retain their [open font license](assets/fonts/LICENSE.md).
