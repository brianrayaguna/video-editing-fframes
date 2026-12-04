//! Reusable procedural PBR 3D Airliner & Crisp White 3D Territory Rim helpers (`three_d` feature).
//!
//! Promotes verified True-3D documentary assets into `fframes-geoverum-kit` so every Geoverum
//! episode can render sun-lit 3D commercial jets with real shadows and crisp glowing coastline rims.

#![cfg(feature = "three_d")]

use fframes::three_d::{Geometry, Mat3, Material, Node, Quat, Rgb, Scene, Vec3, vec2, vec3};
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;

/// Cached procedural PBR 3D commercial jet airliner meshes (local `+Z` nose, `+Y` up, `±X` wings).
pub struct Airliner3dMeshes {
    pub body: Arc<Geometry>,
    pub wing_accents: Arc<Geometry>,
    pub tail_fin: Arc<Geometry>,
    pub details: Arc<Geometry>,
}

impl Airliner3dMeshes {
    /// Construct aerodynamic lathe fuselage, swept wings + upturned winglets, horizontal
    /// stabilizers, route-livery vertical tail fin, twin under-wing turbofans, and cockpit glass.
    pub fn build() -> Self {
        let fuselage_profile = [
            vec2(0.000, -0.58),
            vec2(0.030, -0.45),
            vec2(0.068, -0.26),
            vec2(0.084, -0.08),
            vec2(0.084, 0.28),
            vec2(0.072, 0.39),
            vec2(0.046, 0.48),
            vec2(0.018, 0.54),
            vec2(0.000, 0.56),
        ];
        let fuselage = Geometry::lathe(&fuselage_profile, 20).rotate_x(FRAC_PI_2);

        let wing_pts = [
            vec2(0.00, -0.17),
            vec2(-0.56, 0.16),
            vec2(-0.56, 0.24),
            vec2(-0.12, 0.10),
            vec2(0.00, 0.13),
            vec2(0.12, 0.10),
            vec2(0.56, 0.24),
            vec2(0.56, 0.16),
        ];
        let main_wings = Geometry::extrude(&wing_pts, 0.022, 0.007)
            .rotate_x(-FRAC_PI_2)
            .translate(0.0, -0.015, 0.0);

        let winglet_shape = [
            vec2(0.00, 0.00),
            vec2(0.09, 0.00),
            vec2(0.12, 0.085),
            vec2(0.06, 0.085),
        ];
        let left_winglet = Geometry::extrude(&winglet_shape, 0.012, 0.004)
            .rotate_y(FRAC_PI_2)
            .rotate_z(0.24)
            .translate(-0.555, -0.01, -0.155);
        let right_winglet = Geometry::extrude(&winglet_shape, 0.012, 0.004)
            .rotate_y(FRAC_PI_2)
            .rotate_z(-0.24)
            .translate(0.555, -0.01, -0.155);

        let left_stripe = Geometry::extrude(
            &[
                vec2(-0.14, 0.02),
                vec2(-0.55, 0.17),
                vec2(-0.55, 0.235),
                vec2(-0.14, 0.08),
            ],
            0.026,
            0.004,
        )
        .rotate_x(-FRAC_PI_2)
        .translate(0.0, -0.014, 0.0);
        let right_stripe = Geometry::extrude(
            &[
                vec2(0.14, 0.02),
                vec2(0.14, 0.08),
                vec2(0.55, 0.235),
                vec2(0.55, 0.17),
            ],
            0.026,
            0.004,
        )
        .rotate_x(-FRAC_PI_2)
        .translate(0.0, -0.014, 0.0);

        let htail_pts = [
            vec2(0.00, 0.36),
            vec2(-0.22, 0.49),
            vec2(-0.22, 0.55),
            vec2(0.00, 0.50),
            vec2(0.22, 0.55),
            vec2(0.22, 0.49),
        ];
        let htail = Geometry::extrude(&htail_pts, 0.014, 0.004)
            .rotate_x(-FRAC_PI_2)
            .translate(0.0, 0.018, 0.0);

        let body = Geometry::merge([fuselage, main_wings, htail]);
        let wing_accents = Geometry::merge([left_winglet, right_winglet, left_stripe, right_stripe]);

        let vfin_pts = [
            vec2(0.27, 0.03),
            vec2(0.51, 0.02),
            vec2(0.56, 0.27),
            vec2(0.45, 0.27),
        ];
        let tail_fin = Geometry::extrude(&vfin_pts, 0.018, 0.005).rotate_y(FRAC_PI_2);

        let eng_l = Geometry::cylinder(0.034, 0.038, 0.17, 14)
            .rotate_x(FRAC_PI_2)
            .translate(-0.20, -0.056, -0.01);
        let eng_r = Geometry::cylinder(0.034, 0.038, 0.17, 14)
            .rotate_x(FRAC_PI_2)
            .translate(0.20, -0.056, -0.01);
        let cockpit = Geometry::sphere(0.068, 14, 10)
            .scale(0.88, 0.56, 1.35)
            .translate(0.0, 0.034, 0.37);

        let details = Geometry::merge([eng_l, eng_r, cockpit]);

        Self {
            body: Arc::new(body),
            wing_accents: Arc::new(wing_accents),
            tail_fin: Arc::new(tail_fin),
            details: Arc::new(details),
        }
    }

