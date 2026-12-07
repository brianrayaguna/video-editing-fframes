//! Primary color grading (linear-light exposure/contrast/pivot/lift/gamma/gain/offset/saturation),
//! ACES/AgX filmic tone-mapping curves, `.cube` 3D LUT parsing, and 3D LUT `SkSL` `uBackdrop` application.

use std::fmt;
use std::sync::OnceLock;

use fframes::{Shader, ShaderUniforms, media::ImageData};

use super::StudioShader;

/// Filmic highlight/shadow roll-off curve applied in linear working light.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToneMapCurve {
    #[default]
    None,
    AcesFitted,
    AgxPunchy,
}

/// Studio primary color grading parameters evaluated in linear-light space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrimaryGrade {
    pub exposure_ev: f32,
    pub contrast: f32,
    pub pivot: f32,
    pub lift: [f32; 3],
    pub gamma: [f32; 3],
    pub gain: [f32; 3],
    pub offset: [f32; 3],
    pub saturation: f32,
    pub tone_map: ToneMapCurve,
    pub dither_lsb: f32,
}

impl Default for PrimaryGrade {
    fn default() -> Self {
        Self {
            exposure_ev: 0.0,
            contrast: 1.0,
            pivot: 0.18,
            lift: [0.0, 0.0, 0.0],
            gamma: [1.0, 1.0, 1.0],
            gain: [1.0, 1.0, 1.0],
            offset: [0.0, 0.0, 0.0],
            saturation: 1.0,
            tone_map: ToneMapCurve::None,
            dither_lsb: 0.5,
        }
    }
}

const PRIMARY_GRADE_SKSL: &str = r"
uniform shader uBackdrop;
uniform float iFrame;
uniform float uExposureEv;
uniform float uContrast;
uniform float uPivot;
uniform float3 uLift;
uniform float3 uGamma;
uniform float3 uGain;
uniform float3 uOffset;
uniform float uSaturation;
uniform float uToneMap;
uniform float uDitherLsb;

float3 srgbToLinear(float3 c) {
    float3 clamped = max(c, float3(1e-5));
    return step(float3(1e-5), c) * pow(clamped, float3(2.2));
}

float3 linearToSrgb(float3 c) {
    float3 clamped = max(c, float3(1e-5));
    return step(float3(1e-5), c) * pow(clamped, float3(1.0 / 2.2));
}

float3 acesFitted(float3 x) {
    float a = 2.51;
    float b = 0.03;
    float c = 2.43;
    float d = 0.59;
    float e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), 0.0, 1.0);
}

float3 agxPunchy(float3 x) {
    float3x3 inset = float3x3(
        0.842479, 0.042328, 0.042376,
        0.078434, 0.878469, 0.078434,
        0.079224, 0.079166, 0.879143
    );
    float3x3 outset = float3x3(
        1.196879, -0.052897, -0.052972,
        -0.098021, 1.151903, -0.098043,
        -0.099030, -0.098961, 1.151074
    );
    float3 v = max(inset * max(x, float3(0.0)), float3(1e-5));
    float3 logv = clamp((log2(v) + 12.47393) / 16.5, 0.0, 1.0);
    float3 x2 = logv * logv;
    float3 x4 = x2 * x2;
    float3 sig = 15.5 * x4 * x2 - 40.14 * x4 * logv + 31.96 * x4 - 6.868 * x2 * logv + 0.4298 * x2 + 0.1191 * logv - 0.00232;
    return clamp(outset * clamp(sig, 0.0, 1.0), 0.0, 1.0);
}

float ign(float2 p) {
    float3 m = float3(0.06711056, 0.00583715, 52.9829189);
    return fract(m.z * fract(dot(p, m.xy)));
}

