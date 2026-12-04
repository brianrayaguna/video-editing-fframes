//! True-3D Orbital Globe, Geodesic Great-Circle Arcs & Space Starfield (`three_d` feature).
//!
//! Aligned directly to `fframes::three_d::Geometry::sphere` equirectangular UVs (`u = 0` at
//! `-180°` lon, `v = 0` at `+90°` lat) so Natural Earth Earth textures, extruded markers, and
//! geodesic flight/swim arcs match to the exact coordinate.

#![cfg(feature = "three_d")]

use fframes::three_d::{Blending, Geometry, Material, Node, Particle, Rgb, Scene, Vec3, vec3};

/// Convert geographic `(lon_deg, lat_deg)` at `radius` to 3D Cartesian coordinates aligned
/// with `Geometry::sphere` equirectangular UV mapping.
#[inline]
pub fn lonlat_to_sphere_xyz(lon_deg: f32, lat_deg: f32, radius: f32) -> Vec3 {
    let lon = lon_deg.to_radians();
    let lat = lat_deg.to_radians();
    let cos_lat = lat.cos();
    vec3(
        radius * cos_lat * lon.cos(),
        radius * lat.sin(),
        -radius * cos_lat * lon.sin(),
    )
}

/// Build spherical great-circle (SLERP) points hugging a globe of `radius` at height `altitude`,
/// animated cleanly from `0.0..=1.0` along `progress`.
#[allow(clippy::too_many_arguments)]
pub fn build_geodesic_arc_on_sphere(
    lon1_deg: f32,
    lat1_deg: f32,
    lon2_deg: f32,
    lat2_deg: f32,
    radius: f32,
    altitude: f32,
    segments: usize,
    progress: f32,
) -> Vec<Vec3> {
    let p = progress.clamp(0.0, 1.0);
    let n1 = lonlat_to_sphere_xyz(lon1_deg, lat1_deg, 1.0).normalize();
    let n2 = lonlat_to_sphere_xyz(lon2_deg, lat2_deg, 1.0).normalize();
    let dot = n1.dot(n2).clamp(-0.99999, 0.99999);
    let omega = dot.acos();
    let segs = segments.max(4);
    let max_i = ((segs as f32 * p).ceil() as usize).clamp(2, segs);
    let mut pts = Vec::with_capacity(max_i + 1);

    for i in 0..=max_i {
        let t = (i as f32 / segs as f32).min(p);
        let dir = if omega < 1e-4 {
            n1.lerp(n2, t).normalize()
        } else {
            let sin_o = omega.sin();
            let a = ((1.0 - t) * omega).sin() / sin_o;
            let b = (t * omega).sin() / sin_o;
            (n1 * a + n2 * b).normalize()
        };
        let lift = (t * std::f32::consts::PI).sin() * altitude * 0.25 + altitude;
        pts.push(dir * (radius + lift));
    }
    pts
}

/// Populate a deterministic additive 3D starfield shell surrounding an orbital globe scene.
pub fn add_starfield(scene: &mut Scene, count: usize, min_r: f32, max_r: f32, seed: u64) {
    let mut state = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut next_u01 = || -> f32 {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((state >> 40) as f32) / 16_777_216.0
    };

    let mut particles = Vec::with_capacity(count);
    for _ in 0..count {
        let u = next_u01();
        let v = next_u01();
        let theta = u * std::f32::consts::TAU;
        let z = 2.0 * v - 1.0;
        let r_xy = (1.0 - z * z).max(0.0).sqrt();
        let rad = min_r + (max_r - min_r) * next_u01();
        let pos = vec3(rad * r_xy * theta.cos(), rad * z, rad * r_xy * theta.sin());
        let tint = 0.72 + 0.28 * next_u01();
        let col = if next_u01() > 0.7 {
            Rgb::srgb(0.75 * tint, 0.90 * tint, tint)
        } else {
            Rgb::srgb(tint, tint * 0.96, tint * 0.92)
        };
        let size = 0.28 + 0.55 * next_u01().powi(2);
        let op = 0.28 + 0.68 * next_u01();
        particles.push(Particle::new(pos, size, col).opacity(op));
    }
    scene.add(Node::particles(particles, Blending::Additive));
}

/// Add a soft translucent outer atmospheric rim shell around a planetary sphere.
pub fn add_atmosphere_shell(scene: &mut Scene, radius: f32, color: Rgb, opacity: f32) {
    let halo = Geometry::sphere(radius, 48, 32);
    scene.add(
        Node::mesh(
            halo,
            Material::unlit(color)
                .transparent()
                .additive()
                .opacity(opacity)
                .side(fframes::three_d::Side::Back),
        )
        .shadows(false, false),
    );
}