    /// Place a sun-lit PBR 3D jet airliner at `pos`, oriented strictly along 3D tangent `fwd`,
    /// casting soft 3D shadows onto the earth/islands below.
    pub fn add_to_scene(
        &self,
        scene: &mut Scene,
        pos: Vec3,
        fwd: Vec3,
        scale: f32,
        livery_color: Rgb,
        bank_rad: f32,
    ) {
        if scale <= 0.02 {
            return;
        }
        let f_dir = fwd.normalize_or(Vec3::Z);
        let col0 = Vec3::Y.cross(f_dir).normalize_or(Vec3::X);
        let col1 = f_dir.cross(col0).normalize_or(Vec3::Y);
        let rot = Quat::from_mat3(&Mat3::from_cols(col0, col1, f_dir)) * Quat::from_rotation_z(bank_rad);

        let g = scene.add(
            Node::group()
                .at(pos.x, pos.y, pos.z)
                .with_rotation(rot)
                .scaled(scale),
        );

        scene.add_to(
            g,
            Node::mesh(
                self.body.clone(),
                Material::standard(Rgb::srgb8(248, 251, 255))
                    .roughness(0.26)
                    .metalness(0.24)
                    .emissive(Rgb::srgb8(215, 232, 255), 0.22),
            )
            .shadows(true, true),
        );
        scene.add_to(
            g,
            Node::mesh(
                self.wing_accents.clone(),
                Material::standard(livery_color)
                    .roughness(0.28)
                    .metalness(0.22)
                    .emissive(livery_color, 0.38),
            )
            .shadows(true, true),
        );
        scene.add_to(
            g,
            Node::mesh(
                self.tail_fin.clone(),
                Material::standard(livery_color)
                    .roughness(0.30)
                    .metalness(0.20)
                    .emissive(livery_color, 0.55),
            )
            .shadows(true, true),
        );
        scene.add_to(
            g,
            Node::mesh(
                self.details.clone(),
                Material::standard(Rgb::srgb8(28, 40, 54))
                    .roughness(0.18)
                    .metalness(0.75),
            )
            .shadows(true, true),
        );
    }

    /// Build a parabolic 3D flight tube (`Geometry::tube`) from `a` to `b` with an optional
    /// tangent-aligned PBR 3D airliner gliding along the arc.
    #[allow(clippy::too_many_arguments)]
    pub fn add_flight_arc(
        &self,
        scene: &mut Scene,
        a: [f32; 2],
        b: [f32; 2],
        peak_y: f32,
        radius: f32,
        progress: f32,
        color: Rgb,
        glow_intensity: f32,
        jet_cfg: Option<(f32, f32)>,
    ) {
        let p = progress.clamp(0.0, 1.0);
        if p <= 0.02 {
            return;
        }
        let segs = 36usize;
        let max_i = ((segs as f32 * p).ceil() as usize).clamp(2, segs);
        let mut pts = Vec::with_capacity(max_i + 1);
        for i in 0..=max_i {
            let u = (i as f32 / segs as f32).min(p);
            let x = a[0] + (b[0] - a[0]) * u;
            let z = a[1] + (b[1] - a[1]) * u;
            let y = 0.24 + peak_y * 4.0 * u * (1.0 - u);
            pts.push(vec3(x, y, z));
        }
        let tube = Geometry::tube(&pts, radius, 10);
        scene.add(Node::mesh(tube, Material::glow(color, glow_intensity)).shadows(true, false));

        if let Some((jt, base_scale)) = jet_cfg {
            let u = jt.clamp(0.02, 0.98);
            let x = a[0] + (b[0] - a[0]) * u;
            let z = a[1] + (b[1] - a[1]) * u;
            let y = 0.24 + peak_y * 4.0 * u * (1.0 - u) + 0.11;
            let dx = b[0] - a[0];
            let dz = b[1] - a[1];
            let dy = peak_y * 4.0 * (1.0 - 2.0 * u);
            let edge_fade = (u / 0.12).min(1.0) * ((1.0 - u) / 0.12).min(1.0);
            let bank = (u * std::f32::consts::PI).sin() * 0.14;
            self.add_to_scene(
                scene,
                vec3(x, y, z),
                vec3(dx, dy, dz),
                base_scale * edge_fade * p.min(1.0),
                color,
                bank,
            );
        }
    }
}

/// Build crisp Geoverum white coastline perimeter rim tubes (`Geometry::tube`) from 2D extrusion
/// rings `(wx, -wz)` so extruded 3D territories pop crisply against satellite water.
pub fn build_territory_rim_tubes(rings: &[&[[f32; 2]]], tube_radius: f32) -> Vec<Arc<Geometry>> {
    rings
        .iter()
        .filter(|r| r.len() >= 3)
        .map(|ring| {
            let mut pts: Vec<Vec3> = ring.iter().map(|&[x, neg_z]| vec3(x, 0.0, -neg_z)).collect();
            if let Some(&first) = pts.first() {
                pts.push(first);
            }
            Arc::new(Geometry::tube(&pts, tube_radius, 6))
        })
        .collect()
}