half4 main(float2 coord) {
    half4 src = uBackdrop.eval(coord);
    if (src.a <= 1e-5) {
        return src;
    }
    float a = float(src.a);
    float3 straight = clamp(float3(src.rgb) / a, 0.0, 1.0);
    float3 lin = srgbToLinear(straight);
    lin *= exp2(uExposureEv);
    float piv = max(uPivot, 0.01);
    lin = piv * step(float3(1e-5), lin) * pow(max(lin / piv, float3(1e-5)), float3(max(uContrast, 0.05)));
    lin = max(lin * uGain + uLift + uOffset, float3(0.0));
    lin = step(float3(1e-5), lin) * pow(max(lin, float3(1e-5)), float3(1.0) / max(uGamma, float3(0.05)));
    float luma = dot(lin, float3(0.2126, 0.7152, 0.0722));
    lin = max(mix(float3(luma), lin, max(uSaturation, 0.0)), float3(0.0));
    if (uToneMap > 0.5 && uToneMap < 1.5) {
        lin = acesFitted(lin);
    } else if (uToneMap >= 1.5) {
        lin = agxPunchy(lin);
    }
    float3 srgb = linearToSrgb(clamp(lin, 0.0, 1.0));
    float dither = (ign(coord + float2(mod(iFrame, 64.0) * 5.588238)) - 0.5) * 2.0 * (uDitherLsb / 255.0);
    float3 outRgb = clamp(srgb + float3(dither), 0.0, 1.0);
    return half4(half3(outRgb * a), src.a);
}
";

const LUT3D_BACKDROP_SKSL: &str = r"
uniform shader uBackdrop;
uniform shader uLutStrip;
uniform float uLutSize;
uniform float uIntensity;

float3 sampleSlice(float r, float g, float bSlice, float n) {
    float x = bSlice * n + r * (n - 1.0) + 0.5;
    float y = g * (n - 1.0) + 0.5;
    return float3(uLutStrip.eval(float2(x, y)).rgb);
}

half4 main(float2 coord) {
    half4 src = uBackdrop.eval(coord);
    if (src.a <= 1e-5) {
        return src;
    }
    float a = float(src.a);
    float n = max(floor(uLutSize), 2.0);
    float3 rgb = clamp(float3(src.rgb) / a, 0.0, 1.0);
    float bScaled = rgb.b * (n - 1.0);
    float b0 = floor(bScaled);
    float b1 = min(b0 + 1.0, n - 1.0);
    float bf = fract(bScaled);
    float3 c0 = sampleSlice(rgb.r, rgb.g, b0, n);
    float3 c1 = sampleSlice(rgb.r, rgb.g, b1, n);
    float3 graded = mix(c0, c1, bf);
    float3 outRgb = mix(rgb, graded, clamp(uIntensity, 0.0, 1.0));
    return half4(half3(clamp(outRgb, 0.0, 1.0) * a), src.a);
}
";

/// Builds a linear-light primary color grading `uBackdrop` shader with ACES/AgX roll-off and IGN dither.
pub fn primary_grade(grade: PrimaryGrade) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER
        .get_or_init(|| Shader::sksl(PRIMARY_GRADE_SKSL))
        .clone();
    let tm = match grade.tone_map {
        ToneMapCurve::None => 0.0,
        ToneMapCurve::AcesFitted => 1.0,
        ToneMapCurve::AgxPunchy => 2.0,
    };
    let uniforms = ShaderUniforms::new()
        .float("uExposureEv", grade.exposure_ev)
        .float("uContrast", grade.contrast)
        .float("uPivot", grade.pivot)
        .float3("uLift", grade.lift[0], grade.lift[1], grade.lift[2])
        .float3("uGamma", grade.gamma[0], grade.gamma[1], grade.gamma[2])
        .float3("uGain", grade.gain[0], grade.gain[1], grade.gain[2])
        .float3("uOffset", grade.offset[0], grade.offset[1], grade.offset[2])
        .float("uSaturation", grade.saturation)
        .float("uToneMap", tm)
        .float("uDitherLsb", grade.dither_lsb.clamp(0.0, 4.0));
    StudioShader::new(shader, uniforms)
}

