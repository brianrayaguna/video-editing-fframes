//! Live 5-Act 30 FPS Visual Audit of `fframes-geoverum-kit` (`1080×1920 @ 30 FPS`, 300 frames / 10s).
//!
//! Independently tests real Natural Earth satellite grading, PBR 3D airliners, true 3D orbital
//! globe + geodesic arcs, real 1:10m `GeoJSON` tonal-infill country polygons, prefix color morph,
//! camera fly-through exit, 2D rocky cutaway cross-section, baked C1 Spline+Spring camera paths,
//! and `MoVer` telemetry (`FrameTrace` JSONL via `GEOVERUM_AUDIT_TRACE`).

mod assets;

use assets::{ATLANTIC_BOUNDS, AuditAssets, GIBRALTAR_BOUNDS, GradedTexture};
use fframes::three_d::{
    Background, Bloom, Camera, Environment, Geometry, Light, Material, Node, Renderer, Rgb, Scene,
    Texture, vec3,
};
use fframes::{
    AudioMap, Color, Duration, DynamicMediaProvider, FFramesContext, Frame, RawFontData, Svgr,
    Video, svgr,
};
use fframes_geoverum_kit::{
    airliner3d::Airliner3dMeshes,
    camera::{clamp01, ease_in_out_cubic, ease_out_cubic, lerp},
    craft::{
        FrameTrace, LabelTrace, render_camera_flythrough_exit, render_cross_section_frame,
        render_depth_dimension_ruler, render_state_color_morph_title, render_tonal_infill_territory,
    },
    drone3d::{BakedCameraPath, Drone3dPose, Drone3dRig, Drone3dWaypoint, PacingUrgency},
    globe3d::{add_atmosphere_shell, add_starfield, build_geodesic_arc_on_sphere, lonlat_to_sphere_xyz},
    glow::{GlowPreset, render_ambient_halo_ellipse, standard_defs},
    map_layers::{WipeDirection, continuity_wipe_x_dir, render_oval_lasso, render_wipe_divider_dir},
    tokens::{FPS, HEIGHT, WIDTH, colors, fonts, timing},
    typography::{
        EditorialCue, render_editorial_subtitle, render_map_integrated_label, render_z_slam_title,
    },
};
use std::f32::consts::FRAC_PI_2;
use std::fmt::Write as _;
use std::sync::Arc;

const TOTAL_FRAMES: usize = 300; // 10.00s @ 30 FPS

const SUBTITLES: &[EditorialCue<'static>] = &[
    EditorialCue {
        start_f: 2.0,
        end_f: 58.0,
        text: "Why do all the planes choose this specific path?",
    },
    EditorialCue {
        start_f: 62.0,
        end_f: 118.0,
        text: "The distance between Spain and Morocco is only 14 km",
    },
    EditorialCue {
        start_f: 122.0,
        end_f: 178.0,
        text: "It looks simple on a map, or maybe not...",
    },
    EditorialCue {
        start_f: 184.0,
        end_f: 238.0,
        text: "but on a globe, we see a perfectly straight line",
    },
    EditorialCue {
        start_f: 242.0,
        end_f: 299.0,
        text: "945 meters deep, versus 75 meters for the Channel Tunnel",
    },
];

fn load_fonts() -> DynamicMediaProvider<'static> {
    let items: &[(&str, &'static [u8])] = &[
        (
            "Inter_18pt-ExtraBold.ttf",
            include_bytes!("../../../../../assets/fonts/Inter_18pt-ExtraBold.ttf"),
        ),
        (
            "Montserrat-ExtraBold.ttf",
            include_bytes!("../../../../../assets/fonts/Montserrat-ExtraBold.ttf"),
        ),
        (
            "Montserrat-Black.ttf",
            include_bytes!("../../../../../assets/fonts/Montserrat-Black.ttf"),
        ),
        (
            "PTSerif-Regular.ttf",
            include_bytes!("../../../../../assets/fonts/PTSerif-Regular.ttf"),
        ),
        (
            "Roboto-Medium.ttf",
            include_bytes!("../../../../../assets/fonts/Roboto-Medium.ttf"),
        ),
    ];
    items
        .iter()
        .fold(DynamicMediaProvider::default(), |p, &(name, bytes)| {
            p.with_font(RawFontData {
                file_name: name.to_string(),
                data: Arc::new(bytes),
            })
        })
}

fn make_slab_materials(tex: &GradedTexture, roughness: f32) -> (Material, Arc<Geometry>) {
    let color_tex = Arc::new(Texture::from_rgba8(
        tex.width,
        tex.height,
        &tex.color_rgba,
        true,
    ));
    let normal_tex = Arc::new(Texture::from_rgba8(
        tex.width,
        tex.height,
        &tex.normal_rgba,
        false,
    ));
    let mat = Material::standard(Rgb::WHITE)
        .map(color_tex)
        .normal_map(normal_tex)
        .normal_scale(1.6)
        .roughness(roughness)
        .metalness(0.04);
    (mat, Arc::new(Geometry::sphere(1.0, 8, 8)))
}

struct ActCameras {
    act1: BakedCameraPath,
    act2: BakedCameraPath,
    act3: BakedCameraPath,
    act4: BakedCameraPath,
}

