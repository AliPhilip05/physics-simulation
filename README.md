# Physics simulations

Computational physics experiments in Rust. The repository is a Cargo workspace;
its default application is [Stellar Collapse](stellar-collapse/README.md).

```sh
cargo run --locked
```

The stellar application includes analytic relativistic dust collapse, Newtonian
material boundaries, a three-dimensional particle model, and a separate
Schwarzschild ray-traced black-hole view. See the project's
[scientific presentation notes](stellar-collapse/docs/scientific-presentation.md)
for assumptions, diagnostics, figure exports, and references.

Each simulation keeps its code, documentation, and assets in its own directory.
