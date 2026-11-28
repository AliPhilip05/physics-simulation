# Physical star-to-black-hole lab — November 28, 2026

## Follow-up: fully orbitable 3D sequence

The user's subsequent request, "3d", replaces the fixed-camera exterior
crossfade described in the original checkpoint below. Mode 4 now keeps the
same orbit camera for the luminous star, surface crossing, black 3D horizon,
and emerging triangulated disk. Orbit, tilt, and zoom remain available while
paused and at the final endpoint; no static image replaces the 3D scene.
Mode 5 is still the separate calculated Schwarzschild light-bending image.

The illustrative disk spans 3–10 Rs. Procedural radial bands and filaments
depend on presentation progress, preserving deterministic pause/seek behavior.
The automatic camera scale expands to accommodate the full annulus. The teal
silhouette is a horizon marker, not a calculated photon ring. This 3D geometry
does not apply relativistic light bending; its scientific label says so.

The visual check exposed Macroquad's default 5,000-index per-draw limit clipping
the annulus. Startup now reserves 16,384 vertices and 65,536 indices per draw,
covering the complete 4,257-vertex / 24,576-index disk mesh. Lint, build, and
all 42 existing scientific regression tests pass. Desktop review checked the
black-hole scene at multiple viewing elevations with the physical state paused.

The original delivery record below is retained as history. See the updated
[guide](../collapse-lab.md) for current controls and rendering assumptions.

## Delivered

The user explicitly requested implementation beyond the mentoring exercises,
then requested GitHub publication and clarified that a bright star must
visibly shrink and transition into the black-hole appearance from mode 5.

The default window and mode 4 (alias 1) now provide that sequence. A bright
procedural 3D star contracts on an exact Oppenheimer-Snyder dust worldline,
reddens, crosses its horizon, and blends into the same cached ray-traced
Schwarzschild exterior as mode 5. The background worker starts before collapse
so image generation does not block controls. The original compact dimensionless
experiment and orbit camera remain available in mode 6. Existing uncommitted
camera and adaptive ray-tracing improvements were preserved and integrated.

New physical models include a hypothetical solar analogue, a 10-solar-mass
unsupported core, and a 30-solar-mass dust sphere. The UI includes physical
clocks, units, radius, density, compactness, radial-photon energy, an interior
horizon/shell diagram, two presentation clocks, speed adjustment, seek/step,
exact horizon seek, reset, and numerical exports. The headless report binary
can reproduce measurements without a desktop.

The [model and controls guide](../collapse-lab.md) records equations, units,
assumptions, constants, sources, and reproduction commands. The learner-owned
README has not been rewritten; suggested updates are listed in the guide.

## Numerical and build verification

- `cargo fmt --check`, all-target Clippy with warnings denied, `cargo test
  --locked`, `cargo build --locked --bins`, and `git diff --check` passed.
- 42 tests pass: 11 physical-units model tests and 31 existing numerical,
  relativistic, particle, and ray-tracing tests. The legacy cutoff now commits
  its exact declared endpoint instead of retaining inverse-solution roundoff;
  its previously failing equality test passes.
- Separately evaluated 45-digit Decimal references give solar free-fall time
  1769.19417505042927309130117467550502913436704 s and Schwarzschild radius
  2953.33938206687855809652338788162925625587142 m for the adopted constants.
- Exported 2,001 rows for every preset and independently parsed the CSV with
  Python's standard library. Each trajectory has strictly decreasing radius,
  nondecreasing proper time, strictly positive time remaining, final
  compactness 5, and final locally trapped gravitational-mass fraction
  0.9105572809000084. Maximum relative residual in `4 pi rho R^3 / (3 M) - 1`:

| Preset | Maximum relative mass residual | Free-fall time | Horizon-to-singularity interval |
| --- | --- | --- | --- |
| Solar analogue | 4.44e-16 | 1769.194175050 s | 6.567528223e-6 s |
| 10-solar-mass core | 3.33e-16 | 0.158425242 s | 6.587018923e-5 s |
| 30-solar-mass dust star | 4.44e-16 | 10214.447332141 s | 1.970263485e-4 s |

These are analytic-model invariants and regression checks, not numerical
convergence evidence for a hydrodynamic or Einstein-equation solver. Existing
Newtonian and geodesic convergence tests continue to cover their own models.

## Visible verification on macOS / Retina

Opened a native desktop window and inspected the bright initial surface,
contracting surface at 50% presentation progress, exact horizon seek,
post-crossing transition, and completed lensed disk/shadow view. The final
exterior is displayed inside the same lab scene with unchanged physical
diagnostics and an explicit static-camera label.

Verified keyboard play/pause and reset; backward timeline seeking from the
completed exterior restores the contracting luminous surface and pauses;
reset returns the bright full-radius star and zero physical time. Inspected
interior mode and surface mode. Resized the window horizontally and checked
that the physical radius stayed unchanged. Compact plot layout was adjusted
after that check to avoid covering the star in narrower windows.

The initial visual pass caught a high-DPI viewport-coordinate error and
transparent glow spheres hiding the opaque star via depth writes. Corrected
both: the viewport scales logical coordinates by DPI, and the opaque surface
is drawn before its glow.

The desktop export check caught Finder's read-only `/` working directory.
The app now writes to the user's Documents/Stellar Collapse folder outside the
repository, or the repository's output directory when launched with Cargo.
Confirmed a successful 2,001-row export through the visible notification.

CI is configured for locked builds, all-target lint, formatting, tests, and
three preset exports on Linux and macOS. CI does not open a desktop window.

## Scientific scope

The real Sun's natural endpoint is a white dwarf. This lab explicitly removes
all support from a uniform sphere and asks a counterfactual gravity question.
It does not evolve a solar interior, fusion, pressure, neutrinos, rotation,
supernova ejecta, or magnetic fields. All presets obey these dust assumptions.

The disk is an illustrative external emitter in the static exterior image;
it is not created by the spherical nonrotating collapse equations. The visual
handoff is a labeled transition from a comoving diagram to static ray tracing,
not a calculation of photons through time-dependent collapsing matter. A
distant observer would not receive surface crossing at finite Schwarzschild
time. Default playback expands the final microseconds for inspection. Physical
evolution stops at 0.2 Rs before the singularity.