/// Returns the compile-once 3D LUT `uBackdrop` [`Shader`] expecting a horizontal `N*N x N` strip `uLutStrip`.
pub fn lut3d_shader() -> Shader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    SHADER
        .get_or_init(|| Shader::sksl(LUT3D_BACKDROP_SKSL))
        .clone()
}

/// Applies a horizontal `N*N x N` 3D LUT strip [`ImageData`] over `uBackdrop`.
pub fn lut3d_backdrop(lut_strip: &ImageData<'_>, lut_size: i32, intensity: f32) -> StudioShader {
    let uniforms = ShaderUniforms::new()
        .image("uLutStrip", lut_strip)
        .float("uLutSize", (lut_size.max(2)) as f32)
        .float("uIntensity", intensity.clamp(0.0, 1.0));
    StudioShader::new(lut3d_shader(), uniforms)
}

/// Errors encountered while parsing an Adobe/Resolve `.cube` 3D LUT file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LutError {
    MissingSize,
    InvalidSize(usize),
    ParseFloat(String),
    EntryCountMismatch { expected: usize, actual: usize },
}

impl fmt::Display for LutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSize => write!(f, "missing LUT_3D_SIZE header"),
            Self::InvalidSize(n) => write!(f, "invalid LUT_3D_SIZE {n} (expected 2..=65)"),
            Self::ParseFloat(s) => write!(f, "failed to parse LUT float in line: {s}"),
            Self::EntryCountMismatch { expected, actual } => {
                write!(f, "expected {expected} LUT entries, found {actual}")
            }
        }
    }
}

impl std::error::Error for LutError {}

/// Parsed Adobe/Resolve `.cube` 3D LUT supporting deterministic CPU trilinear interpolation
/// and RGBA horizontal-strip texture export for [`lut3d_backdrop`].
#[derive(Debug, Clone, PartialEq)]
pub struct CubeLut {
    pub size: usize,
    pub domain_min: [f32; 3],
    pub domain_max: [f32; 3],
    pub entries: Vec<[f32; 3]>,
}

impl CubeLut {
    /// Parses a `.cube` 3D LUT text payload (handling `#` comments, `TITLE`, `DOMAIN_MIN`/`MAX`, CRLF).
    pub fn parse(src: &str) -> Result<Self, LutError> {
        let mut size: Option<usize> = None;
        let mut domain_min = [0.0_f32; 3];
        let mut domain_max = [1.0_f32; 3];
        let mut entries = Vec::new();

        for raw_line in src.lines() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() || line.starts_with("TITLE") {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            match parts[0] {
                "LUT_3D_SIZE" => {
                    let n = parts
                        .get(1)
                        .and_then(|s| s.parse::<usize>().ok())
                        .ok_or_else(|| LutError::ParseFloat(line.to_string()))?;
                    if !(2..=65).contains(&n) {
                        return Err(LutError::InvalidSize(n));
                    }
                    size = Some(n);
                }
                "DOMAIN_MIN" if parts.len() >= 4 => {
                    domain_min = [
                        parts[1]
                            .parse()
                            .map_err(|_| LutError::ParseFloat(line.to_string()))?,
                        parts[2]
                            .parse()
                            .map_err(|_| LutError::ParseFloat(line.to_string()))?,
                        parts[3]
                            .parse()
                            .map_err(|_| LutError::ParseFloat(line.to_string()))?,
                    ];
                }
                "DOMAIN_MAX" if parts.len() >= 4 => {
                    domain_max = [
                        parts[1]
                            .parse()
                            .map_err(|_| LutError::ParseFloat(line.to_string()))?,
                        parts[2]
                            .parse()
                            .map_err(|_| LutError::ParseFloat(line.to_string()))?,
                        parts[3]
                            .parse()
                            .map_err(|_| LutError::ParseFloat(line.to_string()))?,
                    ];
                }
                _ if parts.len() == 3 => {
                    let r = parts[0]
                        .parse::<f32>()
                        .map_err(|_| LutError::ParseFloat(line.to_string()))?;
                    let g = parts[1]
                        .parse::<f32>()
                        .map_err(|_| LutError::ParseFloat(line.to_string()))?;
                    let b = parts[2]
                        .parse::<f32>()
                        .map_err(|_| LutError::ParseFloat(line.to_string()))?;
                    entries.push([r, g, b]);
                }
                _ => {}
            }
        }

        let n = size.ok_or(LutError::MissingSize)?;
        let expected = n * n * n;
        if entries.len() != expected {
            return Err(LutError::EntryCountMismatch {
                expected,
                actual: entries.len(),
            });
        }
        Ok(Self {
            size: n,
            domain_min,
            domain_max,
            entries,
        })
    }

