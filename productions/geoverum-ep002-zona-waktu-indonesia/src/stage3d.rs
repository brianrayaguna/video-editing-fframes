//! True-3D PBR Stage (`fframes::three_d` + Metal `wgpu`) for Geoverum Ep002.
//!
//! Uses `fframes-geoverum-kit::airliner3d` for procedural PBR 3D commercial jets with real shadows
//! and crisp glowing white 3D coastline rims around staggered Natural Earth 1:10m territory blocks
//! over the full-coverage `110m x 122.8m` Indo-Pacific Mercator earth plane.

use crate::geo_data::{
    BALI_RINGS, BALIKPAPAN_XZ, DENPASAR_XZ, FULL_MAP_H_M, FULL_MAP_W_M, FULL_MAP_Z_CENTER,
    JAKARTA_RINGS, JAKARTA_XZ, JATENG_RINGS, JAVA_EAST_RINGS, JAVA_WEST_RINGS, KAL_EAST_RINGS,
    KAL_WEST_RINGS, MERIDIAN_110E_X, MERIDIAN_115E_X, NGURAH_RAI_XZ, PONTIANAK_XZ, SEMARANG_XZ,
    SINGAPURA_RINGS, SINGAPURA_XZ,
};
use fframes::three_d::{
    Background, Bloom, Camera, Fog, Geometry, Light, Material, Node, Renderer, Rgb, Scene, Texture,
    ToneMapping, Vec2, Vec3, vec2, vec3,
};
use fframes_geoverum_kit::{
    airliner3d::{Airliner3dMeshes, build_territory_rim_tubes},
    camera::{clamp01, ease_in_out_cubic, ease_out_cubic, lerp},
};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::sync::{Arc, OnceLock};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorldStyle {
    TropicalSatellite,
    Historical1963,
}

struct Territory3d {
    meshes: Vec<Arc<Geometry>>,
    rims: Vec<Arc<Geometry>>,
    base_depth: f32,
}

struct CachedAssets {
    map_plane: Arc<Geometry>,
    ocean_skirt: Arc<Geometry>,
    sat_tex: Arc<Texture>,
    hist_tex: Arc<Texture>,

    bali: Territory3d,
    jakarta: Territory3d,
    java_west: Territory3d,
    jateng: Territory3d,
    java_east: Territory3d,
    kal_west: Territory3d,
    kal_east: Territory3d,
    singapura: Territory3d,

    clock_rim: Arc<Geometry>,
    clock_face: Arc<Geometry>,
    clock_post: Arc<Geometry>,
    clock_hand_h: Arc<Geometry>,
    clock_hand_m: Arc<Geometry>,
    beacon_ring: Arc<Geometry>,
    airliner: Airliner3dMeshes,
    meridian_sheet: Arc<Geometry>,
    meridian_core: Arc<Geometry>,
}

fn build_territory(rings: &[&[[f32; 2]]], depth: f32, bevel: f32, rim_r: f32) -> Territory3d {
    let meshes = rings
        .iter()
        .filter(|r| r.len() >= 3)
        .map(|ring| {
            let pts: Vec<Vec2> = ring.iter().map(|&[x, y]| vec2(x, y)).collect();
            Arc::new(Geometry::extrude(&pts, depth, bevel).rotate_x(-FRAC_PI_2))
        })
        .collect();
    let rims = build_territory_rim_tubes(rings, rim_r);
    Territory3d {
        meshes,
        rims,
        base_depth: depth,
    }
}

