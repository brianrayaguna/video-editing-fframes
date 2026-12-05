# Geoverum Camera, Smooth Kinematics & Transitions Playbook

Calibrated from full 30 FPS telemetry across the 20-video Geoverum reference corpus (**43,744 frames**) and 1:1 Skia Metal rendering benchmarks.

---

## 1. Single-Take Cartographic Flight & Smoothness Regimes

Across the 20-video corpus (`60–103s` per episode), hard cuts remain deliberate (median `5.0–8.5` cuts; range `0–26`). Geography and visual world shifts perform the narrative work of cuts while camera inertia keeps the viewer spatially oriented:

- **~63.4% Calm Living Creep (`0.25–1.5 px/frame`):** Median camera speed **`0.55 px/frame`** (`P10–P90: 0.27–1.25 px/f`). Even during reading holds, the camera **must never freeze dead-static**: combine continuous slow 3D zoom-in/zoom-out (`4–12%` distance glide per 3s beat), gentle orbital azimuth/elevation sweep (`3–10°`), and subtle `1.00× → 1.07×` multi-plane parallax zoom on 2D cutaways. Hard craft rule: **`camera_always_moving`** forbids `>= 45` consecutive frames (`1.5s`) below `0.05 px/f`.
- **~21.4% Slow Cinematic Drift (`1.0–6.0 px/frame`):** Smooth pans along coastlines, mountain ranges, borders, or moving airliners/ships.
- **~17.6% Fast Geographic Swooshes (`>= 6.0 px/frame`):** Punchy inter-regional flights and logarithmic optical zooms (corpus median swoosh duration **`9.0 frames / 300ms`**, `P10–P90: 3–35f`, long trans-continental sweeps `45f`; `P90` velocity `9.83 px/f`, extreme dives `18.2 px/f`).

### Smoothness & Jerk Ceiling (Zero Robotic Start-Stop)
Measured second-order finite-difference acceleration (`jerk = |a[t] - a[t-1]|`) across all 20 reference videos establishes strict smoothness invariants:
- **Hold-Regime Jerk:** Median **`0.03 px/f²`** (`P10–P90: 0.019–0.031 px/f²`). Hard craft ceiling: **`<= 0.05 px/f²`** (verified by `verify_craft.py` rule `camera_smooth_jerk_hold`).
- **Overall Jerk:** Median `0.055 px/f²`; **Swoosh-Regime Jerk:** Median `0.43 px/f²` (`P10–P90: 0.22–1.03 px/f²`).
- **Swoosh Symmetry (`peak_norm_t`):** Median **`0.471`** — smooth symmetric C1 bell velocity profile rather than jarring snap-starts.

---

## 2. True-3D Drone Physics (`Drone3dRig` + `BakedCameraPath`)

Never drive multi-waypoint camera tours with piecewise `smootherstep01` segments that brake to zero velocity at every intermediate waypoint, and never jump spring stiffness (`omega`) discontinuously across beats:

1. **C1 Fritsch-Carlson Monotonic Cubic Hermite Splines (`eval_spline`):** Interpolate `target[x, y, z]`, `ln(distance)`, `azimuth_deg`, `elevation_deg`, `fov_deg`, `roll_deg`, and `focus_blur` with Fritsch-Carlson tangents so velocity flows continuously through multi-beat tours with zero overshoot on plateaus.
2. **Smooth Spring Stiffness Blending:** Blend `PacingUrgency` angular frequency `omega` (`Contemplative 2.6` ↔ `Gliding 3.4` ↔ `Narrative 4.2` ↔ `Urgent 6.4` ↔ `WhipCut 9.5`) smoothly across segment transitions so spring response never snaps.
3. **Logarithmic Zoom (`exp(lerp(ln(d0), ln(d1)))`):** Optical zoom feels uniform in perceptual scale at every altitude. Disable mid-flight vertical arch bumps on pure zoom dives/pull-outs (`zoom_ratio > 0.35`).
4. **Precomputed O(1) Lookup (`BakedCameraPath`) + Living Drift (`LivingCameraDrift`):** Bake the entire camera trajectory once via `Drone3dRig::new(...).with_living_drift(LivingCameraDrift::documentary_gentle()).precompute(total_frames)` inside `OnceLock` and read `path.pose(frame_1idx)` in `O(1)` inside `render_frame`. Quadrature-phased living drift guarantees strictly non-zero smooth 3D velocity on every frame while maintaining hold-regime jerk `<= 0.05 px/f²`. Track actual 3D camera motion via `pose.camera_speed_mps` (covering zoom, orbit, tilt, and pan — not just ground target pan).
5. **Directional Motion Blur Threshold:** Enable shutter blur (`shutter_angle_deg: 180°`) only during high-speed whip-swoops where screen speed exceeds `12 px/frame`, keeping reading holds razor-sharp.

---

## 3. Precision Camera Angles, Rolls & Perspective Moves

