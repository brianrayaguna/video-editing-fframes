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

const THERMAL_ISOLINE_FIELD_SKSL: &str = r"
uniform float3 iResolution;
uniform float iTime;
uniform float uScale;
uniform float uSpeed;
uniform float uContourDensity;
uniform float uContourOpacity;
uniform float uFieldOpacity;
uniform float3 uLowRgb;
uniform float3 uMidRgb;
uniform float3 uHighRgb;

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
        p = p * 2.03 + float2(11.3, 7.1);
        amp *= 0.5;
    }
    return v;
}

half4 main(float2 coord) {
    float2 res = max(iResolution.xy, float2(1.0));
    float2 norm = coord / res;
    float2 uv = (coord / max(min(res.x, res.y), 1.0)) * max(uScale, 0.5);
    float t = iTime * uSpeed;

    float2 warp = float2(fbm(uv + float2(t * 0.16, 1.7)), fbm(uv + float2(4.9, -t * 0.12)));
    float field = clamp(fbm(uv + warp * 0.85) * 1.18 - 0.08, 0.0, 1.0);

    float3 col = (field < 0.5)
        ? mix(uLowRgb, uMidRgb, field * 2.0)
        : mix(uMidRgb, uHighRgb, (field - 0.5) * 2.0);

    float bands = field * max(uContourDensity, 2.0);
    float edgeDist = abs(fract(bands) - 0.5);
    float isoLine = 1.0 - smoothstep(0.0, 0.045, edgeDist);
    col = mix(col, float3(1.0, 0.98, 0.94), isoLine * clamp(uContourOpacity, 0.0, 1.0));

    float2 edge = smoothstep(float2(0.0), float2(0.08), norm) * smoothstep(float2(0.0), float2(0.08), float2(1.0) - norm);
    float alpha = clamp(edge.x * edge.y * clamp(uFieldOpacity, 0.0, 1.0), 0.0, 1.0);
    return half4(half3(col * alpha), half(alpha));
}
";

/// Configuration for [`thermal_isoline_field`] procedural scientific contour fields.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThermalIsolineSpec {
    pub scale: f32,
    pub speed: f32,
    pub contour_density: f32,
    pub contour_opacity: f32,
    pub field_opacity: f32,
    pub low_rgb: [f32; 3],
    pub mid_rgb: [f32; 3],
    pub high_rgb: [f32; 3],
}

impl Default for ThermalIsolineSpec {
    fn default() -> Self {
        Self {
            scale: 3.4,
            speed: 0.45,
            contour_density: 11.0,
            contour_opacity: 0.28,
            field_opacity: 0.42,
            low_rgb: [0.06, 0.36, 0.62],
            mid_rgb: [0.58, 0.22, 0.56],
            high_rgb: [0.92, 0.20, 0.18],
        }
    }
}

/// Domain-warped FBM scientific thermal/topographic contour isoline field generator.
pub fn thermal_isoline_field(spec: ThermalIsolineSpec) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER
        .get_or_init(|| Shader::sksl(THERMAL_ISOLINE_FIELD_SKSL))
        .clone();
    let uniforms = ShaderUniforms::new()
        .float("uScale", spec.scale.clamp(0.5, 24.0))
        .float("uSpeed", spec.speed)
        .float("uContourDensity", spec.contour_density.clamp(2.0, 32.0))
        .float("uContourOpacity", spec.contour_opacity.clamp(0.0, 1.0))
        .float("uFieldOpacity", spec.field_opacity.clamp(0.0, 1.0))
        .float3(
            "uLowRgb",
            spec.low_rgb[0].clamp(0.0, 1.0),
            spec.low_rgb[1].clamp(0.0, 1.0),
            spec.low_rgb[2].clamp(0.0, 1.0),
        )
        .float3(
            "uMidRgb",
            spec.mid_rgb[0].clamp(0.0, 1.0),
            spec.mid_rgb[1].clamp(0.0, 1.0),
            spec.mid_rgb[2].clamp(0.0, 1.0),
        )
        .float3(
            "uHighRgb",
            spec.high_rgb[0].clamp(0.0, 1.0),
            spec.high_rgb[1].clamp(0.0, 1.0),
            spec.high_rgb[2].clamp(0.0, 1.0),
        );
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
            thermal_isoline_field(ThermalIsolineSpec::default()),
        ];
        for (i, item) in items.iter().enumerate() {
            fframes_skia_renderer::render::compile_shader(&item.shader)
                .unwrap_or_else(|e| panic!("procedural_sksl[{i}] failed: {e}"));
        }
    }
}
