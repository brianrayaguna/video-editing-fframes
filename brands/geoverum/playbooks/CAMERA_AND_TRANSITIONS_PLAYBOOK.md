# Geoverum Camera, Smooth Kinematics & Transitions Playbook

Authoritative camera kinematics, true-3D drone physics, optical morphs, and transition standards for Geoverum `1080×1920 @ 30 FPS` productions.

---

## 1. Single-Take Cartographic Flight & Smoothness Regimes

Keep hard cuts deliberate (target `5–6` cuts per 60–98s episode; `0–1` in pure single-take stories, higher only in sitcom/archival hybrids). Geography, optical rack-focus wipes, and visual world shifts perform the narrative work of cuts while camera inertia keeps the viewer spatially oriented:

- **~56.7% Calm Living Creep (`0.25–1.5 px/frame`):** Target median camera speed **`0.58 px/frame`** (`0.29–1.09 px/f`). Even during reading holds, the camera **must never freeze dead-static**: combine continuous slow 3D zoom-in/zoom-out (`4–12%` distance glide per 3s beat), gentle orbital azimuth/elevation sweep (`3–10°`), and subtle `1.00× → 1.07×` multi-plane parallax zoom on 2D cutaways. Hard craft rule: **`camera_always_moving`** forbids `>= 45` consecutive frames (`1.5s`) below `0.05 px/f`.
- **~22.7% Slow Cinematic Drift (`1.0–6.0 px/frame`):** Smooth pans along coastlines, mountain ranges, borders, or moving airliners/ships.
- **~20.6% Fast Geographic Swooshes (`>= 6.0 px/frame`):** Punchy inter-regional flights and logarithmic optical zooms (target `~25` swooshes/episode, `P90` velocity `10.7 px/f`, core swoosh duration `9.0f / 300ms`).

### Smoothness & Jerk Ceiling (Zero Robotic Start-Stop)
Second-order finite-difference acceleration (`jerk = |a[t] - a[t-1]|`) enforces strict smoothness invariants:
- **Hold-Regime Jerk:** Target **`<= 0.030 px/f²`** (`0.020–0.040 px/f²`). Hard craft ceiling: **`<= 0.05 px/f²`** (verified by `verify_craft.py` rule `camera_smooth_jerk_hold`).
- **Overall Jerk:** Target `0.055 px/f²`; **Swoosh-Regime Jerk:** Target `0.43 px/f²` (`0.22–1.03 px/f²`).
- **Swoosh Symmetry (`peak_norm_t`):** Target **`0.48`** — smooth symmetric C1 bell velocity profile rather than jarring snap-starts.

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

Every transition must carry causal narrative meaning and sustain a **`1.935s` pattern-interrupt cadence** (`1.40–2.49s` target range; `~21.3/min`; first hook interrupt around **`0.53s`**), where **camera swooshes (`~25/episode`)** and **color-world shifts (`~14/episode`)** vastly outnumber hard cuts (`~5–6/episode`):