    #[inline]
    fn at(&self, r: usize, g: usize, b: usize) -> [f32; 3] {
        // Adobe .cube order: red varies fastest, then green, then blue
        let idx = (b * self.size + g) * self.size + r;
        self.entries[idx]
    }

    /// Trilinearly interpolates an input `[r, g, b]` triplet through the 3D LUT cube.
    pub fn sample_trilinear(&self, rgb: [f32; 3]) -> [f32; 3] {
        let norm = |v: f32, lo: f32, hi: f32| -> f32 {
            let span = (hi - lo).max(1e-6);
            ((v - lo) / span).clamp(0.0, 1.0)
        };
        let n_m1 = (self.size - 1) as f32;
        let rx = norm(rgb[0], self.domain_min[0], self.domain_max[0]) * n_m1;
        let gx = norm(rgb[1], self.domain_min[1], self.domain_max[1]) * n_m1;
        let bx = norm(rgb[2], self.domain_min[2], self.domain_max[2]) * n_m1;

        let r0 = (rx.floor() as usize).min(self.size - 1);
        let g0 = (gx.floor() as usize).min(self.size - 1);
        let b0 = (bx.floor() as usize).min(self.size - 1);
        let r1 = (r0 + 1).min(self.size - 1);
        let g1 = (g0 + 1).min(self.size - 1);
        let b1 = (b0 + 1).min(self.size - 1);
        let rf = rx - (r0 as f32);
        let gf = gx - (g0 as f32);
        let bf = bx - (b0 as f32);

        let mix3 = |a: [f32; 3], b: [f32; 3], t: f32| {
            [
                a[0] + (b[0] - a[0]) * t,
                a[1] + (b[1] - a[1]) * t,
                a[2] + (b[2] - a[2]) * t,
            ]
        };

        let c000 = self.at(r0, g0, b0);
        let c100 = self.at(r1, g0, b0);
        let c010 = self.at(r0, g1, b0);
        let c110 = self.at(r1, g1, b0);
        let c001 = self.at(r0, g0, b1);
        let c101 = self.at(r1, g0, b1);
        let c011 = self.at(r0, g1, b1);
        let c111 = self.at(r1, g1, b1);

        let c00 = mix3(c000, c100, rf);
        let c10 = mix3(c010, c110, rf);
        let c01 = mix3(c001, c101, rf);
        let c11 = mix3(c011, c111, rf);
        let c0 = mix3(c00, c10, gf);
        let c1 = mix3(c01, c11, gf);
        mix3(c0, c1, bf)
    }

    /// Exports the 3D LUT as raw `RGBA8` pixels arranged in an `(size * size) x size` horizontal strip.
    pub fn to_rgba_strip(&self) -> (u32, u32, Vec<u8>) {
        let w = self.size * self.size;
        let h = self.size;
        let mut pixels = vec![0u8; w * h * 4];
        for b in 0..self.size {
            for g in 0..self.size {
                for r in 0..self.size {
                    let x = b * self.size + r;
                    let off = (g * w + x) * 4;
                    let c = self.at(r, g, b);
                    pixels[off] = (c[0].clamp(0.0, 1.0) * 255.0).round() as u8;
                    pixels[off + 1] = (c[1].clamp(0.0, 1.0) * 255.0).round() as u8;
                    pixels[off + 2] = (c[2].clamp(0.0, 1.0) * 255.0).round() as u8;
                    pixels[off + 3] = 255;
                }
            }
        }
        (w as u32, h as u32, pixels)
    }
}