fn assets() -> &'static CachedAssets {
    static CACHE: OnceLock<CachedAssets> = OnceLock::new();
    CACHE.get_or_init(|| {
        let sat_bytes = include_bytes!("../media/textures/indonesia_satellite_mercator.jpg");
        let hist_bytes = include_bytes!("../media/textures/indonesia_historical_1963_mercator.jpg");
        let sat_tex = Arc::new(Texture::decode(sat_bytes).expect("decode Indonesia satellite texture"));
        let hist_tex = Arc::new(Texture::decode(hist_bytes).expect("decode Indonesia 1963 texture"));

        CachedAssets {
            map_plane: Arc::new(Geometry::plane(FULL_MAP_W_M, FULL_MAP_H_M).rotate_x(-FRAC_PI_2)),
            ocean_skirt: Arc::new(Geometry::plane(280.0, 280.0).rotate_x(-FRAC_PI_2)),
            sat_tex,
            hist_tex,

            bali: build_territory(BALI_RINGS, 0.22, 0.018, 0.026),
            jakarta: build_territory(JAKARTA_RINGS, 0.22, 0.014, 0.022),
            java_west: build_territory(JAVA_WEST_RINGS, 0.14, 0.014, 0.020),
            jateng: build_territory(JATENG_RINGS, 0.18, 0.016, 0.024),
            java_east: build_territory(JAVA_EAST_RINGS, 0.14, 0.014, 0.020),
            kal_west: build_territory(KAL_WEST_RINGS, 0.20, 0.020, 0.032),
            kal_east: build_territory(KAL_EAST_RINGS, 0.20, 0.020, 0.032),
            singapura: build_territory(SINGAPURA_RINGS, 0.22, 0.014, 0.022),

            clock_rim: Arc::new(Geometry::torus(0.32, 0.048, 12, 32)),
            clock_face: Arc::new(Geometry::cylinder(0.29, 0.29, 0.04, 28).rotate_x(FRAC_PI_2)),
            clock_post: Arc::new(Geometry::cylinder(0.032, 0.042, 0.62, 14)),
            clock_hand_h: Arc::new(Geometry::cuboid(0.042, 0.16, 0.022)),
            clock_hand_m: Arc::new(Geometry::cuboid(0.028, 0.23, 0.022)),
            beacon_ring: Arc::new(Geometry::torus(0.35, 0.035, 10, 32).rotate_x(FRAC_PI_2)),
            airliner: Airliner3dMeshes::build(),
            meridian_sheet: Arc::new(Geometry::cuboid(0.04, 0.95, 13.5)),
            meridian_core: Arc::new(Geometry::cuboid(0.055, 0.055, 13.5)),
        }
    })
}

pub fn renderer_3d() -> &'static Renderer {
    static R: OnceLock<Renderer> = OnceLock::new();
    R.get_or_init(|| {
        Renderer::new(1080, 1920)
            .gpu()
            .antialias(true)
            .exposure(1.06)
            .tone_mapping(ToneMapping::Aces)
            .bloom(Bloom {
                threshold: 0.94,
                strength: 0.34,
                radius: 15.0,
            })
    })
}

fn lerp_rgb(a: [f32; 3], b: [f32; 3], t: f32) -> Rgb {
    let k = t.clamp(0.0, 1.0);
    Rgb::srgb(
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    )
}