- **Dual-Regime Continuous Roll:**
  - *Explanation Holds:* Gentle continuous micro-roll (`3.0–7.8 °/s`, baseline `4.5 °/s`) keeps map-space titles naturally tilted between `-5°` and `+6°` instead of stiff north-up.
  - *Dynamic Swooshes & Pull-Outs:* Measured `P90` dynamic roll reaches **`15.9 °/s`** (`P10–P90: 9.1–23.8 °/s`) during sweeping orbital turns, S-curve border tracking (`+9.9° → +24.3° → +19.4°`), and polar flips.
- **Logarithmic Pull-Out Hook (`90–120 frames`):** Open ultra-close on a single tangible subject (one airliner, one mountain ridge, one lighthouse) and pull out continuously along a logarithmic curve to reveal the continental pattern (*Jet Stream*, *49th Parallel*).
- **Polar / Spherical Perspective Flip (`20 frames`):** Pull out and roll/orbit across a pole or hemisphere so familiar landmasses confront each other from an unexpected angle (*US–Russia Bering Strait*, *2D Mercator → 3D Globe*).
- **2.5D Aerial Pitch (`14°–32°`):** Apply `scale(1, cos(pitch))` in screen vertical space before `rotate(rot)` on 2.5D SVG stages so terrain, extruded blocks, and labels sit physically on an angled earth plane.
- **Subpixel Precision:** Format SVG transforms to `4–5` decimal places (`{:.4}` / `{:.5}`) to prevent quantization shimmer during `0.2–0.8 px/f` micro-creeps.

---

## 4. Transition & Cut Decision Matrix

Every transition must carry causal narrative meaning and respect the corpus **`1.93s` median pattern-interrupt cadence** (`1.35–2.61s` core range; `~20.5/min`), where **color-world shifts (`14.5/video`)** and **camera swooshes (`22.5/video`)** outnumber hard cuts (`5.0/video`):

| Narrative Situation | Chosen Transition / Cut | Timing (30 FPS) | When NOT to Use |
| --- | --- | --- | --- |
| **Traveling along the same map / ocean** | **C1 Whip-Swoop (`Drone3dRig`)** | `9–16f` punchy (`45f` ocean) | Switching to an unrelated continent with no spatial continuity |
| **Same location, different historical era or data world** | **9f White-Bar Continuity Wipe (`18px` bar, `R↔L`)** | `9f` (`300ms`, peak `u ≈ 0.72`) | Camera location changed (breaks spatial lock) |
| **Leaving a historical archival map back to modern satellite** | **Full-Bleed Archival Page Swipe (`1080×1920`)** | `10f` peel-in / `6–10f` swipe-off | Never shrink into a floating paper card over the map |
| **Comparing 2–3 states simultaneously at hook** | **-7.5° Diagonal Split-Screen** | `10f` in / `12f` collapse out | Dense mid-video geographic tours (>3 entities crowd 9:16) |
| **Switching dimension (3D Map ↔ 2D Depth Cross-Section / Radar / Micro-Scene)** | **Hard Cut or 8f Radial Iris Ink-Blot Wipe** | `0f` cut or `8f` iris wipe | Gradual crossfades (causes muddy ghosting) |
| **Exposing flat-map distortion as a straight spherical line** | **2D Mercator → 3D Globe Fold** | `24f` (`800ms`) | Local city/town stories |
| **Rejecting false assumptions while diving forward** | **15f Camera Fly-Through Icon Exit** | `15f` (`1.0x → 6.5x`) | Static reading holds |
| **Map climax → real-world aerial drone photograph** | **6f Specular Lens-Flare Flash Cut** | `6f` (`200ms`, peak `f+3`) | Arbitrary B-roll without spatial alignment |

---

## 5. Signature Territory Block & Environmental Mechanics

Select **2–3 signature mechanics per episode** (minimum 4 distinct visual mechanics across beats, avoiding 60s of uniform orbiting map):

1. **Organic Fractal / Ink-Bleed Expansion (`20f` reveal; `13f` merge):** Turbulent radial spread (`#geo-organic-edge`) carrying a crisp `2.5–3.2px` white coastline rim and grounded bottom-right drop shadow.
2. **Organic Flag-Masked Cutout + 6f Material Morph (`15f` in; `6f` morph):** Flag fills inside country geometry, then morphs smoothly into solid semantic hue.
3. **Staggered Multi-Province Cascade (`1.7f/province`):** Rapid geographic wave illuminating administrative sub-units (`#2b6fbe → #6999cd`) with `1.5px` `#d8e84a` internal borders.
4. **Hand-Drawn Oval Lasso (`12f` draw / `12f` retract):** White or golden glowing ellipse (`stroke-dashoffset`) circling a corridor or anomaly.
5. **2D Cross-Section Strata & Comparison Divider:** Clean side-profile bathymetric trench, soil root zone, or altitude clearance chart with a vertical golden comparison bar.
6. **Environmental State Morphs:** Winter sea-ice crystallization (`20f`), flood recession (`-48°` blue hatch), red/blue police siren strobe (`10f/color`), and storm/dust cloud sweeps.
