# Physics simulations

Computational physics experiments, with an interactive Rust application for
idealized gravitational collapse. The repository's Cargo workspace currently
contains [Stellar Collapse](stellar-collapse/README.md) as its default member.

## Quick start

Install the stable Rust toolchain with Cargo, then run from the repository root:

```sh
cargo run --locked
```

The application opens paused. Press **Space** to play, **1–6** to select a view
(1 and 4 select the same physical-units model), and **F12** to save a scientific
figure. A graphical desktop is required; use `cargo run --release --locked` for
better interactive performance.

## Simulation and outputs

The stellar application includes analytic relativistic dust collapse, Newtonian
material boundaries, a three-dimensional particle model, and a separate
Schwarzschild ray-traced black-hole view. See the project's
[scientific presentation notes](stellar-collapse/docs/scientific-presentation.md)
for assumptions, diagnostics, figure exports, and references.

The solar analogue assumes all pressure support has been removed; it does not
represent the real Sun's evolutionary fate. Surface colors and the optional disk
are illustrative. The separate optics view computes Schwarzschild light bending.

Scientific views export native 3840 × 2400 PNGs with 300-dpi metadata and a text
record of the model state to `stellar-collapse/output/`. The physical-units dust
view additionally exports SVG diagnostic plots and CSV trajectories.

For data generation without a window or GPU:

```sh
cargo run --locked --bin collapse_report -- --preset sun --samples 2001 --output solar.csv
```

See the [model and controls guide](stellar-collapse/README.md) and
[equations and units](stellar-collapse/docs/collapse-lab.md) for details.

## Repository layout

Each simulation keeps its code, documentation, and assets in its own directory.
The root `Cargo.toml` selects workspace members, and the root `Cargo.lock` pins
their dependencies. `extinction-event/` is a separate work-in-progress directory
and is excluded from Cargo's workspace; the commands above run Stellar Collapse.

## Checks

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --bins
```

GitHub Actions runs these checks on Linux and macOS and generates headless CSV
reports for all three physical presets. Desktop appearance and exported figures
also need visual inspection; numerical tests alone do not verify presentation.
