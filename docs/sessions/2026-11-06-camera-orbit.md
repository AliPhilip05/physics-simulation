# Orbit camera for relativistic collapse — November 6, 2026

## Result

Mode `4` now has a persistent orbit camera. Drag with the left mouse button to
rotate in azimuth and elevation, use A/D or left/right to orbit, W/S or
up/down to tilt, and the mouse wheel to zoom. `C` resets only the camera; `R`
resets the collapse and camera. The HUD reports camera azimuth, elevation, and
distance. The deterministic background star field now surrounds the scene, so
an orbit remains visually legible through a full turn.

The star is rendered as a full 3D sphere with a procedural granulated surface
texture and scaled by the analytic surface radius. After horizon crossing,
the surface fades behind a 3D black horizon while a photon-sphere marker and
animated disk emerge in the same scene. Camera orbit remains active throughout.
Mode `5` still opens the separate ray-traced Schwarzschild image.

The 3D camera is a rendering control only. The underlying model is still the
analytic Oppenheimer–Snyder homogeneous pressureless sphere, evolving in
comoving proper time at initial compactness `2GM/(R0 c²) = 0.10`. Its surface
shrinks to `Rs`; after crossing, the stellar surface fades behind a 3D
Schwarzschild-scale horizon. The disk's color motion and growth are visual
styling, not a simulated accretion flow. No 3D fluid, rotating-star dynamics,
or photon propagation from the collapsing surface was added. Mode `5` remains
available as the standalone ray-traced black-hole image.

## Verification

- `cargo fmt --check`, `cargo build --locked --offline`,
  `cargo clippy --locked --offline -- -D warnings`, and `git diff --check`
  passed.
- The visual review window still may show a stale build; inspect the textured
  star, drag orbit, keyboard controls, wheel zoom, reset, resize, horizon
  crossing, black-hole transition, and final 3D disk on the target desktop.
- Confirm camera changes never advance or alter the physical collapse state.
- The project README is learner-owned; update its control summary in your own
  words when convenient.