fn build_act_cameras() -> ActCameras {
    // Hero close-up jet is i=6 at t = 6/13 = 0.4615 -> lon -42.6, lat 52.5
    let hero_pt = ATLANTIC_BOUNDS.lonlat_to_slab(-42.5, 52.5, 0.35);
    let mid_atl = ATLANTIC_BOUNDS.lonlat_to_slab(-38.0, 42.0, 0.0);

    // Act 1 (f1..=60): tight hero jet lock -> smooth logarithmic pull-out revealing North Atlantic jet stream
    let act1 = Drone3dRig::new(
        vec![
            Drone3dWaypoint {
                frame: 1.0,
                target: [f64::from(hero_pt[0]), 0.35, f64::from(hero_pt[2])],
                distance: 2.5,
                azimuth_deg: -4.0,
                elevation_deg: 78.0,
                fov_deg: 42.0,
                roll_deg: -2.0,
                focus_blur: 0.0,
                urgency: PacingUrgency::Narrative,
            },
            Drone3dWaypoint {
                frame: 9.0,
                target: [f64::from(hero_pt[0]), 0.35, f64::from(hero_pt[2])],
                distance: 2.6,
                azimuth_deg: -3.5,
                elevation_deg: 78.0,
                fov_deg: 42.0,
                roll_deg: -2.0,
                focus_blur: 0.0,
                urgency: PacingUrgency::Gliding,
            },
            Drone3dWaypoint {
                frame: 44.0,
                target: [f64::from(mid_atl[0]), 0.0, f64::from(mid_atl[2])],
                distance: 22.8,
                azimuth_deg: 2.0,
                elevation_deg: 82.0,
                fov_deg: 40.0,
                roll_deg: 1.0,
                focus_blur: 0.0,
                urgency: PacingUrgency::Gliding,
            },
            Drone3dWaypoint {
                frame: 60.0,
                target: [f64::from(mid_atl[0]), 0.0, f64::from(mid_atl[2])],
                distance: 23.6,
                azimuth_deg: 3.0,
                elevation_deg: 83.0,
                fov_deg: 40.0,
                roll_deg: 1.5,
                focus_blur: 0.0,
                urgency: PacingUrgency::Contemplative,
            },
        ],
        FPS as f64,
    )
    .precompute(60);

    // Act 2 (f61..=120 local 1..=60): silky glide around Strait of Gibraltar framing both Spain & Morocco labels
    let gib_center = GIBRALTAR_BOUNDS.lonlat_to_slab(-5.2, 36.1, 0.0);
    let act2 = Drone3dRig::new(
        vec![
            Drone3dWaypoint {
                frame: 1.0,
                target: [f64::from(gib_center[0]), 0.0, f64::from(gib_center[2])],
                distance: 10.4,
                azimuth_deg: 8.0,
                elevation_deg: 68.0,
                fov_deg: 34.0,
                roll_deg: 3.0,
                focus_blur: 0.0,
                urgency: PacingUrgency::Gliding,
            },
            Drone3dWaypoint {
                frame: 48.0,
                target: [f64::from(gib_center[0]) + 0.12, 0.0, f64::from(gib_center[2])],
                distance: 9.0,
                azimuth_deg: 1.0,
                elevation_deg: 71.0,
                fov_deg: 34.0,
                roll_deg: -1.5,
                focus_blur: 0.0,
                urgency: PacingUrgency::Gliding,
            },
            Drone3dWaypoint {
                frame: 60.0,
                target: [f64::from(gib_center[0]) + 0.15, 0.0, f64::from(gib_center[2])],
                distance: 8.8,
                azimuth_deg: 0.0,
                elevation_deg: 72.0,
                fov_deg: 34.0,
                roll_deg: -2.0,
                focus_blur: 0.0,
                urgency: PacingUrgency::Contemplative,
            },
        ],
        FPS as f64,
    )
    .precompute(60);

    // Act 3 (local 1..=60): angled 3D map slab over blueprint grid + swoop toward North America corridor
    let act3 = Drone3dRig::new(
        vec![
            Drone3dWaypoint {
                frame: 1.0,
                target: [0.4, 0.0, -0.2],
                distance: 19.5,
                azimuth_deg: 10.0,
                elevation_deg: 64.0,
                fov_deg: 36.0,
                roll_deg: -7.0,
                focus_blur: 0.0,
                urgency: PacingUrgency::Gliding,
            },
            Drone3dWaypoint {
                frame: 38.0,
                target: [-1.4, 0.0, -0.7],
                distance: 14.5,
                azimuth_deg: 4.0,
                elevation_deg: 68.0,
                fov_deg: 36.0,
                roll_deg: -3.5,
                focus_blur: 0.0,
                urgency: PacingUrgency::Gliding,
            },
            Drone3dWaypoint {
                frame: 60.0,
                target: [-3.2, 0.0, -1.5],
                distance: 8.2,
                azimuth_deg: 0.0,
                elevation_deg: 74.0,
                fov_deg: 40.0,
                roll_deg: 0.0,
                focus_blur: 0.0,
                urgency: PacingUrgency::Urgent,
            },
        ],
        FPS as f64,
    )
    .precompute(60);

    // Act 4 (local 1..=60): Full-planet Orbital 3D Earth Globe in deep space (r=4.2 framed cleanly at 28.5m)
    let act4 = Drone3dRig::new(
        vec![
            Drone3dWaypoint {
                frame: 1.0,
                target: [0.0, -0.1, 0.0],
                distance: 28.8,
                azimuth_deg: -165.0,
                elevation_deg: 18.0,
                fov_deg: 34.0,
                roll_deg: -2.0,
                focus_blur: 0.0,
                urgency: PacingUrgency::Gliding,
            },
            Drone3dWaypoint {
                frame: 32.0,
                target: [0.0, -0.1, 0.0],
                distance: 27.6,
                azimuth_deg: -212.0,
                elevation_deg: -14.0,
                fov_deg: 34.0,
                roll_deg: 2.0,
                focus_blur: 0.0,
                urgency: PacingUrgency::Gliding,
            },
            Drone3dWaypoint {
                frame: 60.0,
                target: [0.0, -0.1, 0.0],
                distance: 28.0,
                azimuth_deg: -248.0,
                elevation_deg: 10.0,
                fov_deg: 34.0,
                roll_deg: 0.0,
                focus_blur: 0.0,
                urgency: PacingUrgency::Contemplative,
            },
        ],
        FPS as f64,
    )
    .precompute(60);

    ActCameras {
        act1,
        act2,
        act3,
        act4,
    }
}

