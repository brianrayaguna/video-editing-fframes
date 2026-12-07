//! `uBackdrop` post-processing `SkSL` shaders: IGN dithering, film grain, halation,
//! radial chromatic aberration, natural vignette, 2D directional motion blur, radial zoom blur,
//! heat haze, archival texture, atmospheric horizon haze, and tilt-shift depth of field.

use std::sync::OnceLock;

use fframes::{Shader, ShaderUniforms};

use super::StudioShader;

const IGN_DITHER_SKSL: &str = r"
uniform shader uBackdrop;
uniform float iFrame;
uniform float uStrengthLsb;

float ign(float2 p) {
    float3 magic = float3(0.06711056, 0.00583715, 52.9829189);
    return fract(magic.z * fract(dot(p, magic.xy)));
}

half4 main(float2 coord) {
    half4 c = uBackdrop.eval(coord);
    if (c.a <= 1e-5) {
        return c;
    }
    float a = float(c.a);
    float3 baseRgb = float3(c.rgb) / a;
    float2 jittered = coord + float2(mod(iFrame, 64.0) * 5.588238, mod(iFrame, 64.0) * 5.588238);
    float n = (ign(jittered) - 0.5) * 2.0 * (uStrengthLsb / 255.0);
    float3 rgb = clamp(baseRgb + float3(n), 0.0, 1.0);
    return half4(half3(rgb * a), c.a);
}
";

const FILM_GRAIN_SKSL: &str = r"
uniform shader uBackdrop;
uniform float iFrame;
uniform float uIntensity;
uniform float uSizePx;
uniform float uMono;

