# Scientific model and presentation review

The scientific presentation applies to modes 1/4 (physical-units dust), 2
(Newtonian shells), 3 (particles), and 6 (compact analytic dust). Mode 5, the
standalone Schwarzschild optics view, retains its existing renderer and layout.

## Model boundaries

| View | Model and units | What the evidence establishes | Limits |
| --- | --- | --- | --- |
| 1 / 4 | Exact homogeneous Oppenheimer–Snyder dust; SI state in `f64` | Parametric surface motion, comoving proper time, density evolution, interior event-horizon generator, and radial-photon energy shifts | Not a numerical Einstein solver or a realistic stellar interior; no pressure, equation of state, fusion, rotation, or radiation transport |
| 2 | Spherical Newtonian material boundaries; G = M = R₀ = 1 | Velocity-Verlet convergence against an analytic pressureless trajectory and per-boundary specific-energy drift | The surface cutoff at 0.25 R₀ is numerical, not a horizon; no relativistic causality |
| 3 | Equal-mass Newtonian particles with fixed Plummer softening | Particle motion, conservation diagnostics, common-time timestep comparison, and finite-particle sensitivity | Collisionless point tracers, not a fluid star; the largest particle count is a finite reference, not a continuum solution |
| 6 | Compact Oppenheimer–Snyder benchmark; dimensionless initial compactness 0.1 | Surface contraction and surface crossing in proper time at stated normalized scales | No physical stellar mass or radius is assigned; the display stops at a finite radius |

The analytic interior, surface matching, density, and proper-time relations are
consistent with the formulation in [Staley et al., section 2.1](https://arxiv.org/pdf/1109.0546).
Matching a radius trajectory alone does not establish relativistic causality;
the interior horizon calculation and the observer/time convention matter.

The solar analogue is explicitly hypothetical. The adopted mass and radius
produce Rs ≈ 2.95334 km and a pressureless free-fall time ≈ 1769.19 s. These are
results for an unsupported uniform sphere, not the natural fate of the Sun.

The three-dimensional sphere is an **areal-radius diagram**, not an isometric
embedding of the curved spatial interior or a received-light image. Surface
color, granulation, limb shading, and the optional disk are illustrative.
A nonrotating spherical dust solution does not generate an accretion disk.
Higher rendering resolution does not add missing physical processes.

## Figure organization

The application separates model parameters, physical state, the spatial view,
and diagnostic plots. Axis labels state the quantity and units or normalization.
Figure panels use lowercase letter identifiers, a bundled sans-serif typeface,
and separate text areas. Curves use blue/orange with solid/dashed distinctions,
so interpretation does not depend on color alone. These choices follow the
[AAS graphics guide](https://journals.aas.org/graphics-guide/) and the
[Nature figure specifications](https://research-figure-guide.nature.com/figures/preparing-figures-our-specifications/).
They improve scientific readability; they are not a claim of journal acceptance.

The physical-units view plots radius against **comoving proper time**, with a
separate logarithmic final-approach plot against time remaining to singularity.
Animation progress is confined to the playback control. Switching playback
clocks leaves physical curve coordinates unchanged.

The particle-history ordinate uses the fixed initial outer radius R₀. It is
not renormalized when older samples leave the rolling history window. The
shape ratio is distinguished by its dashed curve and separate legend entry.

At smaller window sizes, the scientific canvas scales as a unit to preserve
panel separation. Parameters and status text stay within their own panels.
Native pixel density is accounted for in the three-dimensional viewport and
font rasterization. A window near 1440 × 900 logical pixels is convenient for
interactive work; exports do not depend on the desktop window resolution.

## Native detail and exports

The stellar texture is generated at **2048 × 1024**, with a correctly mapped
longitude seam and a denser sphere mesh. Newtonian material boundaries use
192-segment circles, avoiding a visibly polygonal outline in large figures.
The standalone black-hole image is intentionally unchanged.

**F12** pauses the active scientific simulation and re-renders its current view
at **3840 × 2400** pixels. This is a new GPU render, not an enlargement of a
small screenshot. PNG files are lossless RGBA with 300-dpi physical-size
metadata. Pixel dimensions, rather than the DPI label alone, determine usable
print detail. The exports include a text sidecar recording the model and state.

In modes 1/4, F12 also exports an editable **SVG** of the physical diagnostic
curves and a deterministic **CSV** trajectory. The SVG keeps text, curves,
axes, and the horizon reference as vector objects. Native images are preferable
to interpolation for preserving detail, as noted in the
[Nature image-resolution guidance](https://research-figure-guide.nature.com/figures/preparing-figures-our-specifications/#image-resolution).

Development exports are written under `stellar-collapse/output/` with unique
names. Export notifications are omitted from the figure itself. Generated
figures and build directories are ignored by Git; source assets and their
font license are retained.

## Verification

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --bins
```

The existing scientific regressions cover the Newtonian and geodesic
convergence studies, conservation checks, exact dust reference scales, horizon
motion, and invalid-input behavior. Figure regressions additionally verify PNG
row orientation, physical-resolution metadata and provenance, and the
independence of physical plot coordinates from the playback clock.

Visual checks cover every reformatted mode, the initial and evolved states,
smaller windows, and the exported PNGs. They are required in addition to build
and numerical checks: numerical correctness alone cannot detect overlapping
words or clipped legends.