pub struct VisualAuditVideo {
    assets: AuditAssets,
    atlantic_mat: Material,
    gibraltar_mat: Material,
    globe_mat: Material,
    slab_atlantic_geo: Arc<Geometry>,
    slab_gibraltar_geo: Arc<Geometry>,
    slab_world_geo: Arc<Geometry>,
    globe_geo: Arc<Geometry>,
    airliner: Airliner3dMeshes,
    cameras: ActCameras,
    renderer: Renderer,
}

impl VisualAuditVideo {
    pub fn new(assets: AuditAssets) -> Self {
        let (atlantic_mat, _) = make_slab_materials(&assets.atlantic, 0.88);
        let (gibraltar_mat, _) = make_slab_materials(&assets.gibraltar, 0.88);
        let (globe_mat, _) = make_slab_materials(&assets.globe, 0.78);

        let slab_atlantic_geo = Arc::new(
            Geometry::plane(ATLANTIC_BOUNDS.slab_w, ATLANTIC_BOUNDS.slab_d).rotate_x(-FRAC_PI_2),
        );
        let slab_gibraltar_geo = Arc::new(
            Geometry::plane(GIBRALTAR_BOUNDS.slab_w, GIBRALTAR_BOUNDS.slab_d)
                .rotate_x(-FRAC_PI_2),
        );
        let slab_world_geo = Arc::new(Geometry::plane(14.0, 7.0).rotate_x(-FRAC_PI_2));
        let globe_geo = Arc::new(Geometry::sphere(4.2, 72, 48));

        let airliner = Airliner3dMeshes::build();
        let cameras = build_act_cameras();
        let renderer = Renderer::new(WIDTH as u32, HEIGHT as u32)
            .exposure(1.05)
            .tone_mapping(fframes::three_d::ToneMapping::Aces)
            .bloom(Bloom {
                strength: 0.28,
                radius: 0.45,
                threshold: 1.0,
            })
            .gpu();

        Self {
            assets,
            atlantic_mat,
            gibraltar_mat,
            globe_mat,
            slab_atlantic_geo,
            slab_gibraltar_geo,
            slab_world_geo,
            globe_geo,
            airliner,
            cameras,
            renderer,
        }
    }

    fn build_atlantic_3d(&self, local_f: f64, cam: &Camera) -> fframes::media::ImageData<'static> {
        let mut scene = Scene::new()
            .background(Background::Color(Rgb::from(colors::OCEAN_DEEP)))
            .environment(Environment::studio().intensity(0.32));
        scene.add(Node::light(Light::sun(
            Rgb::WHITE,
            2.75,
            vec3(-0.45, 1.0, -0.35),
        )));
        scene.add(
            Node::mesh(self.slab_atlantic_geo.clone(), self.atlantic_mat.clone())
                .shadows(false, true),
        );

        // 14 curved North Atlantic jet-stream airliners matching jet_stream_pullout_hook.jpg
        let hero_t = clamp01((local_f - 1.0) / 59.0);
        let livery = Rgb::from("#0f7cff");
        for i in 0..14usize {
            let u = i as f32 / 13.0;
            let shift = (hero_t as f32) * 0.032 * if i == 6 { 1.4 } else { 0.85 };
            let t = (u + shift).min(1.0);
            let lon = -74.0 + 68.0 * f64::from(t);
            // Parabolic jet stream latitude curve peeking around 52.5N mid-Atlantic
            let arch = f64::from((t * std::f32::consts::PI).sin());
            let scatter = ((i as f64 * 1.9).sin()) * if i == 6 { 0.0 } else { 1.8 };
            let lat = 36.5 + 10.0 * f64::from(t) + 11.5 * arch + scatter;

            let p0 = ATLANTIC_BOUNDS.lonlat_to_slab(lon, lat, 0.35);
            let p1 = ATLANTIC_BOUNDS.lonlat_to_slab(lon + 2.5, lat + 0.65 + (0.5 - f64::from(t)) * 1.4, 0.35);
            let fwd = vec3(p1[0] - p0[0], 0.0, p1[2] - p0[2]);
            let pos = vec3(p0[0], 0.35, p0[2]);
            let sc = if i == 6 { 1.05 } else { 0.85 + (i % 3) as f32 * 0.08 };
            let bank = (t * std::f32::consts::TAU).sin() * 0.10;
            self.airliner.add_to_scene(&mut scene, pos, fwd, sc, livery, bank);
        }

