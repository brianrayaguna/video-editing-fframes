//! `SkSL` GPU shader catalog for post-FX, color science, procedural noise/SDF, and keying.
//!
//! Each factory caches its compiled [`fframes::Shader`] in a `OnceLock` so Skia's `RuntimeEffect`
//! program cache hits on every frame while callers pass dynamic per-frame uniforms.

use fframes::{Frame, Shader, ShaderUniforms, media::ImageData};

pub mod color_grade;
pub mod post_fx;
pub mod procedural_sksl;

/// Bundled compile-once [`Shader`] and per-frame [`ShaderUniforms`] ready for `.draw(frame)`.
#[derive(Debug, Clone)]
pub struct StudioShader {
    pub shader: Shader,
    pub uniforms: ShaderUniforms,
}

impl StudioShader {
    pub fn new(shader: Shader, uniforms: ShaderUniforms) -> Self {
        Self { shader, uniforms }
    }

    /// Queues this shader for `frame` and returns an [`ImageData`] for `<image href={...} />`.
    pub fn draw(&self, frame: &Frame) -> ImageData<'static> {
        self.shader.draw(frame, self.uniforms.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::post_fx;

    #[test]
    fn post_fx_shaders_carry_ubackdrop_and_main() {
        let items = [
            post_fx::ign_dither(0.5),
            post_fx::film_grain(0.04, 1.5, true),
            post_fx::halation(0.78, 8.0, 0.35),
            post_fx::radial_ca(2.0),
            post_fx::vignette(0.18, 0.6),
            post_fx::directional_blur(14.0, 0.0, 8),
            post_fx::radial_zoom_blur(0.12, 0.5, 0.5, 10),
            post_fx::heat_haze(3.0, 0.02, 1.5),
            post_fx::radial_zoom_blur(0.12, 0.5, 0.5, 10),
            post_fx::archival_texture(0.08, 0.02),
            post_fx::atmospheric_horizon_haze(0.05, 0.35, [0.58, 0.72, 0.84], 0.45),
            post_fx::tilt_shift_dof(0.52, 0.24, 6.0),
            post_fx::uniform_bokeh_blur(14.0),
        ];
        for item in &items {
            assert!(item.shader.sksl_source().contains("uniform shader uBackdrop"));
            assert!(item.shader.sksl_source().contains("half4 main(float2"));
        }
        for item in [
            post_fx::ign_dither(0.5),
            post_fx::film_grain(0.04, 1.5, true),
            post_fx::halation(0.78, 8.0, 0.35),
            post_fx::radial_ca(2.0),
            post_fx::radial_zoom_blur(0.12, 0.5, 0.5, 10),
            post_fx::archival_texture(0.08, 0.02),
            post_fx::atmospheric_horizon_haze(0.05, 0.35, [0.58, 0.72, 0.84], 0.45),
            post_fx::tilt_shift_dof(0.52, 0.24, 6.0),
            super::color_grade::primary_grade(super::color_grade::PrimaryGrade::default()),
            super::procedural_sksl::chroma_luma_key([0.0, 1.0, 0.0], 0.2, 0.1, 0.5, 0.05),
        ] {
            let src = item.shader.sksl_source();
            assert!(
                src.contains("<= 1e-5"),
                "backdrop shader missing transparent-pixel premultiplied-alpha guard"
            );
            assert!(
                !src.contains("pow(max(c, float3(0.0))")
                    && !src.contains("pow(max(lin, float3(0.0))")
                    && !src.contains("normalize(delta +"),
                "backdrop shader contains GPU NaN hazard"
            );
        }
    }

    #[cfg(feature = "skia_tests")]
    #[test]
    fn all_post_fx_sksl_shaders_compile_in_skia() {
        let items = [
            post_fx::ign_dither(0.5),
            post_fx::film_grain(0.04, 1.5, true),
            post_fx::halation(0.78, 8.0, 0.35),
            post_fx::radial_ca(2.0),
            post_fx::vignette(0.18, 0.6),
            post_fx::directional_blur(14.0, 0.0, 8),
            post_fx::radial_zoom_blur(0.12, 0.5, 0.5, 10),
            post_fx::heat_haze(3.0, 0.02, 1.5),
            post_fx::radial_zoom_blur(0.12, 0.5, 0.5, 10),
            post_fx::archival_texture(0.08, 0.02),
            post_fx::atmospheric_horizon_haze(0.05, 0.35, [0.58, 0.72, 0.84], 0.45),
            post_fx::tilt_shift_dof(0.52, 0.24, 6.0),
            post_fx::uniform_bokeh_blur(14.0),
        ];
        for (idx, item) in items.iter().enumerate() {
            fframes_skia_renderer::render::compile_shader(&item.shader)
                .unwrap_or_else(|e| panic!("SkSL failed for post_fx[{idx}]: {e}"));
        }
    }
}