float hash21(float2 p) {
    p = fract(p * float2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

half4 main(float2 coord) {
    half4 c = uBackdrop.eval(coord);
    if (c.a <= 1e-5) {
        return c;
    }
    float a = float(c.a);
    float3 baseRgb = float3(c.rgb) / a;
    float sz = max(uSizePx, 0.5);
    float2 cell = floor(coord / sz);
    float seed = mod(iFrame, 1024.0) * 17.13;
    float gR = hash21(cell + float2(seed, 1.37)) - 0.5;
    float gG = hash21(cell + float2(seed + 19.1, 7.91)) - 0.5;
    float gB = hash21(cell + float2(seed + 41.7, 3.19)) - 0.5;
    float3 grain = mix(float3(gR, gG, gB), float3(gR), clamp(uMono, 0.0, 1.0));
    float luma = dot(baseRgb, float3(0.2126, 0.7152, 0.0722));
    float midWeight = 1.0 - abs(luma - 0.5) * 1.4;
    float3 outRgb = clamp(baseRgb + grain * uIntensity * max(midWeight, 0.25), 0.0, 1.0);
    return half4(half3(outRgb * a), c.a);
}
";

const HALATION_SKSL: &str = r"
uniform shader uBackdrop;
uniform float uThreshold;
uniform float uRadiusPx;
uniform float uIntensity;

half4 main(float2 coord) {
    half4 base = uBackdrop.eval(coord);
    if (base.a <= 1e-5) {
        return base;
    }
    float a = float(base.a);
    float3 baseRgb = float3(base.rgb) / a;
    float r = max(uRadiusPx, 1.0);
    float3 accum = float3(0.0);
    float weightSum = 0.0;
    for (int i = 0; i < 8; i++) {
        float ang = float(i) * 0.78539816;
        float2 dir = float2(cos(ang), sin(ang));
        for (int ring = 1; ring <= 2; ring++) {
            float rad = r * (float(ring) * 0.5);
            float w = 1.0 / float(ring);
            half4 s = uBackdrop.eval(coord + dir * rad);
            if (s.a > 1e-5) {
                float3 sRgb = float3(s.rgb) / float(s.a);
                float lum = dot(sRgb, float3(0.2126, 0.7152, 0.0722));
                float hi = smoothstep(uThreshold, 1.0, lum);
                accum += float3(s.rgb) * hi * w;
            }
            weightSum += w;
        }
    }
    float3 glow = (accum / max(weightSum, 1.0)) * float3(1.0, 0.32, 0.08) * uIntensity;
    float3 outRgb = clamp(baseRgb + glow, 0.0, 1.0);
    return half4(half3(outRgb * a), base.a);
}
";

const RADIAL_CA_SKSL: &str = r"
uniform shader uBackdrop;
uniform float3 iResolution;
uniform float uStrengthPx;

half4 main(float2 coord) {
    half4 g = uBackdrop.eval(coord);
    if (g.a <= 1e-5) {
        return g;
    }
    float a = float(g.a);
    float3 baseRgb = float3(g.rgb) / a;
    float2 center = iResolution.xy * 0.5;
    float2 delta = coord - center;
    float len = length(delta);
    float2 dir = (len > 1e-5) ? (delta / len) : float2(0.0, 0.0);
    float2 norm = delta / max(min(iResolution.x, iResolution.y) * 0.5, 1.0);
    float edge = clamp(dot(norm, norm), 0.0, 1.5);
    float2 offset = dir * (uStrengthPx * edge);
    half4 sr = uBackdrop.eval(coord + offset);
    half4 sb = uBackdrop.eval(coord - offset);
    float r = (sr.a > 1e-5) ? (float(sr.r) / float(sr.a)) : baseRgb.r;
    float b = (sb.a > 1e-5) ? (float(sb.b) / float(sb.a)) : baseRgb.b;
    float3 outRgb = clamp(float3(r, baseRgb.g, b), 0.0, 1.0);
    return half4(half3(outRgb * a), g.a);
}
";

const VIGNETTE_SKSL: &str = r"
uniform shader uBackdrop;
uniform float3 iResolution;
uniform float uFalloff;
uniform float uSmoothness;

half4 main(float2 coord) {
    half4 c = uBackdrop.eval(coord);
    float2 uv = (coord / max(iResolution.xy, float2(1.0))) * 2.0 - 1.0;
    float d = length(uv);
    float mask = 1.0 - smoothstep(1.0 - clamp(uSmoothness, 0.05, 0.95), 1.45, d) * clamp(uFalloff, 0.0, 1.0);
    return half4(c.rgb * half(mask), c.a);
}
";

const DIRECTIONAL_BLUR_SKSL: &str = r"
uniform shader uBackdrop;
uniform float2 uVelocityPx;
uniform float uSamples;

half4 main(float2 coord) {
    float n = clamp(floor(uSamples), 1.0, 12.0);
    float4 acc = float4(0.0);
    float count = 0.0;
    for (int i = 0; i < 12; i++) {
        if (float(i) >= n) {
            break;
        }
        float t = (n <= 1.0) ? 0.0 : (float(i) / (n - 1.0) - 0.5);
        // 180-degree shutter spans 0.5 * velocity around the frame instant
        acc += float4(uBackdrop.eval(coord + uVelocityPx * (0.5 * t)));
        count += 1.0;
    }
    return half4(acc / max(count, 1.0));
}
";

const RADIAL_ZOOM_BLUR_SKSL: &str = r"
uniform shader uBackdrop;
uniform float3 iResolution;
uniform float uStrength;
uniform float2 uCenterNorm;
uniform float uSamples;

half4 main(float2 coord) {
    half4 base = uBackdrop.eval(coord);
    if (base.a <= 1e-5) {
        return base;
    }
    float s = clamp(uStrength, 0.0, 0.45);
    if (s <= 1e-4) {
        return base;
    }
    float n = clamp(floor(uSamples), 2.0, 12.0);
    float2 center = iResolution.xy * uCenterNorm;
    float2 toPixel = coord - center;
    float4 acc = float4(0.0);
    float weightSum = 0.0;
    for (int i = 0; i < 12; i++) {
        if (float(i) >= n) {
            break;
        }
        float f = float(i) / max(n - 1.0, 1.0);
        float scale = 1.0 - s * f;
        float w = 1.0 - 0.35 * f;
        acc += float4(uBackdrop.eval(center + toPixel * scale)) * w;
        weightSum += w;
    }
    return half4(acc / max(weightSum, 1.0));
}
";

const HEAT_HAZE_SKSL: &str = r"
uniform shader uBackdrop;
uniform float iTime;
uniform float uAmplitudePx;
uniform float uFreq;
uniform float uSpeed;

half4 main(float2 coord) {
    float t = iTime * uSpeed;
    float wx = sin(coord.y * uFreq + t * 2.1) + 0.5 * sin(coord.y * uFreq * 2.3 - t * 1.4);
    float wy = cos(coord.x * uFreq * 0.8 + t * 1.7);
    float2 displaced = coord + float2(wx, wy * 0.4) * uAmplitudePx;
    return uBackdrop.eval(displaced);
}
";

const ARCHIVAL_TEXTURE_SKSL: &str = r"
uniform shader uBackdrop;
uniform float iFrame;
uniform float uPaperStrength;
uniform float uDustDensity;

float hash21(float2 p) {
    p = fract(p * float2(234.34, 435.345));
    p += dot(p, p + 34.23);
    return fract(p.x * p.y);
}

half4 main(float2 coord) {
    half4 c = uBackdrop.eval(coord);
    if (c.a <= 1e-5) {
        return c;
    }
    float a = float(c.a);
    float3 baseRgb = float3(c.rgb) / a;
    float fiber = (hash21(floor(coord * 0.5)) - 0.5) * 0.6
        + (hash21(floor(float2(coord.x * 0.15, coord.y * 0.8))) - 0.5) * 0.4;
    float3 paper = baseRgb + float3(fiber * uPaperStrength);
    float dustSeed = hash21(floor(coord * 0.25) + float2(mod(iFrame, 300.0) * 13.7, 9.2));
    float dust = step(1.0 - clamp(uDustDensity * 0.05, 0.0, 0.05), dustSeed);
    float3 outRgb = clamp(mix(paper, float3(0.95, 0.92, 0.85), dust * 0.35), 0.0, 1.0);
    return half4(half3(outRgb * a), c.a);
}
";

const ATMOSPHERIC_HORIZON_HAZE_SKSL: &str = r"
uniform shader uBackdrop;
uniform float3 iResolution;
uniform float uHorizonY;
uniform float uHazeHeight;
uniform float3 uHazeRgb;
uniform float uStrength;

half4 main(float2 coord) {
    half4 c = uBackdrop.eval(coord);
    if (c.a <= 1e-5) {
        return c;
    }
    float a = float(c.a);
    float3 baseRgb = float3(c.rgb) / a;
    float yNorm = coord.y / max(iResolution.y, 1.0);
    float span = max(uHazeHeight, 0.01);
    float t = clamp(1.0 - (yNorm - uHorizonY) / span, 0.0, 1.0);
    float scatter = t * t * (3.0 - 2.0 * t);
    float fog = clamp(scatter * uStrength, 0.0, 1.0);
    float3 outRgb = clamp(mix(baseRgb, uHazeRgb, fog), 0.0, 1.0);
    return half4(half3(outRgb * a), c.a);
}
";

const TILT_SHIFT_DOF_SKSL: &str = r"
uniform shader uBackdrop;
uniform float3 iResolution;
uniform float uFocusY;
uniform float uBandHeight;
uniform float uMaxBlurPx;

half4 main(float2 coord) {
    half4 base = uBackdrop.eval(coord);
    if (base.a <= 1e-5) {
        return base;
    }
    float yNorm = coord.y / max(iResolution.y, 1.0);
    float dist = abs(yNorm - uFocusY);
    float halfBand = max(uBandHeight * 0.5, 0.01);
    float coc = smoothstep(halfBand, halfBand + 0.28, dist);
    float radius = coc * uMaxBlurPx;
    if (radius <= 0.35) {
        return base;
    }
    float4 acc = float4(base);
    float weightSum = 1.0;
    for (int i = 0; i < 8; i++) {
        float ang = float(i) * 0.78539816;
        float2 dir = float2(cos(ang), sin(ang));
        for (int ring = 1; ring <= 2; ring++) {
            float rad = radius * (float(ring) * 0.5);
            float w = 1.0 / (0.65 + 0.55 * float(ring));
            acc += float4(uBackdrop.eval(coord + dir * rad)) * w;
            weightSum += w;
        }
    }
    return half4(acc / max(weightSum, 1.0));
}
";

/// Jimenez Interleaved Gradient Noise dithering (`±0.5 LSB`) preventing 8-bit gradient banding on Skia surfaces.
pub fn ign_dither(strength_lsb: f32) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER.get_or_init(|| Shader::sksl(IGN_DITHER_SKSL)).clone();
    let uniforms = ShaderUniforms::new().float("uStrengthLsb", strength_lsb.clamp(0.0, 4.0));
    StudioShader::new(shader, uniforms)
}

/// Dynamic per-frame film grain weighted toward midtones.
pub fn film_grain(intensity: f32, size_px: f32, monochrome: bool) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER.get_or_init(|| Shader::sksl(FILM_GRAIN_SKSL)).clone();
    let uniforms = ShaderUniforms::new()
        .float("uIntensity", intensity.clamp(0.0, 0.5))
        .float("uSizePx", size_px.clamp(0.5, 8.0))
        .float("uMono", if monochrome { 1.0 } else { 0.0 });
    StudioShader::new(shader, uniforms)
}