        self.renderer.render(&scene, cam)
    }

    fn build_gibraltar_3d(&self, cam: &Camera) -> fframes::media::ImageData<'static> {
        let mut scene = Scene::new()
            .background(Background::Color(Rgb::from(colors::OCEAN_DEEP)))
            .environment(Environment::studio().intensity(0.35));
        scene.add(Node::light(Light::directional(
            Rgb::WHITE,
            2.85,
            vec3(-0.55, 0.9, -0.45),
        )));
        scene.add(Node::mesh(
            self.slab_gibraltar_geo.clone(),
            self.gibraltar_mat.clone(),
        ));
        self.renderer.render(&scene, cam)
    }

    fn build_world_slab_3d(&self, cam: &Camera) -> fframes::media::ImageData<'static> {
        let mut scene = Scene::new()
            .background(Background::Color(Rgb::from("#113c73")))
            .environment(Environment::studio().intensity(0.35));
        scene.add(Node::light(Light::sun(
            Rgb::WHITE,
            2.65,
            vec3(-0.35, 1.0, -0.25),
        )));
        scene.add(
            Node::mesh(self.slab_world_geo.clone(), self.globe_mat.clone()).shadows(true, true),
        );
        // Crisp white paper border plate framing the tilted 3D world slab
        scene.add(
            Node::mesh(
                Geometry::plane(14.55, 7.55).rotate_x(-FRAC_PI_2),
                Material::unlit(Rgb::srgb(0.95, 0.96, 0.97)),
            )
            .at(0.0, -0.02, 0.0)
            .shadows(true, false),
        );
        // Subtle elevated backdrop catching slab drop shadow
        scene.add(
            Node::mesh(
                Geometry::plane(48.0, 48.0).rotate_x(-FRAC_PI_2),
                Material::shadow_catcher(0.42),
            )
            .at(0.0, -0.22, 0.0)
            .shadows(false, true),
        );
        self.renderer.render(&scene, cam)
    }

    fn build_globe_3d(&self, local_f: f64, cam: &Camera) -> fframes::media::ImageData<'static> {
        let mut scene = Scene::new()
            .background(Background::Color(Rgb::from("#072226")))
            .environment(Environment::studio().intensity(0.20));
        // Strong solar key light creating realistic orbital day/night terminator curve
        scene.add(Node::light(Light::directional(
            Rgb::WHITE,
            3.35,
            vec3(-0.75, 0.55, -0.35),
        )));

        add_starfield(&mut scene, 320, 36.0, 58.0, 42);
        scene.add(Node::mesh(self.globe_geo.clone(), self.globe_mat.clone()));
        add_atmosphere_shell(&mut scene, 4.54, Rgb::from("#3ac4e8"), 0.28);

        // Glowing golden great-circle geodesic arc across Southern Ocean: Pakistan (67E,25N) -> Kamchatka (160E,56N)
        let arc_p = ease_in_out_cubic(clamp01((local_f - 4.0) / 38.0)) as f32;
        if arc_p > 0.02 {
            let pts = build_geodesic_arc_on_sphere(67.0, 25.0, -172.0, 45.0, 4.2, 0.04, 56, arc_p);
            let tube = Geometry::tube(&pts, 0.048, 8);
            scene.add(
                Node::mesh(tube, Material::glow(Rgb::from("#ffe033"), 1.75)).shadows(false, false),
            );
        }

        // Endpoint highlight spheres
        let p_pak = lonlat_to_sphere_xyz(67.0, 25.0, 4.25);
        scene.add(
            Node::mesh(
                Geometry::sphere(0.16, 12, 8),
                Material::glow(Rgb::from("#24ff58"), 1.5),
            )
            .at(p_pak.x, p_pak.y, p_pak.z),
        );

        self.renderer.render(&scene, cam)
    }

    fn project_rings_to_svg_path(&self, rings: &[Vec<[f64; 2]>], cam: &Camera) -> String {
        let mut d = String::with_capacity(4096);
        for ring in rings {
            let mut started = false;
            for &[lon, lat] in ring {
                let w = GIBRALTAR_BOUNDS.lonlat_to_slab(lon, lat, 0.02);
                if let Some(p) = cam.project(vec3(w[0], w[1], w[2]), WIDTH as f32, HEIGHT as f32) {
                    if started {
                        let _ = write!(d, " L {:.1},{:.1}", p.x, p.y);
                    } else {
                        let _ = write!(d, "M {:.1},{:.1}", p.x, p.y);
                        started = true;
                    }
                }
            }
            if started {
                d.push_str(" Z ");
            }
        }
        d
    }

    pub fn trace_for_frame(&self, frame_1idx: usize) -> FrameTrace {
        let f = frame_1idx as f64;
        if f <= 60.0 {
            let local = frame_1idx;
            let pose = self.cameras.act1.pose(local);
            let cam = pose.to_three_d_camera();
            let atl_pt = ATLANTIC_BOUNDS.lonlat_to_slab(-35.0, 35.5, 0.05);
            let proj = cam.project(vec3(atl_pt[0], atl_pt[1], atl_pt[2]), WIDTH as f32, HEIGHT as f32);
            let (ax, ay) = proj.map_or((540.0, 1080.0), |p| (f64::from(p.x), f64::from(p.y)));
            let in_view = f >= 30.0 && (320.0..=1260.0).contains(&ay);
            FrameTrace {
                frame: frame_1idx,
                beat_id: "act1_jet_stream_pullout".to_string(),
                camera_regime: if f <= 9.0 || f >= 46.0 {
                    "hold_micro_creep"
                } else {
                    "whip_swoop"
                },
                camera_vel_px: f64::from(pose.speed_mps) * 24.0,
                mechanics: vec!["3d_airliner_pullout".to_string(), "oval_lasso".to_string()],
                labels: if in_view {
                    vec![LabelTrace {
                        id: "atlantic-ocean".to_string(),
                        plane: "map_surface_3d",
                        anchor_x: ax,
                        anchor_y: ay,
                        label_x: ax,
                        label_y: ay,
                        bbox: [ax - 140.0, ay - 35.0, ax + 140.0, ay + 35.0],
                        skating_px: 0.0,
                        has_kinetic_motion: true,
                    }]
                } else {
                    vec![]
                },
            }
        } else if f <= 120.0 {
            let local = frame_1idx - 60;
            let pose = self.cameras.act2.pose(local);
            let cam = pose.to_three_d_camera();
            let sp = GIBRALTAR_BOUNDS.lonlat_to_slab(-4.6, 37.3, 0.02);
            let proj = cam.project(vec3(sp[0], sp[1], sp[2]), WIDTH as f32, HEIGHT as f32);
            let (ax, ay) = proj.map_or((580.0, 680.0), |p| (f64::from(p.x), f64::from(p.y)));
            FrameTrace {
                frame: frame_1idx,
                beat_id: "act2_gibraltar_tonal_infill".to_string(),
                camera_regime: "hold_micro_creep",
                camera_vel_px: f64::from(pose.speed_mps) * 24.0,
                mechanics: vec!["tonal_infill".to_string(), "organic_spread".to_string()],
                labels: vec![LabelTrace {
                    id: "spain-tonal".to_string(),
                    plane: "map_surface_3d",
                    anchor_x: ax,
                    anchor_y: ay,
                    label_x: ax,
                    label_y: ay,
                    bbox: [ax - 90.0, ay - 35.0, ax + 90.0, ay + 35.0],
                    skating_px: 0.0,
                    has_kinetic_motion: true,
                }],
            }
        } else if f <= 180.0 {
            let local = frame_1idx - 120;
            let pose = self.cameras.act3.pose(local);
            FrameTrace {
                frame: frame_1idx,
                beat_id: "act3_morph_flythrough".to_string(),
                camera_regime: if f >= 162.0 { "whip_swoop" } else { "hold_micro_creep" },
                camera_vel_px: f64::from(pose.speed_mps) * 24.0,
                mechanics: vec!["color_morph_title".to_string(), "flythrough_exit".to_string()],
                labels: vec![],
            }
        } else if f <= 240.0 {
            let local = frame_1idx - 180;
            let pose = self.cameras.act4.pose(local);
            FrameTrace {
                frame: frame_1idx,
                beat_id: "act4_globe_geodesic".to_string(),
                camera_regime: "orbital",
                camera_vel_px: f64::from(pose.speed_mps) * 24.0,
                mechanics: vec!["3d_globe".to_string(), "white_bar_wipe".to_string()],
                labels: vec![],
            }
        } else {
            FrameTrace {
                frame: frame_1idx,
                beat_id: "act5_cutaway_comparison".to_string(),
                camera_regime: "hold_micro_creep",
                camera_vel_px: 0.0,
                mechanics: vec!["cross_section_cutaway".to_string(), "depth_ruler".to_string()],
                labels: vec![],
            }
        }
    }

    fn render_act1<'a>(&'a self, f: f64, pose: &Drone3dPose) -> Svgr<'a> {
        let cam = pose.to_three_d_camera();
        let bg_3d = self.build_atlantic_3d(f, &cam);

        let w_pt = ATLANTIC_BOUNDS.lonlat_to_slab(-35.0, 35.5, 0.02);
        let water_lbl = if let Some(p) = cam.project(vec3(w_pt[0], w_pt[1], w_pt[2]), WIDTH as f32, HEIGHT as f32)
            && p.y >= 340.0
            && p.y <= 1260.0
        {
            let reveal = clamp01((f - 30.0) / 14.0);
            render_map_integrated_label(
                "Atlantic Ocean",
                reveal,
                f64::from(p.x),
                f64::from(p.y),
                44,
                -4.0,
                "#29a4d6",
                "#041824",
                0.78,
                None,
                0.88,
            )
        } else {
            Svgr::empty()
        };

        let lasso_pt = ATLANTIC_BOUNDS.lonlat_to_slab(-38.0, 49.0, 0.1);
        let lasso = if let Some(p) = cam.project(vec3(lasso_pt[0], lasso_pt[1], lasso_pt[2]), WIDTH as f32, HEIGHT as f32) {
            render_oval_lasso(
                f,
                38.0,
                None,
                f64::from(p.x),
                f64::from(p.y),
                295.0,
                105.0,
                10.0,
                -11.0,
            )
        } else {
            Svgr::empty()
        };

        svgr!(
            <g>
                <image href={bg_3d.href()} x="0" y="0" width={WIDTH} height={HEIGHT} />
                <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-vignette-daylight)" />
                {water_lbl}
                {lasso}
            </g>
        )
    }

    fn render_act2<'a>(&'a self, f_local: f64, pose: &Drone3dPose) -> Svgr<'a> {
        let cam = pose.to_three_d_camera();
        let bg_3d = self.build_gibraltar_3d(&cam);

        let spain_d = self.project_rings_to_svg_path(&self.assets.spain_rings, &cam);
        let morocco_d = self.project_rings_to_svg_path(&self.assets.morocco_rings, &cam);

        let sp_lbl = GIBRALTAR_BOUNDS.lonlat_to_slab(-4.6, 37.3, 0.02);
        let (slx, sly) = cam
            .project(vec3(sp_lbl[0], sp_lbl[1], sp_lbl[2]), WIDTH as f32, HEIGHT as f32)
            .map_or((580.0, 660.0), |p| (f64::from(p.x), f64::from(p.y)));

        let ma_lbl = GIBRALTAR_BOUNDS.lonlat_to_slab(-5.7, 34.8, 0.02);
        let (mlx, mly) = cam
            .project(vec3(ma_lbl[0], ma_lbl[1], ma_lbl[2]), WIDTH as f32, HEIGHT as f32)
            .map_or((360.0, 1180.0), |p| (f64::from(p.x), f64::from(p.y)));

        let strait = GIBRALTAR_BOUNDS.lonlat_to_slab(-5.6, 36.0, 0.02);
        let (ox, oy) = cam
            .project(vec3(strait[0], strait[1], strait[2]), WIDTH as f32, HEIGHT as f32)
            .map_or((540.0, 960.0), |p| (f64::from(p.x), f64::from(p.y)));

        let spain_svg = render_tonal_infill_territory(
            f_local,
            4.0,
            "spain",
            spain_d,
            colors::TONAL_ORANGE_FILL,
            colors::TONAL_ORANGE_INK,
            "#ffd599",
            "Spain",
            slx,
            sly,
            24.0,
            72,
            (ox, oy),
            1650.0,
        );

        let morocco_svg = render_tonal_infill_territory(
            f_local,
            14.0,
            "morocco",
            morocco_d,
            colors::TONAL_CYAN_FILL,
            colors::TONAL_CYAN_INK,
            "#aef2ff",
            "Morocco",
            mlx,
            mly,
            18.0,
            66,
            (ox, oy),
            1650.0,
        );

        // Glowing Strait 14 km indicator
        let dist_p = ease_out_cubic(clamp01((f_local - 34.0) / 10.0));
        let km_badge = if dist_p > 0.02 {
            svgr!(
                <g opacity={format!("{dist_p:.4}")}>
                    {render_ambient_halo_ellipse(ox, oy, 115.0, 65.0, GlowPreset::Cyan, 0.85 * dist_p)}
                    <line x1={ox} y1={oy - 22.0} x2={ox} y2={oy + 22.0} stroke="#72f8ff" stroke-width="3.2" stroke-dasharray="5 5" />
                    <text x={ox} y={oy - 32.0} font-family={fonts::STAT_IMPACT} font-size="38" font-weight="900" fill="#ffffff" text-anchor="middle" filter="url(#geo-text-shadow)">{"14 km"}</text>
                </g>
            )
        } else {
            Svgr::empty()
        };

        svgr!(
            <g>
                <image href={bg_3d.href()} x="0" y="0" width={WIDTH} height={HEIGHT} />
                {spain_svg}
                {morocco_svg}
                {km_badge}
                <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-vignette)" />
            </g>
        )
    }

    fn render_act3<'a>(&'a self, f_local: f64, pose: &Drone3dPose) -> Svgr<'a> {
        let cam = pose.to_three_d_camera();
        let bg_3d = self.build_world_slab_3d(&cam);

        let mut grid_nodes: Vec<Svgr<'a>> = Vec::new();
        for x in (0..=WIDTH).step_by(90) {
            grid_nodes.push(svgr!(<line x1={x} y1="0" x2={x} y2={HEIGHT} stroke="#2e67ad" stroke-width="1.2" opacity="0.24" />));
        }
        for y in (0..=HEIGHT).step_by(90) {
            grid_nodes.push(svgr!(<line x1="0" y1={y} x2={WIDTH} y2={y} stroke="#2e67ad" stroke-width="1.2" opacity="0.24" />));
        }

        // Prefix-locked semantic glow morph ("SIMPLE" emerald -> "SIMPLE?" crimson, exiting cleanly before badges launch)
        let title_fade = clamp01(1.0 - (f_local - 36.0).max(0.0) / 5.0);
        let title = if title_fade > 0.02 {
            svgr!(
                <g opacity={format!("{title_fade:.4}")}>
                    {render_state_color_morph_title(
                        f_local,
                        4.0,
                        20.0,
                        "SIMPLE",
                        "SIMPLE?",
                        540.0,
                        820.0,
                        -5.5,
                        96,
                        GlowPreset::Emerald,
                        GlowPreset::Crimson,
                    )}
                </g>
            )
        } else {
            Svgr::empty()
        };

        // Two red-ring prohibition badges flying past the camera lens (f42..=57)
        let badges = if f_local >= 34.0 {
            let pop = ease_out_cubic(clamp01((f_local - 34.0) / 8.0));
            let content = svgr!(
                <g opacity={format!("{pop:.4}")}>
                    // Concrete block badge (left)
                    <g transform="translate(310, 690)">
                        <circle cx="0" cy="4" r="102" fill="#000000" opacity="0.45" filter="url(#geo-extrude-shadow)" />
                        <circle cx="0" cy="0" r="98" fill="#fafafc" stroke="#e81c1c" stroke-width="22" />
                        <polygon points="-44,-14 14,-36 46,-16 -12,10" fill="#dcd4be" />
                        <polygon points="-44,-14 -12,10 -12,42 -44,18" fill="#c0b69e" />
                        <polygon points="-12,10 46,-16 46,16 -12,42" fill="#a89e86" />
                        <line x1="-66" y1="-66" x2="66" y2="66" stroke="#e81c1c" stroke-width="20" />
                    </g>
                    // Steel I-beam badge (right)
                    <g transform="translate(765, 815)">
                        <circle cx="0" cy="4" r="102" fill="#000000" opacity="0.45" filter="url(#geo-extrude-shadow)" />
                        <circle cx="0" cy="0" r="98" fill="#fafafc" stroke="#e81c1c" stroke-width="22" />
                        <polygon points="-50,-16 14,-36 48,-22 -16,-2" fill="#637f9c" />
                        <polygon points="-44,-10 10,-28 10,20 -44,38" fill="#3a536e" />
                        <polygon points="-50,24 14,4 48,18 -16,38" fill="#516b87" />
                        <line x1="-66" y1="-66" x2="66" y2="66" stroke="#e81c1c" stroke-width="20" />
                    </g>
                </g>
            );
            render_camera_flythrough_exit(f_local, 43.0, 535.0, 750.0, content)
        } else {
            Svgr::empty()
        };

        // White-bar continuity wipe transition prep at end of Act 3 (f59..=60 handled seamlessly in Act 4)
        svgr!(
            <g>
                <image href={bg_3d.href()} x="0" y="0" width={WIDTH} height={HEIGHT} />
                {Svgr::from(grid_nodes)}
                {title}
                {badges}
                <rect x="0" y="0" width={WIDTH} height={HEIGHT} fill="url(#geo-vignette)" />
            </g>
        )
    }

    fn render_act4<'a>(&'a self, f_local: f64, pose: &Drone3dPose) -> Svgr<'a> {
        let cam = pose.to_three_d_camera();
        let bg_3d = self.build_globe_3d(f_local, &cam);

        let hero_stat = if f_local >= 30.0 {
            let sub_op = ease_out_cubic(clamp01((f_local - 36.0) / 8.0));
            svgr!(
                <g>
                    {render_ambient_halo_ellipse(540.0, 935.0, 290.0, 95.0, GlowPreset::Cyan, 0.72 * sub_op)}
                    {render_z_slam_title(f_local, 30.0, "20,000 miles", 540.0, 950.0, 74, GlowPreset::Cyan)}
                    <text
                        x="540"
                        y="1002"
                        font-family={fonts::DISPLAY_NEOGROTESK}
                        font-size="38"
                        font-weight="700"
                        fill="#dff5ff"
                        opacity={format!("{sub_op:.4}")}
                        text-anchor="middle"
                        filter="url(#geo-text-shadow)"
                    >
                        {"(32,186 km)"}
                    </text>
                </g>
            )
        } else {
            Svgr::empty()
        };

        svgr!(
            <g>
                <image href={bg_3d.href()} x="0" y="0" width={WIDTH} height={HEIGHT} />
                {hero_stat}
            </g>
        )
    }

    fn render_act5(&self, f_local: f64) -> Svgr<'_> {
        // Vertical comparison split bar slides cleanly from right edge x=1080 -> x=575 over f28..=38
        let split_p = ease_out_cubic(clamp01((f_local - 28.0) / 10.0));
        let split_x = if split_p <= 0.01 {
            None
        } else {
            Some(lerp(1080.0, 575.0, split_p))
        };

        let left_drop = ease_out_cubic(clamp01((f_local - 2.0) / 14.0));
        let arch_y = 540.0 + (1.0 - left_drop) * -280.0;

        let gibraltar_scene = svgr!(
            <g>
                // Sculpted European rocky cliff (left) & African cliff + palm silhouettes (right)
                <path d="M 0,435 L 155,460 L 205,530 L 185,685 L 222,930 L 205,1240 L 252,1485 L 0,1485 Z" fill="#0b1f2e" />
                <path d="M 1080,445 L 910,462 L 860,545 L 882,705 L 838,940 L 865,1265 L 815,1485 L 1080,1485 Z" fill="#0b1f2e" />
                // Lush palm tree silhouettes atop African cliff
                <g fill="#0b1f2e" transform="translate(945, 456) scale(1.5)">
                    <path d="M 0,0 Q 4,-22 2,-42 L -2,-42 Q 0,-22 -4,0 Z" />
                    <path d="M 0,-42 Q -18,-50 -24,-38 Q -10,-42 0,-42 Q 16,-52 24,-40 Q 10,-43 0,-42 Q -12,-32 -18,-22" />
                </g>
                <g fill="#0b1f2e" transform="translate(1010, 460) scale(1.25)">
                    <path d="M 0,0 Q -3,-20 -1,-38 L 2,-38 Q 0,-20 4,0 Z" />
                    <path d="M 0,-38 Q -16,-46 -22,-34 Q -8,-38 0,-38 Q 16,-48 22,-36 Q 8,-39 0,-38" />
                </g>
                // Slender suspension-arch bridge deck ABOVE waterline + deep underwater support piers
                <g opacity={format!("{left_drop:.4}")}>
                    <rect x="180" y={format!("{arch_y:.1}")} width="725" height="12" fill="#0d1d29" />
                    <path d={format!("M 195,{y:.1} Q 300,{t:.1} 405,{y:.1} M 405,{y:.1} Q 540,{t:.1} 675,{y:.1} M 675,{y:.1} Q 785,{t:.1} 895,{y:.1}", y = arch_y, t = arch_y - 42.0)} fill="none" stroke="#0d1d29" stroke-width="6" />
                    <rect x="398" y={format!("{:.1}", arch_y + 12.0)} width="15" height={format!("{:.1}", 1480.0 - arch_y - 12.0)} fill="#081722" />
                    <rect x="668" y={format!("{:.1}", arch_y + 12.0)} width="15" height={format!("{:.1}", 1480.0 - arch_y - 12.0)} fill="#081722" />
                </g>
                {render_depth_dimension_ruler(f_local, 6.0, 505.0, 585.0, 1465.0, 995.0, "945 M", "(3100 FT)")}
            </g>
        );

        let channel_scene = if let Some(sx) = split_x {
            let right_clip = format!("clip-channel-{}", f_local.round() as i64);
            let bore_p = ease_out_cubic(clamp01((f_local - 32.0) / 14.0));
            svgr!(
                <g>
                    <defs>
                        <clipPath id={right_clip.clone()}>
                            <rect x={format!("{sx:.2}")} y="0" width={format!("{:.2}", (WIDTH as f64 - sx).max(0.0))} height={HEIGHT} />
                        </clipPath>
                    </defs>
                    <g clip-path={format!("url(#{right_clip})")}>
                        // Re-draw Channel Tunnel background pane behind comparison bar (shallow shelf!)
                        <rect x="570" y="0" width="520" height="630" fill="#fbfbf7" />
                        <path d="M 560,600 Q 760,575 1100,605 L 1100,820 L 560,820 Z" fill="#619dc0" />
                        <path d="M 560,645 Q 820,670 1100,638 L 1100,820 L 560,820 Z" fill="#1e5b80" />
                        // Shallow Channel Tunnel bedrock shelf rising up to y=785!
                        <rect x="570" y="785" width="520" height="1140" fill="url(#geo-bedrock-pebbles)" />
                        // Skyline silhouettes: Big Ben (left) & Eiffel Tower (right)
                        <g fill="#cfd8df">
                            <rect x="625" y="455" width="22" height="145" />
                            <polygon points="622,455 636,415 650,455" />
                            <circle cx="636" cy="474" r="6" fill="#fbfbf7" />
                            <path d="M 990,595 L 1010,595 L 1004,475 L 1002,425 L 998,425 L 996,475 Z" />
                            <path d="M 976,595 Q 1000,565 1024,595" fill="#fbfbf7" />
                        </g>
                        // Tunnel concrete bore with tiny vehicle silhouettes + headlight beams
                        <g opacity={format!("{bore_p:.4}")}>
                            <rect x="570" y="905" width="520" height="92" fill="#25323b" />
                            <rect x="570" y="900" width="520" height="6" fill="#c7d0d6" />
                            <rect x="570" y="997" width="520" height="6" fill="#c7d0d6" />
                            <rect x="690" y="948" width="58" height="22" rx="4" fill="#0d161d" />
                            <polygon points="748,954 795,942 795,976 748,966" fill="#fff099" opacity="0.45" />
                            <rect x="860" y="950" width="46" height="19" rx="4" fill="#0d161d" />
                            <polygon points="906,955 952,944 952,974 906,964" fill="#fff099" opacity="0.45" />
                        </g>
                        {render_depth_dimension_ruler(f_local, 34.0, 825.0, 600.0, 902.0, 730.0, "75 M", "(246 FT)")}
                    </g>
                </g>
            )
        } else {
            Svgr::empty()
        };

        let left_hdr = if split_x.is_some() { "GIBRALTAR" } else { "EUROPE" };
        let right_hdr = if split_x.is_some() { "CHANNEL TUNNEL" } else { "AFRICA" };

        render_cross_section_frame(
            595.0,
            1480.0,
            split_x,
            left_hdr,
            right_hdr,
            svgr!(<g>{gibraltar_scene}{channel_scene}</g>),
        )
    }
}