#[allow(clippy::too_many_arguments)]
fn add_territory_with_rim(
    scene: &mut Scene,
    terr: &Territory3d,
    height_scale: f32,
    y_offset: f32,
    color: Rgb,
    emissive: Rgb,
    emissive_strength: f32,
    rim_color: Option<(Rgb, f32)>,
) {
    if height_scale <= 0.01 {
        return;
    }
    let mat = Material::standard(color)
        .roughness(0.48)
        .metalness(0.14)
        .emissive(emissive, emissive_strength);
    for geo in &terr.meshes {
        scene.add(
            Node::mesh(geo.clone(), mat.clone())
                .at(0.0, y_offset, 0.0)
                .scaled3(1.0, height_scale, 1.0)
                .shadows(true, true),
        );
    }
    if let Some((rc, r_glow)) = rim_color {
        let rim_y = y_offset + terr.base_depth * height_scale * 0.52 + 0.025;
        let rim_mat = Material::glow(rc, r_glow);
        for rim in &terr.rims {
            scene.add(Node::mesh(rim.clone(), rim_mat.clone()).at(0.0, rim_y, 0.0));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn add_3d_clock_tower(
    scene: &mut Scene,
    xz: [f32; 2],
    scale: f32,
    hour_val: f32,
    rim_color: Rgb,
    cam_pos: Vec3,
) {
    if scale <= 0.02 {
        return;
    }
    let a = assets();
    let yaw = (cam_pos.x - xz[0]).atan2(cam_pos.z - xz[1]);
    let dial_y = 0.72 * scale + 0.16;

    scene.add(
        Node::mesh(a.clock_post.clone(), Material::metal(Rgb::srgb8(215, 224, 232), 0.32))
            .at(xz[0], 0.36 * scale + 0.12, xz[1])
            .scaled(scale)
            .shadows(true, true),
    );
    scene.add(
        Node::mesh(a.beacon_ring.clone(), Material::glow(rim_color, 1.45))
            .at(xz[0], 0.22, xz[1])
            .scaled(scale * 0.85),
    );

    let dial_group = scene.add(
        Node::group()
            .at(xz[0], dial_y, xz[1])
            .rotate_y(yaw)
            .scaled(scale),
    );
    scene.add_to(
        dial_group,
        Node::mesh(
            a.clock_rim.clone(),
            Material::standard(rim_color).roughness(0.3).metalness(0.45).emissive(rim_color, 0.75),
        )
        .shadows(true, true),
    );
    scene.add_to(
        dial_group,
        Node::mesh(
            a.clock_face.clone(),
            Material::standard(Rgb::srgb8(18, 28, 36)).roughness(0.35).metalness(0.2),
        )
        .shadows(true, true),
    );

    let h_ang = -(hour_val / 12.0) * TAU;
    let m_ang = -(hour_val.fract()) * TAU;

    let h_pivot = scene.add_to(dial_group, Node::group().at(0.0, 0.0, 0.032).rotate_z(h_ang));
    scene.add_to(
        h_pivot,
        Node::mesh(a.clock_hand_h.clone(), Material::glow(rim_color, 1.9)).at(0.0, 0.068, 0.0),
    );
    let m_pivot = scene.add_to(dial_group, Node::group().at(0.0, 0.0, 0.044).rotate_z(m_ang));
    scene.add_to(
        m_pivot,
        Node::mesh(a.clock_hand_m.clone(), Material::glow(Rgb::srgb8(255, 255, 255), 2.1)).at(0.0, 0.10, 0.0),
    );
}

pub fn render_3d_stage(
    frame_1idx: f64,
    camera: &Camera,
    style: WorldStyle,
) -> fframes::media::ImageData<'static> {
    let a = assets();
    let f = frame_1idx;
    let cam_pos = camera.position;

    let (bg_rgb, fog_rgb, sun_rgb, sun_int, sky_rgb, gnd_rgb, map_tex) = match style {
        WorldStyle::TropicalSatellite => (
            Rgb::srgb8(24, 82, 100),
            Rgb::srgb8(28, 90, 108),
            Rgb::srgb8(255, 249, 236),
            2.35,
            Rgb::srgb8(135, 198, 220),
            Rgb::srgb8(38, 66, 76),
            a.sat_tex.clone(),
        ),
        WorldStyle::Historical1963 => (
            Rgb::srgb8(122, 138, 130),
            Rgb::srgb8(126, 140, 132),
            Rgb::srgb8(255, 242, 216),
            2.15,
            Rgb::srgb8(194, 186, 166),
            Rgb::srgb8(98, 92, 80),
            a.hist_tex.clone(),
        ),
    };

    let mut scene = Scene::new()
        .background(Background::Color(bg_rgb))
        .fog(Fog::Linear {
            color: fog_rgb,
            near: 115.0,
            far: 260.0,
        });

    scene.add(Node::light(Light::sun(sun_rgb, sun_int, vec3(-16.0, 26.0, 11.0))));
    scene.add(Node::light(Light::hemisphere(sky_rgb, gnd_rgb, 0.86)));

    scene.add(
        Node::mesh(
            a.ocean_skirt.clone(),
            Material::standard(bg_rgb).roughness(0.88).metalness(0.05),
        )
        .at(0.0, -0.02, FULL_MAP_Z_CENTER)
        .shadows(false, true),
    );
    scene.add(
        Node::mesh(
            a.map_plane.clone(),
            Material::standard(Rgb::srgb8(255, 255, 255))
                .map(map_tex)
                .roughness(0.84)
                .metalness(0.03),
        )
        .at(0.0, 0.0, FULL_MAP_Z_CENTER)
        .shadows(false, true),
    );

    let cobalt_wib: [f32; 3] = [0.16, 0.45, 0.80];
    let amber_wita: [f32; 3] = [0.95, 0.65, 0.06];
    let teal_hist_wib: [f32; 3] = [0.09, 0.42, 0.56];
    let ochre_hist_wita: [f32; 3] = [0.80, 0.50, 0.14];
    let wib_c = if style == WorldStyle::Historical1963 { teal_hist_wib } else { cobalt_wib };
    let wita_c = if style == WorldStyle::Historical1963 { ochre_hist_wita } else { amber_wita };

    let crisp_white_rim = Rgb::srgb8(245, 252, 255);
    let lime_prov_rim = Rgb::srgb8(216, 232, 74); // Geoverum #d8e84a admin-1 province cascade rim!

    // -------------------------------------------------------------------------
    // East-to-West Staggered Province Cascade synchronized with the 3-Stage Zoom-Out Hook!
    // Bali is immediately alive at frame 1; Java cascades East -> West as the camera zooms out.
    // -------------------------------------------------------------------------
    let bali_rise = ease_out_cubic((f + 4.0) / 14.0) as f32;
    let jeast_rise = ease_out_cubic((f - 82.0) / 14.0) as f32;
    let jateng_rise = ease_out_cubic((f - 88.0) / 14.0) as f32;
    let jwest_rise = ease_out_cubic((f - 94.0) / 14.0) as f32;
    let jkt_rise = ease_out_cubic((f - 98.0) / 14.0) as f32;

    let bali_shift = ease_in_out_cubic((f - 1450.0) / 52.0) as f32;
    let bali_col = lerp_rgb(wib_c, wita_c, bali_shift);
    let bali_h = bali_rise * (1.0 + 0.58 * ease_out_cubic((f - 1445.0) / 26.0) as f32);
    add_territory_with_rim(
        &mut scene,
        &a.bali,
        bali_h,
        0.01,
        bali_col,
        bali_col,
        0.28 + 0.25 * bali_shift,
        Some((crisp_white_rim, 1.35)),
    );

    let jateng_focus = (ease_out_cubic((f - 165.0) / 18.0) * (1.0 - ease_out_cubic((f - 344.0) / 10.0))) as f32;
    let java_base = ease_out_cubic((f - 350.0) / 20.0) as f32;
    add_territory_with_rim(
        &mut scene,
        &a.jakarta,
        (jkt_rise * 1.15).max(java_base * 0.80),
        0.01,
        lerp_rgb(wib_c, wib_c, 0.0),
        Rgb::srgb8(70, 175, 255),
        0.35,
        Some((crisp_white_rim, 1.25)),
    );
    add_territory_with_rim(
        &mut scene,
        &a.java_west,
        (0.48 * jwest_rise).max(java_base * 0.64),
        0.01,
        Rgb::srgb(wib_c[0] * 0.86, wib_c[1] * 0.86, wib_c[2] * 0.90),
        Rgb::srgb8(40, 120, 210),
        0.14,
        Some((lime_prov_rim, 0.72)),
    );
    add_territory_with_rim(
        &mut scene,
        &a.jateng,
        (0.55 * jateng_rise + 0.72 * jateng_focus).max(java_base * 0.74),
        0.01,
        lerp_rgb(wib_c, [0.22, 0.64, 0.94], jateng_focus),
        Rgb::srgb8(60, 165, 255),
        0.22 + 0.30 * jateng_focus,
        Some((if jateng_focus > 0.2 { crisp_white_rim } else { lime_prov_rim }, 1.15)),
    );
    add_territory_with_rim(
        &mut scene,
        &a.java_east,
        (0.48 * jeast_rise).max(java_base * 0.64),
        0.01,
        Rgb::srgb(wib_c[0] * 0.86, wib_c[1] * 0.86, wib_c[2] * 0.90),
        Rgb::srgb8(40, 120, 210),
        0.14,
        Some((lime_prov_rim, 0.72)),
    );

    // Kalimantan West (Kalbar + Kalteng): WITA Gold -> physically splits & shifts to WIB Cobalt at f1570..1635!
    let kal_w_rise = ease_out_cubic((f - 155.0) / 20.0) as f32;
    let kal_w_shift = ease_in_out_cubic((f - 1570.0) / 56.0) as f32;
    let kal_w_col = lerp_rgb(wita_c, wib_c, kal_w_shift);
    let split_pulse = (kal_w_shift * std::f32::consts::PI).sin();
    let kal_w_h = kal_w_rise * (0.95 + 0.45 * split_pulse);
    add_territory_with_rim(
        &mut scene,
        &a.kal_west,
        kal_w_h,
        0.01,
        kal_w_col,
        kal_w_col,
        0.26,
        Some((crisp_white_rim, 1.30)),
    );

    // Kalimantan East (Kaltim + Kalsel): staggered rise after West -> remains WITA Gold!
    let kal_e_rise = ease_out_cubic((f - 355.0) / 22.0) as f32;
    let kal_e_boost = ease_out_cubic((f - 770.0) / 20.0) as f32 * 0.35;
    add_territory_with_rim(
        &mut scene,
        &a.kal_east,
        kal_e_rise * (0.85 + kal_e_boost),
        0.01,
        lerp_rgb(wita_c, wita_c, 0.0),
        lerp_rgb(wita_c, wita_c, 0.0),
        0.25,
        Some((crisp_white_rim, 1.30)),
    );

    // Singapura: rises cleanly in Climax (f1755..1905) in matching UTC+8 Gold with crisp white rim!
    let sg_rise = ease_out_cubic((f - 1755.0) / 20.0) as f32;
    add_territory_with_rim(
        &mut scene,
        &a.singapura,
        sg_rise * 1.45,
        0.01,
        lerp_rgb(wita_c, wita_c, 0.0),
        Rgb::srgb8(255, 210, 60),
        0.48,
        Some((crisp_white_rim, 1.40)),
    );

    // -------------------------------------------------------------------------
    // Vertical 3D Meridian Laser Walls (110°E & 115°E)
    // -------------------------------------------------------------------------
    if (185.0..=354.0).contains(&f) {
        let mp = (ease_out_cubic((f - 185.0) / 16.0) * (1.0 - ease_out_cubic((f - 344.0) / 9.0))) as f32;
        if mp > 0.02 {
            let cyan = Rgb::srgb8(42, 232, 255);
            scene.add(
                Node::mesh(
                    a.meridian_sheet.clone(),
                    Material::unlit(cyan).opacity(0.24 * mp).transparent().double_sided(),
                )
                .at(MERIDIAN_110E_X, 0.48, 2.8)
                .scaled3(1.0, mp, mp),
            );
            scene.add(
                Node::mesh(a.meridian_core.clone(), Material::glow(cyan, 2.2))
                    .at(MERIDIAN_110E_X, 0.16, 2.8)
                    .scaled3(1.0, 1.0, mp),
            );
        }
    }

    if f >= 1090.0 {
        let mp = ease_out_cubic((f - 1090.0) / 24.0) as f32;
        let glow_c = Rgb::srgb8(255, 230, 80);
        scene.add(
            Node::mesh(
                a.meridian_sheet.clone(),
                Material::unlit(glow_c).opacity(0.20 * mp).transparent().double_sided(),
            )
            .at(MERIDIAN_115E_X, 0.45, 2.1)
            .scaled3(1.0, mp, mp),
        );
        scene.add(
            Node::mesh(a.meridian_core.clone(), Material::glow(glow_c, 2.1))
                .at(MERIDIAN_115E_X, 0.18, 2.1)
                .scaled3(1.0, 1.0, mp),
        );
    }

    // -------------------------------------------------------------------------
    // 3D Flight Arches & Procedural PBR 3D Airliners (`fframes-geoverum-kit::airliner3d`)
    // -------------------------------------------------------------------------
    // Act 1A Hook Stage 3: Glowing Cyan Sync Arch shooting West from Bali -> Jakarta as zoom-out completes!
    if (98.0..=154.0).contains(&f) {
        let p = ease_out_cubic((f - 98.0) / 18.0) as f32 * (1.0 - ease_out_cubic((f - 142.0) / 10.0) as f32);
        a.airliner.add_flight_arc(
            &mut scene,
            DENPASAR_XZ,
            JAKARTA_XZ,
            1.75,
            0.050,
            p,
            Rgb::srgb8(42, 232, 255),
            1.9,
            None,
        );
    }

    if (492.0..=775.0).contains(&f) {
        let fade = 1.0 - ease_out_cubic((f - 758.0) / 14.0) as f32;
        let intl_origin = [JAKARTA_XZ[0] - 5.2, JAKARTA_XZ[1] - 4.4];
        let leg1_p = ease_out_cubic((f - 495.0) / 34.0) as f32 * fade;
        let leg2_p = ease_out_cubic((f - 585.0) / 40.0) as f32 * fade;
        let jet1 = if (500.0..=590.0).contains(&f) {
            Some((clamp01((f - 500.0) / 84.0) as f32, 1.25))
        } else {
            None
        };
        let jet2 = if (590.0..=755.0).contains(&f) {
            Some((((f - 590.0) / 82.0).fract() as f32, 1.38))
        } else {
            None
        };
        a.airliner.add_flight_arc(
            &mut scene,
            intl_origin,
            JAKARTA_XZ,
            2.1,
            0.052,
            leg1_p,
            Rgb::srgb8(255, 226, 96),
            1.85,
            jet1,
        );
        a.airliner.add_flight_arc(
            &mut scene,
            JAKARTA_XZ,
            DENPASAR_XZ,
            1.75,
            0.056,
            leg2_p,
            Rgb::srgb8(42, 232, 255),
            2.0,
            jet2,
        );
    }

    if (880.0..=1085.0).contains(&f) {
        let fade = 1.0 - ease_out_cubic((f - 1065.0) / 18.0) as f32;
        let routes: [([f32; 2], f32, Rgb); 3] = [
            ([NGURAH_RAI_XZ[0] + 4.8, NGURAH_RAI_XZ[1] + 2.8], 1.7, Rgb::srgb8(255, 196, 48)),
            ([NGURAH_RAI_XZ[0] + 3.4, NGURAH_RAI_XZ[1] - 5.2], 2.2, Rgb::srgb8(42, 232, 255)),
            (SINGAPURA_XZ, 2.4, Rgb::srgb8(90, 245, 180)),
        ];
        for (idx, &(orig, peak, col)) in routes.iter().enumerate() {
            let start = 885.0 + idx as f64 * 14.0;
            let rp = ease_out_cubic((f - start) / 32.0) as f32 * fade;
            let jet_t = ((f - start).max(0.0) / 74.0).fract() as f32;
            a.airliner
                .add_flight_arc(&mut scene, orig, NGURAH_RAI_XZ, peak, 0.045, rp, col, 1.9, Some((jet_t, 1.10)));
        }

        if f >= 960.0 {
            for k in 0..3 {
                let phase = ((f - 960.0 + k as f64 * 16.0) / 48.0).fract() as f32;
                let r_scale = 0.6 + phase * 6.5;
                let ring_op = (1.0 - phase) * 0.65 * fade;
                scene.add(
                    Node::mesh(
                        a.beacon_ring.clone(),
                        Material::unlit(Rgb::srgb8(42, 232, 255)).opacity(ring_op).transparent(),
                    )
                    .at(NGURAH_RAI_XZ[0], 0.25, NGURAH_RAI_XZ[1])
                    .scaled(r_scale),
                );
            }
        }
    }

    if f >= 1795.0 {
        let p = ease_out_cubic((f - 1795.0) / 34.0) as f32;
        let jet_t = ((f - 1800.0).max(0.0) / 76.0).fract() as f32;
        a.airliner.add_flight_arc(
            &mut scene,
            DENPASAR_XZ,
            SINGAPURA_XZ,
            2.95,
            0.068,
            p,
            Rgb::srgb8(255, 212, 42),
            2.2,
            Some((jet_t, 1.72)),
        );
    }

    // -------------------------------------------------------------------------
    // Physical 3D City Clock Towers
    // -------------------------------------------------------------------------
    let c_wib = Rgb::srgb8(58, 196, 255);
    let c_wita = Rgb::srgb8(255, 198, 36);

    // Hook Bali 3D clock live from frame 1 (compact up close -> scales proportionally as camera zooms out!)
    if (1.0..=154.0).contains(&f) {
        let exit_k = 1.0 - ease_out_cubic((f - 142.0) / 10.0) as f32;
        let tick = (f / 140.0) as f32 * 0.25;
        let bali_zoom_scale = lerp(0.46, 1.12, ease_in_out_cubic(f / 142.0)) as f32;
        let bali_sc = ease_out_cubic((f + 2.0) / 12.0) as f32 * bali_zoom_scale * exit_k;
        add_3d_clock_tower(
            &mut scene,
            [DENPASAR_XZ[0] + 0.12, DENPASAR_XZ[1] - 0.18],
            bali_sc,
            8.0 + tick,
            c_wib,
            cam_pos,
        );

        // Twin Jakarta 3D clock pops in right as Stage 3 Zoom-Out reveals Jakarta ("...sama dengan Jakarta")
        if f >= 98.0 {
            let jkt_sc = ease_out_cubic((f - 98.0) / 12.0) as f32 * 1.12 * exit_k;
            add_3d_clock_tower(&mut scene, JAKARTA_XZ, jkt_sc, 8.0 + tick, c_wib, cam_pos);
        }
    }
    if (168.0..=350.0).contains(&f) {
        let sc = ease_out_cubic((f - 168.0) / 12.0) as f32 * (1.0 - ease_out_cubic((f - 342.0) / 8.0) as f32);
        add_3d_clock_tower(&mut scene, PONTIANAK_XZ, sc * 0.95, 9.0, c_wita, cam_pos);
        add_3d_clock_tower(&mut scene, SEMARANG_XZ, sc * 0.88, 8.0, c_wib, cam_pos);
    }
    if (1416.0..=1544.0).contains(&f) {
        let sc = ease_out_cubic((f - 1416.0) / 12.0) as f32 * (1.0 - ease_out_cubic((f - 1532.0) / 10.0) as f32);
        let shift_p = ease_in_out_cubic((f - 1455.0) / 48.0) as f32;
        let hour = lerp(11.0, 12.0, f64::from(shift_p)) as f32;
        let col = lerp_rgb([0.22, 0.76, 1.0], [1.0, 0.78, 0.14], shift_p);
        // Compact 3D clock offset slightly north of Bali so Bali's extruded golden silhouette stays clearly visible
        add_3d_clock_tower(
            &mut scene,
            [DENPASAR_XZ[0] + 0.25, DENPASAR_XZ[1] - 0.65],
            sc * 0.64,
            hour,
            col,
            cam_pos,
        );
    }
    if (1556.0..=1718.0).contains(&f) {
        let sc = ease_out_cubic((f - 1556.0) / 12.0) as f32 * (1.0 - ease_out_cubic((f - 1705.0) / 12.0) as f32);
        let shift_p = ease_in_out_cubic((f - 1595.0) / 52.0) as f32;
        let hour = lerp(12.0, 11.0, f64::from(shift_p)) as f32;
        let col = lerp_rgb([1.0, 0.78, 0.14], [0.22, 0.76, 1.0], shift_p);
        add_3d_clock_tower(&mut scene, PONTIANAK_XZ, sc * 1.05, hour, col, cam_pos);
        add_3d_clock_tower(&mut scene, BALIKPAPAN_XZ, sc * 1.00, 12.0, c_wita, cam_pos);
    }
    if f >= 1790.0 {
        let sc = ease_out_cubic((f - 1790.0) / 16.0) as f32;
        add_3d_clock_tower(&mut scene, DENPASAR_XZ, sc * 1.15, 8.0, c_wita, cam_pos);
        add_3d_clock_tower(&mut scene, SINGAPURA_XZ, sc * 1.15, 8.0, c_wita, cam_pos);
    }

    renderer_3d().render(&scene, camera)
}