/// Dual-zone cartographic relief and ocean bathymetry grading parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CartographicReliefGrade {
    pub ocean_tint_rgb: [f32; 3],
    pub ocean_depth: f32,
    pub ocean_tint_mix: f32,
    pub land_gamma: f32,
    pub vegetation_depth: f32,
    pub land_contrast: f32,
    pub land_saturation: f32,
    pub land_warmth: f32,
    pub dither_lsb: f32,
}

impl Default for CartographicReliefGrade {
    fn default() -> Self {
        Self {
            ocean_tint_rgb: [0.03, 0.23, 0.31],
            ocean_depth: 0.56,
            ocean_tint_mix: 0.58,
            land_gamma: 1.35,
            vegetation_depth: 0.78,
            land_contrast: 1.22,
            land_saturation: 1.24,
            land_warmth: 0.04,
            dither_lsb: 0.35,
        }
    }
}

const CARTOGRAPHIC_RELIEF_GRADE_SKSL: &str = r"
uniform shader uBackdrop;
uniform float iFrame;
uniform float3 uOceanTint;
uniform float uOceanDepth;
uniform float uOceanTintMix;
uniform float uLandGamma;
uniform float uVegDepth;
uniform float uLandContrast;
uniform float uLandSat;
uniform float uLandWarmth;
uniform float uDitherLsb;

float ign(float2 p) {
    float3 m = float3(0.06711056, 0.00583715, 52.9829189);
    return fract(m.z * fract(dot(p, m.xy)));
}

half4 main(float2 coord) {
    half4 src = uBackdrop.eval(coord);
    if (src.a <= 1e-5) {
        return src;
    }
    float a = float(src.a);
    float3 rgb = clamp(float3(src.rgb) / a, 0.0, 1.0);
    float luma = dot(rgb, float3(0.2126, 0.7152, 0.0722));
    float minCh = min(rgb.r, min(rgb.g, rgb.b));
    float maxCh = max(rgb.r, max(rgb.g, rgb.b));
    float chroma = maxCh - minCh;

    // Protect bright snow and bluish glacier shadows (e.g. Greenland ice sheet) from ocean tinting.
    float snowBright = smoothstep(0.64, 0.80, minCh) * (1.0 - smoothstep(0.14, 0.28, chroma));
    float iceMask = clamp(
        snowBright + smoothstep(0.86, 0.92, minCh) * smoothstep(-0.01, 0.03, rgb.b - rgb.r),
        0.0,
        1.0
    );
    float notIce = 1.0 - iceMask;
    float blueExcess = rgb.b - max(rgb.r, rgb.g * 0.99);
    float oceanMask = smoothstep(0.03, 0.10, blueExcess) * notIce;
    float vegMask = smoothstep(-0.012, 0.030, rgb.g - rgb.r) * (1.0 - oceanMask) * notIce;

    float bathyRelief = clamp((luma - 0.16) * 1.45, 0.0, 1.0);
    float3 deepOcean = rgb * uOceanDepth;
    float3 tintedOcean = mix(deepOcean, uOceanTint * (0.48 + 1.02 * bathyRelief), uOceanTintMix);

    float3 safeRgb = max(rgb, float3(1e-5));
    float3 land = step(float3(1e-5), rgb) * pow(safeRgb, float3(max(uLandGamma, 0.25)));
    float3 vegTarget = land * float3(0.76, 0.96, 0.56) * clamp(uVegDepth, 0.15, 1.2);
    land = mix(land, vegTarget, vegMask);
    land = clamp((land - 0.46) * uLandContrast + 0.46, 0.0, 1.0);
    float landLuma = dot(land, float3(0.2126, 0.7152, 0.0722));
    land = clamp(mix(float3(landLuma), land, uLandSat), 0.0, 1.0);
    land = clamp(land + float3(uLandWarmth, uLandWarmth * 0.12, -uLandWarmth * 0.62) * notIce * (1.0 - vegMask * 0.85), 0.0, 1.0);
    land = mix(land, clamp(rgb * 1.06, 0.0, 1.0), iceMask);

    float3 graded = mix(land, tintedOcean, oceanMask);
    float dither = (ign(coord + float2(mod(iFrame, 64.0) * 5.588238)) - 0.5) * 2.0 * (uDitherLsb / 255.0);
    float3 outRgb = clamp(graded + float3(dither), 0.0, 1.0);
    return half4(half3(outRgb * a), src.a);
}
";

