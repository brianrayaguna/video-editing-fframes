//! Reusable procedural PBR 3D Boreal Pine Forest & Biome Props (`three_d` feature).
//!
//! Renders lit, shadow-casting low-poly editorial 3D conifer trees grounded directly onto
//! 3D terrain slabs with batched static geometry (2-3 GPU draw calls for an entire forest)
//! and optional snow-dusted upper crowns for winter/Arctic freeze transitions.

#![cfg(feature = "three_d")]

use fframes::three_d::{Geometry, Material, Node, Rgb, Scene};
use std::sync::Arc;

/// World-space placement of one stylized 3D pine tree on a terrain slab (`Y = 0` ground plane).
#[derive(Debug, Clone, Copy)]
pub struct PineTreePlacement {
    pub x: f32,
    pub z: f32,
    pub scale: f32,
    pub rot_y: f32,
    /// When `true`, this tree participates in winter snow-cap frosting (`snow_amount > 0`).
    pub snow_eligible: bool,
}

/// Batched procedural PBR 3D Boreal Pine Forest meshes for O(1) rendering inside `render_frame`.
pub struct PineForest3dMeshes {
    pub trunks: Arc<Geometry>,
    pub lower_canopy: Arc<Geometry>,
    pub upper_canopy: Arc<Geometry>,
    pub snow_caps: Option<Arc<Geometry>>,
    pub tree_count: usize,
}

impl PineForest3dMeshes {
    /// Build batched 3D pine tree geometries once at startup from a list of world placements.
    ///
    /// Each tree is composed of a tapered cedar trunk plus three faceted, organically rotated
    /// conifer tiers (`flat()` normals for crisp documentary sunlight shading).
    pub fn from_placements(placements: &[PineTreePlacement]) -> Self {
        let mut trunk_parts = Vec::with_capacity(placements.len());
        let mut lower_parts = Vec::with_capacity(placements.len() * 2);
        let mut upper_parts = Vec::with_capacity(placements.len());
        let mut snow_parts = Vec::new();

        for p in placements {
            let s = p.scale.max(0.05);

            // Tapered warm cedar trunk seated cleanly on Y = 0
            let trunk = Geometry::cylinder(0.026 * s, 0.044 * s, 0.24 * s, 6)
                .flat()
                .translate(p.x, 0.12 * s, p.z);
            trunk_parts.push(trunk);

            // Tier 1 (pointed lower spruce boughs)
            let tier1 = Geometry::cone(0.20 * s, 0.44 * s, 7)
                .flat()
                .rotate_y(p.rot_y)
                .translate(p.x, 0.39 * s, p.z);
            // Tier 2 (mid boreal pine crown rotated slightly for natural silhouette)
            let tier2 = Geometry::cone(0.155 * s, 0.40 * s, 7)
                .flat()
                .rotate_y(p.rot_y + 0.48)
                .translate(p.x, 0.64 * s, p.z);
            lower_parts.push(tier1);
            lower_parts.push(tier2);

            // Tier 3 (slender sunlit upper conifer spire)
            let tier3 = Geometry::cone(0.105 * s, 0.34 * s, 7)
                .flat()
                .rotate_y(p.rot_y + 0.94)
                .translate(p.x, 0.87 * s, p.z);
            upper_parts.push(tier3);

            // Crisp frosted snow spire cap preserving dark-green lower bough contrast
            if p.snow_eligible {
                let cap_top = Geometry::cone(0.092 * s, 0.22 * s, 7)
                    .flat()
                    .rotate_y(p.rot_y + 0.94)
                    .translate(p.x, 0.935 * s, p.z);
                let cap_mid = Geometry::cone(0.118 * s, 0.11 * s, 7)
                    .flat()
                    .rotate_y(p.rot_y + 0.48)
                    .translate(p.x, 0.77 * s, p.z);
                snow_parts.push(cap_top);
                snow_parts.push(cap_mid);
            }
        }

        let trunks = if trunk_parts.is_empty() {
            Geometry::cuboid(0.001, 0.001, 0.001)
        } else {
            Geometry::merge(trunk_parts)
        };
        let lower_canopy = if lower_parts.is_empty() {
            Geometry::cuboid(0.001, 0.001, 0.001)
        } else {
            Geometry::merge(lower_parts)
        };
        let upper_canopy = if upper_parts.is_empty() {
            Geometry::cuboid(0.001, 0.001, 0.001)
        } else {
            Geometry::merge(upper_parts)
        };
        let snow_caps = if snow_parts.is_empty() {
            None
        } else {
            Some(Arc::new(Geometry::merge(snow_parts)))
        };

        Self {
            trunks: Arc::new(trunks),
            lower_canopy: Arc::new(lower_canopy),
            upper_canopy: Arc::new(upper_canopy),
            snow_caps,
            tree_count: placements.len(),
        }
    }

    /// Add the entire batched 3D boreal pine forest to `scene` with animated vertical growth
    /// (`height_scale` in `0.0..=1.0`), palette mood (`dark_analytical`), and snow frosting
    /// (`snow_amount` in `0.0..=1.0`). Casts real directional shadows onto the terrain slab.
    pub fn add_to_scene(
        &self,
        scene: &mut Scene,
        height_scale: f32,
        dark_analytical: bool,
        snow_amount: f32,
    ) {
        let hs = height_scale.clamp(0.0, 1.5);
        if self.tree_count == 0 || hs <= 0.03 {
            return;
        }
        let snow = snow_amount.clamp(0.0, 1.0);

        let root = scene.add(Node::group().scaled3(1.0, hs, 1.0));

        let (trunk_col, lower_col, upper_col) = if dark_analytical {
            (
                Rgb::srgb8(76, 56, 42),
                Rgb::srgb8(26, 78, 62),
                Rgb::srgb8(42, 118, 86),
            )
        } else {
            (
                Rgb::srgb8(98, 66, 40),
                Rgb::srgb8(24, 86, 48),
                Rgb::srgb8(46, 128, 66),
            )
        };

        scene.add_to(
            root,
            Node::mesh(
                self.trunks.clone(),
                Material::standard(trunk_col).roughness(0.90).metalness(0.02),
            )
            .shadows(true, true),
        );
        scene.add_to(
            root,
            Node::mesh(
                self.lower_canopy.clone(),
                Material::standard(lower_col)
                    .roughness(0.84)
                    .metalness(0.02)
                    .emissive(lower_col, if dark_analytical { 0.16 } else { 0.06 }),
            )
            .shadows(true, true),
        );
        scene.add_to(
            root,
            Node::mesh(
                self.upper_canopy.clone(),
                Material::standard(upper_col)
                    .roughness(0.78)
                    .metalness(0.02)
                    .emissive(upper_col, if dark_analytical { 0.22 } else { 0.10 }),
            )
            .shadows(true, true),
        );

        if snow > 0.04
            && let Some(caps) = &self.snow_caps
        {
            // Scale snow crowns in smoothly as the Arctic freeze advances
            let snow_y = 0.72 + 0.28 * snow;
            scene.add_to(
                root,
                Node::mesh(
                    caps.clone(),
                    Material::standard(Rgb::srgb8(232, 246, 255))
                        .roughness(0.55)
                        .metalness(0.04)
                        .emissive(Rgb::srgb8(190, 232, 255), 0.24 * snow),
                )
                .scaled3(1.0, snow_y, 1.0)
                .shadows(false, true),
            );
        }
    }
}