| Narrative Situation | Chosen Transition / Cut | Timing (30 FPS) | When NOT to Use |
| --- | --- | --- | --- |
| **Traveling along the same map / ocean** | **C1 Whip-Swoop (`Drone3dRig`)** | `9–16f` punchy (`45f` ocean) | Switching to an unrelated continent with no spatial continuity |
| **Same location, different historical era or data world** | **9–12f White-Bar Continuity Wipe (`18–26px` bar, `R↔L`)** | `9–12f` (`300–400ms`, peak `u ≈ 0.72`) | Camera location changed (breaks spatial lock) |
| **Updating entire continental state with zero hard cuts** | **Foreground Prop / Emblem Rack-Focus Shallow-DoF Wipe** | `12f` in (`30px` bokeh) / `11f` out | When underlying map must stay crisp simultaneously |
| **Switching 3D oblique sea → 2D bathymetric cutaway** | **3D-Horizon-Pitch Morph + Radial Water Whip-Zoom Exit** | `17f` pitch morph / `15f` radial exit | Horizontal-only border comparisons |
| **Opening a 15th–18th c. colonial/legend chapter** | **Radial Fractal Ink-Bleed + 3D Lit Book Page Curl** | `13–37f` ink bleed / `16f` page curl | 20th-century disasters or live modern data |
| **Jumping into a 19th–20th c. archival tragedy/crisis** | **Vertical 35mm Sprocket Film-Strip Roll + Gate Dive** | `24–26f` reel roll + `14f` gate dive | 15th-century exploration stories |
| **Bridging multi-century map eras softly** | **Soft Feathered Dark Shadow-Curtain Sweep** | `10–12f` curved dark shadow sweep | Instant impact verdicts |
| **Macro continent → real aerial ground detail** | **Convex Magnifying-Glass Portal Dive / Pinch-to-Zoom Hand** | `12f` lens portal / `38f` pinch gesture | Non-physical abstract boundaries |
| **Leaving a historical archival map back to modern satellite** | **Full-Bleed Archival Page Swipe (`1080×1920`)** | `10f` peel-in / `6–10f` swipe-off | Never shrink into a floating paper card over the map |
| **Comparing 2–3 states simultaneously at hook** | **-7.5° Diagonal or 50/50 Vertical Split-Screen** | `10f` in / `10–12f` collapse out | Dense mid-video geographic tours (>3 entities crowd 9:16) |
| **Delivering a disqualifying lock / comedic pivot** | **1f Padlock Crimson World Slam / 1f VHS Glitch Freeze (`||`)** | `1f` snap synced `0f` to lock/scratch | Gradual explanatory beats |
| **Exposing flat-map distortion as a straight spherical line** | **2D Mercator → 3D Globe Fold** | `24f` (`800ms`) | Local city/town stories |
| **Rejecting false assumptions while diving forward** | **15f Camera Fly-Through Icon Exit** | `15f` (`1.0x → 6.5x`) | Static reading holds |
| **Map climax → real-world aerial drone photograph** | **6f Specular Lens-Flare Flash Cut / 16:9 Mirrored-Blur Cut** | `6f` (`200ms`) or hard reality cut | Arbitrary B-roll without geographic grounding |

---

## 5. Signature Territory Block & Environmental Mechanics

Select **2–4 signature mechanics per episode** (minimum 4 distinct visual mechanics across beats, avoiding 60s of uniform orbiting map):

1. **Organic Fractal / Cellular Ink-Bleed Expansion (`13–20f` reveal; `75f` cellular creep):** Turbulent radial spread (`#geo-organic-edge`) carrying crisp rims, `4–6f` white activation flashes before regional choropleth settle, or Perlin-noise settlement islands creeping past straight treaty meridians (*Brazil*).
2. **Volumetric Fog-of-War Discovery Canopy (`30f` radial burst):** Dark-slate clouds (`#2f3c4c`) dynamically eroded along explorer ship paths before bursting open to unveil newly discovered continents (*Brazil*).
3. **High-Impact Rupture & Frontline VFX:** `20f` horizontal pitch-black tectonic chasm + extruded 3D prism shards, 4-octave incandescent molten-fire frontline seams (*Virginia*), `4f` crimson-to-electric-blue barrier fusion snaps (*Dingo Fence*), and `1f` padlock blood-crimson isolation slams (*Caspian Sea*).
4. **360° Hatched Radar Sweep & Continent Scale Transplant (`38f` sweep + `65f` slide):** Clockwise radius arm painting a 45°-hatched emptiness disc with a transplanted reference continent sliding inside (*Tristan da Cunha*).
5. **Tactile Map Interactions & Synchro Clusters:** Opposing human hands deforming dashed border splines (*Saint Martin*), `36f` synchronized multi-clock rollback vs red-padlocked frozen provinces under snow (*Time Zones*), `40f` radial constellation chord webs (*Tristan*), and river salt-cube conveyors (*Caspian Sea*).
6. **Environmental State Morphs:** Winter sea-ice crystallization (`20f`), storm rain + 1f lightning flash, NOAA SST thermal plumes, rising 3D atmospheric heat arrows -> `33f` scorched bronze inferno burn-in (*El Niño*), flood recession (`-48°` blue hatch), and police siren strobes.
