# Geoverum 3D Assets, Visual Modalities & Render-Budget Grammar

Defines **when to use 3D vs 2D**, how 3D assets integrate physically into `fframes::three_d`, and strict polygon/shader discipline for crisp aesthetics and fast rendering.

---

## 1. Seven-Modality Visual Decision Matrix

Do not force a single 3D orbiting map across all 60–98 seconds. Switch deliberately among seven visual modalities based on the causal question of the beat:

| Visual Modality | When to Use | Camera / Stage Setup | Anti-Pattern (When NOT to Use) |
| --- | --- | --- | --- |
| **1. 2.5D / 3D Oblique Satellite Map (`fframes::three_d`)** | Spatial relationships, borders, enclaves, extruded territories, air/sea routes, 6-region choropleths | `Drone3dRig` + Mercator `Geometry::plane` (`100 px = 1.0 m`) + extruded coastlines + white rims + abyss spotlight for micro-islands | Do NOT keep using top-down map when vertical depth or altitude clearance is the core explanation |
| **2. True 3D Orbital Space Globe (`world_globe_space`)** | Great-circle routes, planetary curvature, equatorial bulge (`geoid`), cross-hemisphere distance | Sphere mesh + `#051118` backdrop + `#38a8c8` Fresnel atmosphere rim + `#ffe600` geodesic tube | Local city/town stories where curvature is irrelevant |
| **3. 3D Oblique Mountain / Landmark Stage (`earth_3d_mountain_oblique`)** | Mountain elevation vs aircraft ceiling (*Everest/Tibet*), skyline height (*Burj Khalifa*), lighthouse cliffs | Low elevation angle (`12°–24°`), clear sky horizon (`#8ec8f5`), foreground terrain relief, 3D airliner/landmark | Flat coastal treaties or pure political timelines |
| **4. 2D Cross-Section Cutaway (`cross_section_2d_diagram`)** | Ocean trench depth (*945m Gibraltar*, *3,363 ft Caspian + Burj Khalifa*), soil root layers (*Dust Bowl*) | Enter via `17f` 3D-horizon-pitch morph; `#f4f8fa`/`#adc8f2` sky, 4-step depth strata, landmark silhouette, `15f` radial exit | Geographic route tours across countries |
| **5. Cobalt Technical Blueprint Fact-Sheet & Ranking Plane** | Species/object specs (*Dingo* weight lineup + `60 km/h` treadmill), 7-continent area rankings (*Asia*) | Enter via `13f` ink-bleed or `16f` lift; `#0858a8`/`#2b6b94` grid (`108px` pitch) + `7px` white die-cut photo stickers | Pure chronological war narratives |
| **6. Authentic Scientific UI & Documentary Reality Cuts** | Epistemic proof (*NASA Worldview*, coastline-masked NOAA SST, Flightradar24, Nauru mined karst drone shot) | Authentic unedited primary-source interface or 16:9 drone footage inside mirrored Gaussian-blurred 9:16 letterbox | Never invent fake sci-fi telemetry HUDs |
| **7. Tactile Physical Props, 2D Sitcom & Photo Dioramas** | Concrete analogies (oscillating fan on Peru, salt shaker, `November 1` DoF clock, passport flip), mid-video comedy skits (*Tristan* beach, *Nauru* office), human hands pinching/tugging borders | Grounded soft cast shadows matching top-left key light; suppress bottom narrator subtitles during overhead-caption skits | Overusing generic emojis as substitutes for real geographic diagrams |

---

## 2. 3D Asset & Prop Craft Standards (`fframes::three_d`)

1. **Purposeful Story Props, Die-Cut Stickers & Lit 3D Biome Elements:** Every 3D/2.5D asset (`Airliner3dMeshes`, `PineForest3dMeshes`, extruded country blocks, 3D tumbling shatter shards, 3D hinged passports/books, 3D iron ball-and-chain, 2.5D rising heat arrows, oscillating desk fan, Solari split-flap train boards, wall clocks, salt shakers) must directly embody a spoken verb, noun, or geographic biome. On cobalt blueprint fact-sheets, give photographic cutouts a uniform `7px` crisp `#ffffff` die-cut sticker border + soft drop shadow. Batch repeated terrain biome props into merged static `Arc<Geometry>` buffers (`PineForest3dMeshes::from_placements`, 2–3 draw calls total) casting soft shadows onto the terrain slab with optional snow-cap frosting. Never scatter flat 2D geometric clipart triangles over 3D satellite maps.
2. **Consistent Top-Left Key Lighting & Grounded Shadows:**
   - Configure primary `Light::sun` from upper-left (`x < 0, y > 0, z > 0`) casting soft shadows onto the Mercator map plane (`Material::shadow_catcher` or textured terrain).
   - Floating objects (airliners, extruded blocks, pins) without grounded shadows look pasted-on; ensure `cast_shadow` is active for hero 3D props.
3. **Coastline Extrusion & Rim Separation:**
   - Extrude active territory polygons (`Geometry::extrude(&pts, depth, bevel)`) paired with glowing white `Geometry::tube` coastline rims (`build_territory_rim_tubes`) so elevated regions separate cleanly from surrounding flat satellite terrain.
4. **3D-to-2D Zero-Glitch Typography Projection:**
   - Project 3D world anchors `(x, y, z)` to screen `(sx, sy)` via `Camera::project(pt, 1080.0, 1920.0)` for `AnchoredCallout` (`HighlighterTape` / `BentLeader45`) and `MapSurface3D` perspective scaling.
   - Keep `3D` text (`Geometry::text`) strictly for giant physical monuments anchored on terrain; use crisp 2D Skia/SVG typography (`Inter 18pt` / `Montserrat`) for high-DPI readability.
5. **GPU Render-Speed Budget (Metal / Vulkan Parity):**
   - Build static `Geometry` and `Texture` assets **once** inside `OnceLock` (`CachedAssets`), never inside `render_frame`.
   - Simplify Natural Earth 1:10m rings cleanly to the minimum vertex budget needed at the closest camera distance (`~80–250` vertices per province, `<= 1500` total extruded vertices per active beat).
   - Reserve `Bloom` and multi-sample depth-of-field (`focus_blur > 0.0`) for hero 3D beats where lens compression adds real depth; keep flat 2D cutaway scenes on pure Skia SVG without spinning up unnecessary 3D passes.