/// Warm optical halation scattering red-orange glow around bright highlight edges.
pub fn halation(threshold: f32, radius_px: f32, intensity: f32) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER.get_or_init(|| Shader::sksl(HALATION_SKSL)).clone();
    let uniforms = ShaderUniforms::new()
        .float("uThreshold", threshold.clamp(0.1, 0.99))
        .float("uRadiusPx", radius_px.clamp(1.0, 32.0))
        .float("uIntensity", intensity.clamp(0.0, 2.0));
    StudioShader::new(shader, uniforms)
}

/// Edge-weighted radial chromatic aberration dispersing R/G/B toward frame corners.
pub fn radial_ca(strength_px: f32) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER.get_or_init(|| Shader::sksl(RADIAL_CA_SKSL)).clone();
    let uniforms = ShaderUniforms::new().float("uStrengthPx", strength_px.clamp(0.0, 16.0));
    StudioShader::new(shader, uniforms)
}

/// Smooth optical lens vignetting (`falloff` in `0..1`, `smoothness` in `0.05..0.95`).
pub fn vignette(falloff: f32, smoothness: f32) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER.get_or_init(|| Shader::sksl(VIGNETTE_SKSL)).clone();
    let uniforms = ShaderUniforms::new()
        .float("uFalloff", falloff.clamp(0.0, 1.0))
        .float("uSmoothness", smoothness.clamp(0.05, 0.95));
    StudioShader::new(shader, uniforms)
}