impl Video for VisualAuditVideo {
    const FPS: usize = FPS;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::hex("#062434");

    fn duration(&self) -> Duration<'_> {
        Duration::Frames(TOTAL_FRAMES)
    }

    fn audio(&self) -> AudioMap<'_> {
        AudioMap::none()
    }

    fn render_frame<'a>(&'a self, frame: Frame, _ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let f1 = (frame.index + 1) as f64;
        let idx1 = frame.index + 1;

        let world = if idx1 <= 60 {
            let pose = self.cameras.act1.pose(idx1);
            self.render_act1(f1, &pose)
        } else if idx1 <= 120 {
            let pose = self.cameras.act2.pose(idx1 - 60);
            self.render_act2(f1 - 60.0, &pose)
        } else if idx1 <= 180 {
            let pose = self.cameras.act3.pose(idx1 - 120);
            let act3 = self.render_act3(f1 - 120.0, &pose);
            // Smooth 9-frame white-bar continuity wipe into Act 4 Orbital Globe on frames 172..=180
            if f1 >= 172.0 {
                let wx = continuity_wipe_x_dir(f1, 172.0, WipeDirection::RightToLeft);
                let act4_pose = self.cameras.act4.pose(1);
                let act4_peek = self.render_act4(1.0, &act4_pose);
                svgr!(
                    <g>
                        <defs>
                            <clipPath id="act3-old-clip">
                                <rect x="0" y="0" width={wx} height={HEIGHT} />
                            </clipPath>
                            <clipPath id="act4-new-clip">
                                <rect x={wx} y="0" width={(WIDTH as f64 - wx).max(0.0)} height={HEIGHT} />
                            </clipPath>
                        </defs>
                        <g clip-path="url(#act3-old-clip)">{act3}</g>
                        <g clip-path="url(#act4-new-clip)">{act4_peek}</g>
                        {render_wipe_divider_dir(f1, 172.0, WipeDirection::RightToLeft)}
                    </g>
                )
            } else {
                act3
            }
        } else if idx1 <= 240 {
            let pose = self.cameras.act4.pose(idx1 - 180);
            self.render_act4(f1 - 180.0, &pose)
        } else {
            self.render_act5(f1 - 240.0)
        };

        let sub_y = if idx1 > 240 {
            timing::SUBTITLE_ALT_LOW_Y
        } else {
            timing::SUBTITLE_CALIBRATED_Y
        };
        let subtitle = render_editorial_subtitle(f1, SUBTITLES, sub_y);

        svgr!(
            <svg viewBox="0 0 1080 1920" width="1080" height="1920" xmlns="http://www.w3.org/2000/svg">
                {standard_defs()}
                {world}
                {subtitle}
            </svg>
        )
    }
}

fn main() -> std::process::ExitCode {
    let media = load_fonts();
    let audit_assets = assets::load_audit_assets();
    let video = VisualAuditVideo::new(audit_assets);

    if let Ok(trace_path) = std::env::var("FFRAMES_TRACE_OUT")
        .or_else(|_| std::env::var("GEOVERUM_AUDIT_TRACE"))
    {
        let mut lines = String::with_capacity(TOTAL_FRAMES * 220);
        for f in 1..=TOTAL_FRAMES {
            lines.push_str(&video.trace_for_frame(f).to_json_line());
            lines.push('\n');
        }
        if let Err(err) = std::fs::write(&trace_path, lines) {
            eprintln!("failed to write frame trace to {trace_path}: {err}");
            return std::process::ExitCode::FAILURE;
        }
    }

    fframes::cli::new(
        &video,
        fframes::RenderOptions {
            media: Some(&media),
            ..Default::default()
        },
    )
    .preview(fframes_native_player::cli_preview)
    .renderers(fframes_skia_renderer::cli::SkiaRenderers::gpu(
        fframes_skia_renderer::SkiaPipelineConfig::default(),
    ))
    .run()
}
