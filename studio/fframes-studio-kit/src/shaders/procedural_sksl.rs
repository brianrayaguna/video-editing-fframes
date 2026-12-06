//! Procedural `SkSL` shaders: Signed Distance Fields (SDF), FBM/domain-warped noise,
//! and spill-suppressed chroma/luma keying with edge choking.

use std::sync::OnceLock;

use fframes::{Shader, ShaderUniforms};

use super::StudioShader;

const SDF_ROUNDED_BOX_SKSL: &str = r"
uniform float3 iResolution;
uniform float uCornerRadius;
uniform float uFeather;

float sdRoundBox(float2 p, float2 b, float r) {
    float2 q = abs(p) - b + float2(r);
    return length(max(q, float2(0.0))) + min(max(q.x, q.y), 0.0) - r;
}

half4 main(float2 coord) {
    float2 uv = (coord - 0.5 * iResolution.xy) / max(min(iResolution.x, iResolution.y), 1.0);
    float d = sdRoundBox(uv, float2(0.38, 0.28), clamp(uCornerRadius, 0.0, 0.25));
    float a = 1.0 - smoothstep(-uFeather, uFeather, d);
    return half4(half3(a), half(a));
}
";

const FBM_NOISE_SKSL: &str = r"
uniform float3 iResolution;
uniform float iTime;
uniform float uScale;
uniform float uWarpStrength;
uniform float uSpeed;

float hash21(float2 p) {
    p = fract(p * float2(127.1, 311.7));
    p += dot(p, p + 34.5);
    return fract(p.x * p.y);
}

float vnoise(float2 p) {
    float2 i = floor(p);
    float2 f = fract(p);
    float2 u = f * f * (3.0 - 2.0 * f);
    float a = hash21(i);
    float b = hash21(i + float2(1.0, 0.0));
    float c = hash21(i + float2(0.0, 1.0));
    float d = hash21(i + float2(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

float fbm(float2 p) {
    float v = 0.0;
    float amp = 0.5;
    for (int i = 0; i < 4; i++) {
        v += amp * vnoise(p);
        p = p * 2.02 + float2(13.7, 9.2);
        amp *= 0.5;
    }
    return v;
}

half4 main(float2 coord) {
    float2 uv = (coord / max(min(iResolution.x, iResolution.y), 1.0)) * max(uScale, 0.25);
    float t = iTime * uSpeed;
    float2 warp = float2(fbm(uv + float2(t * 0.2, 0.0)), fbm(uv + float2(5.2, t * 0.15)));
    float n = fbm(uv + warp * uWarpStrength);
    return half4(half3(n), 1.0);
}
";

const CHROMA_LUMA_KEY_SKSL: &str = r"
uniform shader uBackdrop;
uniform float3 uKeyRgb;
uniform float uSimilarity;
uniform float uSmoothness;
uniform float uSpillSuppress;
uniform float uEdgeChoke;

float2 rgbToCbCr(float3 c) {
    float cb = -0.168736 * c.r - 0.331264 * c.g + 0.5 * c.b;
    float cr =  0.5 * c.r - 0.418688 * c.g - 0.081312 * c.b;
    return float2(cb, cr);
}

half4 main(float2 coord) {
    half4 src = uBackdrop.eval(coord);
    if (src.a <= 1e-5) {
        return src;
    }
    float3 rgb = clamp(float3(src.rgb) / float(src.a), 0.0, 1.0);
    float dist = distance(rgbToCbCr(rgb), rgbToCbCr(uKeyRgb));
    float baseAlpha = smoothstep(uSimilarity, uSimilarity + max(uSmoothness, 0.01), dist);
    float alpha = clamp((baseAlpha - uEdgeChoke) / max(1.0 - uEdgeChoke, 0.05), 0.0, 1.0) * float(src.a);
    float luma = dot(rgb, float3(0.2126, 0.7152, 0.0722));
    float spillMask = 1.0 - smoothstep(uSimilarity, uSimilarity + max(uSmoothness, 0.01) * 2.5, dist);
    float3 despill = mix(rgb, float3(luma), spillMask * clamp(uSpillSuppress, 0.0, 1.0));
    return half4(half3(clamp(despill, 0.0, 1.0) * alpha), half(alpha));
}
";

/// Anti-aliased SDF rounded box generator.
pub fn sdf_rounded_box(corner_radius: f32, feather: f32) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER
        .get_or_init(|| Shader::sksl(SDF_ROUNDED_BOX_SKSL))
        .clone();
    let uniforms = ShaderUniforms::new()
        .float("uCornerRadius", corner_radius.clamp(0.0, 0.25))
        .float("uFeather", feather.clamp(0.001, 0.2));
    StudioShader::new(shader, uniforms)
}

/// 4-octave domain-warped FBM procedural texture shader.
pub fn fbm_noise(scale: f32, warp_strength: f32, speed: f32) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER.get_or_init(|| Shader::sksl(FBM_NOISE_SKSL)).clone();
    let uniforms = ShaderUniforms::new()
        .float("uScale", scale.clamp(0.25, 32.0))
        .float("uWarpStrength", warp_strength.clamp(0.0, 4.0))
        .float("uSpeed", speed);
    StudioShader::new(shader, uniforms)
}

/// YCbCr chroma keyer over `uBackdrop` with spill suppression and edge choking.
pub fn chroma_luma_key(
    key_rgb: [f32; 3],
    similarity: f32,
    smoothness: f32,
    spill_suppress: f32,
    edge_choke: f32,
) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER
        .get_or_init(|| Shader::sksl(CHROMA_LUMA_KEY_SKSL))
        .clone();
    let uniforms = ShaderUniforms::new()
        .float3("uKeyRgb", key_rgb[0], key_rgb[1], key_rgb[2])
        .float("uSimilarity", similarity.clamp(0.01, 1.0))
        .float("uSmoothness", smoothness.clamp(0.01, 0.5))
        .float("uSpillSuppress", spill_suppress.clamp(0.0, 1.0))
        .float("uEdgeChoke", edge_choke.clamp(0.0, 0.5));
    StudioShader::new(shader, uniforms)
}

#[cfg(all(test, feature = "skia_tests"))]
mod tests {
    use super::*;

    #[test]
    fn procedural_and_keying_shaders_compile_in_skia() {
        let items = [
            sdf_rounded_box(0.2, 0.05),
            fbm_noise(4.0, 0.5, 1.0),
            chroma_luma_key([0.0, 1.0, 0.0], 0.35, 0.1, 0.6, 0.05),
        ];
        for (i, item) in items.iter().enumerate() {
            fframes_skia_renderer::render::compile_shader(&item.shader)
                .unwrap_or_else(|e| panic!("procedural_sksl[{i}] failed: {e}"));
        }
    }
}