/// 180-degree shutter 2D directional motion blur sampling `uBackdrop` along `(vx_px, vy_px)`.
pub fn directional_blur(vx_px: f32, vy_px: f32, samples: i32) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER
        .get_or_init(|| Shader::sksl(DIRECTIONAL_BLUR_SKSL))
        .clone();
    let uniforms = ShaderUniforms::new()
        .float2("uVelocityPx", vx_px, vy_px)
        .float("uSamples", (samples.clamp(1, 12)) as f32);
    StudioShader::new(shader, uniforms)
}

/// Center-anchored radial zoom-blur warp over `uBackdrop` for seamless aerial-to-interior dives.
pub fn radial_zoom_blur(
    strength: f32,
    center_x_norm: f32,
    center_y_norm: f32,
    samples: i32,
) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER
        .get_or_init(|| Shader::sksl(RADIAL_ZOOM_BLUR_SKSL))
        .clone();
    let uniforms = ShaderUniforms::new()
        .float("uStrength", strength.clamp(0.0, 0.45))
        .float2(
            "uCenterNorm",
            center_x_norm.clamp(0.0, 1.0),
            center_y_norm.clamp(0.0, 1.0),
        )
        .float("uSamples", (samples.clamp(2, 12)) as f32);
    StudioShader::new(shader, uniforms)
}

/// Procedural refraction / heat haze displacement over `uBackdrop`.
pub fn heat_haze(amplitude_px: f32, freq: f32, speed: f32) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER.get_or_init(|| Shader::sksl(HEAT_HAZE_SKSL)).clone();
    let uniforms = ShaderUniforms::new()
        .float("uAmplitudePx", amplitude_px.clamp(0.0, 24.0))
        .float("uFreq", freq.clamp(0.001, 0.5))
        .float("uSpeed", speed);
    StudioShader::new(shader, uniforms)
}