/// Applies dual-zone ocean bathymetry + terrain relief grading over `uBackdrop` in one GPU pass.
pub fn cartographic_relief_grade(grade: CartographicReliefGrade) -> StudioShader {
    static SHADER: OnceLock<Shader> = OnceLock::new();
    let shader = SHADER
        .get_or_init(|| Shader::sksl(CARTOGRAPHIC_RELIEF_GRADE_SKSL))
        .clone();
    let uniforms = ShaderUniforms::new()
        .float3(
            "uOceanTint",
            grade.ocean_tint_rgb[0].clamp(0.0, 1.0),
            grade.ocean_tint_rgb[1].clamp(0.0, 1.0),
            grade.ocean_tint_rgb[2].clamp(0.0, 1.0),
        )
        .float("uOceanDepth", grade.ocean_depth.clamp(0.2, 1.4))
        .float("uOceanTintMix", grade.ocean_tint_mix.clamp(0.0, 1.0))
        .float("uLandGamma", grade.land_gamma.clamp(0.4, 3.2))
        .float("uVegDepth", grade.vegetation_depth.clamp(0.15, 1.2))
        .float("uLandContrast", grade.land_contrast.clamp(0.5, 2.0))
        .float("uLandSat", grade.land_saturation.clamp(0.1, 2.2))
        .float("uLandWarmth", grade.land_warmth.clamp(-0.25, 0.25))
        .float("uDitherLsb", grade.dither_lsb.clamp(0.0, 1.5));
    StudioShader::new(shader, uniforms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_lut_parses_comments_and_samples_identity() {
        let cube = "# test\r\nTITLE \"Id\"\r\nLUT_3D_SIZE 2\r\n0 0 0\r\n1 0 0\r\n0 1 0\r\n1 1 0\r\n0 0 1\r\n1 0 1\r\n0 1 1\r\n1 1 1\r\n";
        let lut = CubeLut::parse(cube).unwrap();
        let mid = lut.sample_trilinear([0.25, 0.5, 0.75]);
        assert!(
            (mid[0] - 0.25).abs() < 1e-5
                && (mid[1] - 0.5).abs() < 1e-5
                && (mid[2] - 0.75).abs() < 1e-5
        );
        let (w, h, rgba) = lut.to_rgba_strip();
        assert_eq!((w, h, rgba.len()), (4, 2, 32));
        assert!(CubeLut::parse("LUT_3D_SIZE 2\n0 0 0\n").is_err());

        let relief = cartographic_relief_grade(CartographicReliefGrade::default());
        assert!(relief.shader.sksl_source().contains("<= 1e-5"));
        assert!(relief.shader.sksl_source().contains("snowBright"));
    }

    #[cfg(feature = "skia_tests")]
    #[test]
    fn color_grade_and_lut3d_shaders_compile_in_skia() {
        fframes_skia_renderer::render::compile_shader(&primary_grade(PrimaryGrade::default()).shader)
            .expect("primary_grade SkSL compile failed");
        fframes_skia_renderer::render::compile_shader(
            &cartographic_relief_grade(CartographicReliefGrade::default()).shader,
        )
        .expect("cartographic_relief_grade SkSL compile failed");
        fframes_skia_renderer::render::compile_shader(&lut3d_shader())
            .expect("lut3d SkSL compile failed");
    }
}