/// Tactile archival paper fiber and subtle per-frame micro-dust overlay.
pub fn archival_texture(paper_strength: f32, dust_density: f32) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER
        .get_or_init(|| Shader::sksl(ARCHIVAL_TEXTURE_SKSL))
        .clone();
    let uniforms = ShaderUniforms::new()
        .float("uPaperStrength", paper_strength.clamp(0.0, 0.4))
        .float("uDustDensity", dust_density.clamp(0.0, 1.0));
    StudioShader::new(shader, uniforms)
}

/// Aerial-perspective atmospheric haze blending smoothly over the upper horizon band.
///
/// `horizon_y_norm` sets the top horizon anchor (`0.0` = top of frame, `1.0` = bottom),
/// `haze_height_norm` controls vertical falloff depth, and `color_rgb` is normalized sRGB `[0..1]`.
pub fn atmospheric_horizon_haze(
    horizon_y_norm: f32,
    haze_height_norm: f32,
    color_rgb: [f32; 3],
    strength: f32,
) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER
        .get_or_init(|| Shader::sksl(ATMOSPHERIC_HORIZON_HAZE_SKSL))
        .clone();
    let uniforms = ShaderUniforms::new()
        .float("uHorizonY", horizon_y_norm.clamp(-0.5, 1.0))
        .float("uHazeHeight", haze_height_norm.clamp(0.01, 1.5))
        .float3(
            "uHazeRgb",
            color_rgb[0].clamp(0.0, 1.0),
            color_rgb[1].clamp(0.0, 1.0),
            color_rgb[2].clamp(0.0, 1.0),
        )
        .float("uStrength", strength.clamp(0.0, 1.0));
    StudioShader::new(shader, uniforms)
}

/// Optical tilt-shift depth of field keeping a horizontal focal band sharp while softening
/// distant horizon and near foreground planes.
pub fn tilt_shift_dof(focus_y_norm: f32, band_height_norm: f32, max_blur_px: f32) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER
        .get_or_init(|| Shader::sksl(TILT_SHIFT_DOF_SKSL))
        .clone();
    let uniforms = ShaderUniforms::new()
        .float("uFocusY", focus_y_norm.clamp(0.0, 1.0))
        .float("uBandHeight", band_height_norm.clamp(0.02, 1.0))
        .float("uMaxBlurPx", max_blur_px.clamp(0.0, 28.0));
    StudioShader::new(shader, uniforms)
}

const UNIFORM_BOKEH_BLUR_SKSL: &str = r"
uniform shader uBackdrop;
uniform float uRadiusPx;

half4 main(float2 coord) {
    half4 base = uBackdrop.eval(coord);
    if (base.a <= 1e-5) {
        return base;
    }
    float r = clamp(uRadiusPx, 0.0, 32.0);
    if (r < 0.25) {
        return base;
    }
    float4 acc = float4(base) * 1.5;
    float wSum = 1.5;
    // 24-tap Vogel golden-angle disk with smooth Gaussian falloff (zero ring banding)
    const float GOLDEN = 2.39996323;
    for (int i = 1; i <= 24; i++) {
        float fi = float(i);
        float frac = sqrt(fi / 24.0);
        float ang = fi * GOLDEN;
        float2 ofs = float2(cos(ang), sin(ang)) * (r * frac);
        float w = exp(-2.2 * frac * frac);
        acc += float4(uBackdrop.eval(coord + ofs)) * w;
        wSum += w;
    }
    return half4(acc / wSum);
}
";

/// Uniform circular 2-ring disc bokeh blur over `uBackdrop` for foreground/background rack-focus `DoF`.
pub fn uniform_bokeh_blur(radius_px: f32) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER
        .get_or_init(|| Shader::sksl(UNIFORM_BOKEH_BLUR_SKSL))
        .clone();
    let uniforms = ShaderUniforms::new().float("uRadiusPx", radius_px.clamp(0.0, 32.0));
    StudioShader::new(shader, uniforms)
}
