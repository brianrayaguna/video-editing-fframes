//! Calibrated unclipped 3-octave Deep Glow SVG `<defs>`, fast tight-bound glow variants,
//! zero-blur ambient radial halos, hatch patterns, and organic edge filters.

use fframes::{Svgr, svgr};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlowPreset {
    Crimson,
    Orange,
    RoyalBlue,
    Cyan,
    Emerald,
    Gold,
    EmphasisYellow,
}

impl GlowPreset {
    pub const fn colors(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Crimson => ("#ff0018", "#ff0d22", "#ff4252"),
            Self::Orange => ("#ff6600", "#ff8a24", "#ffe0b5"),
            Self::RoyalBlue => ("#0f52ba", "#2980d5", "#8ec8ff"),
            Self::Cyan => ("#0088ff", "#00c8ff", "#aef2ff"),
            Self::Emerald => ("#00cc1a", "#00ff26", "#b8ffbc"),
            Self::Gold => ("#ffaa00", "#ffe000", "#fff7b2"),
            Self::EmphasisYellow => ("#c8c400", "#f9ff0f", "#ffffb0"),
        }
    }
}

/// Zero-blur radial-gradient ambient glow ellipse (150-190px spread at negligible GPU cost).
pub fn render_ambient_halo_ellipse<'a>(
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    preset: GlowPreset,
    opacity: f64,
) -> Svgr<'a> {
    if opacity <= 0.01 {
        return Svgr::empty();
    }
    let grad_id = match preset {
        GlowPreset::Crimson => "geo-halo-crimson",
        GlowPreset::Orange => "geo-halo-orange",
        GlowPreset::RoyalBlue => "geo-halo-blue",
        GlowPreset::Cyan => "geo-halo-cyan",
        GlowPreset::Emerald => "geo-halo-emerald",
        GlowPreset::Gold => "geo-halo-gold",
        GlowPreset::EmphasisYellow => "geo-halo-yellow",
    };
    svgr!(
        <ellipse
            cx={format!("{cx:.2}")}
            cy={format!("{cy:.2}")}
            rx={format!("{rx:.2}")}
            ry={format!("{ry:.2}")}
            fill={format!("url(#{grad_id})")}
            opacity={format!("{opacity:.4}")}
        />
    )
}

/// Emit standard Geoverum unclipped 3-octave Deep Glow filters, fast tight-bound filters,
/// zero-blur ambient halo gradients, hatch patterns, organic reveal displacement filter,
/// shadows, and vignette into `<defs>`.
pub fn standard_defs<'a>() -> Svgr<'a> {
    svgr!(
        <defs>
            // Unclipped huge-margin 3-octave Deep Glow filters (calibrated to 150-190px reach)
            <filter id="geo-glow-wide" x="-400%" y="-400%" width="900%" height="900%">
                <feGaussianBlur stdDeviation="44" />
            </filter>
            <filter id="geo-glow-mid" x="-250%" y="-250%" width="600%" height="600%">
                <feGaussianBlur stdDeviation="18" />
            </filter>
            <filter id="geo-glow-tight" x="-120%" y="-120%" width="340%" height="340%">
                <feGaussianBlur stdDeviation="4.5" />
            </filter>

            // Tight-bound fast glow variants for moving/animated map labels (lower GPU blur area)
            <filter id="geo-glow-wide-fast" x="-180%" y="-180%" width="460%" height="460%">
                <feGaussianBlur stdDeviation="26" />
            </filter>
            <filter id="geo-glow-mid-fast" x="-120%" y="-120%" width="340%" height="340%">
                <feGaussianBlur stdDeviation="12" />
            </filter>

            // User-space 3-octave Deep Glow for strictly horizontal/vertical lines
            <filter id="geo-line-glow-wide" filterUnits="userSpaceOnUse" x="-400" y="-400" width="3200" height="3600">
                <feGaussianBlur stdDeviation="24" />
            </filter>
            <filter id="geo-line-glow-mid" filterUnits="userSpaceOnUse" x="-400" y="-400" width="3200" height="3600">
                <feGaussianBlur stdDeviation="9" />
            </filter>

            // Border-tuned 3-octave Deep Glow for country/region outlines
            <filter id="geo-border-glow-wide" x="-80%" y="-80%" width="260%" height="260%">
                <feGaussianBlur stdDeviation="24" />
            </filter>
            <filter id="geo-border-glow-mid" x="-50%" y="-50%" width="200%" height="200%">
                <feGaussianBlur stdDeviation="8.5" />
            </filter>
            <filter id="geo-border-glow-tight" x="-30%" y="-30%" width="160%" height="160%">
                <feGaussianBlur stdDeviation="2.8" />
            </filter>

            // Organic fractal/ink-bleed boundary filter for radial territory block reveals
            <filter id="geo-organic-edge" x="-25%" y="-25%" width="150%" height="150%">
                <feTurbulence type="fractalNoise" baseFrequency="0.015" numOctaves="3" seed="7" result="noise" />
                <feDisplacementMap in="SourceGraphic" in2="noise" scale="52" xChannelSelector="R" yChannelSelector="G" />
            </filter>

            // Extruded polygon shadow & typography shadows
            <filter id="geo-extrude-shadow" x="-30%" y="-30%" width="160%" height="160%">
                <feGaussianBlur stdDeviation="8" />
            </filter>
            <filter id="geo-text-shadow" x="-60%" y="-60%" width="220%" height="220%">
                <feGaussianBlur stdDeviation="4" />
            </filter>
            <filter id="geo-sub-shadow" x="-40%" y="-40%" width="180%" height="180%">
                <feGaussianBlur stdDeviation="3.2" />
            </filter>

            // Ambient crimson spill radial gradient for hero emphasis words
            <radialGradient id="geo-ambient-crimson" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="#ff0822" stop-opacity="0.72" />
                <stop offset="32%" stop-color="#d90018" stop-opacity="0.34" />
                <stop offset="68%" stop-color="#990012" stop-opacity="0.12" />
                <stop offset="100%" stop-color="#66000a" stop-opacity="0.0" />
            </radialGradient>

            // Zero-blur ambient halo gradients for all 7 GlowPresets
            <radialGradient id="geo-halo-crimson" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="#ff0d22" stop-opacity="0.68" />
                <stop offset="45%" stop-color="#ff0018" stop-opacity="0.24" />
                <stop offset="100%" stop-color="#ff0018" stop-opacity="0.0" />
            </radialGradient>
            <radialGradient id="geo-halo-orange" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="#ff8a24" stop-opacity="0.68" />
                <stop offset="45%" stop-color="#ff6600" stop-opacity="0.24" />
                <stop offset="100%" stop-color="#ff6600" stop-opacity="0.0" />
            </radialGradient>
            <radialGradient id="geo-halo-blue" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="#2980d5" stop-opacity="0.68" />
                <stop offset="45%" stop-color="#0f52ba" stop-opacity="0.24" />
                <stop offset="100%" stop-color="#0f52ba" stop-opacity="0.0" />
            </radialGradient>
            <radialGradient id="geo-halo-cyan" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="#00c8ff" stop-opacity="0.68" />
                <stop offset="45%" stop-color="#0088ff" stop-opacity="0.24" />
                <stop offset="100%" stop-color="#0088ff" stop-opacity="0.0" />
            </radialGradient>
            <radialGradient id="geo-halo-emerald" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="#00ff26" stop-opacity="0.68" />
                <stop offset="45%" stop-color="#00cc1a" stop-opacity="0.24" />
                <stop offset="100%" stop-color="#00cc1a" stop-opacity="0.0" />
            </radialGradient>
            <radialGradient id="geo-halo-gold" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="#ffe000" stop-opacity="0.68" />
                <stop offset="45%" stop-color="#ffaa00" stop-opacity="0.24" />
                <stop offset="100%" stop-color="#ffaa00" stop-opacity="0.0" />
            </radialGradient>
            <radialGradient id="geo-halo-yellow" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="#f9ff0f" stop-opacity="0.68" />
                <stop offset="45%" stop-color="#c8c400" stop-opacity="0.24" />
                <stop offset="100%" stop-color="#c8c400" stop-opacity="0.0" />
            </radialGradient>

            // Standard diagonal territory hatch pattern (26 deg cream stripes, 14px period)
            <pattern id="geo-territory-hatch" width="14" height="14" patternUnits="userSpaceOnUse" patternTransform="rotate(26)">
                <line x1="0" y1="0" x2="0" y2="14" stroke="#ffefd9" stroke-width="3.6" stroke-opacity="0.42" />
            </pattern>

            // Flood / hazard zone diagonal hatch pattern (-48 deg coastal blue, 8.5px period, 2D FFT calibrated)
            <pattern id="geo-flood-hatch" width="8.5" height="8.5" patternUnits="userSpaceOnUse" patternTransform="rotate(-48)">
                <line x1="0" y1="0" x2="0" y2="8.5" stroke="#3b82b8" stroke-width="2.2" stroke-opacity="0.72" />
            </pattern>

            // Historical cultural/linguistic vertical pinstripe pattern (90 deg white, 12.3px period, 2D FFT calibrated)
            <pattern id="geo-vertical-pinstripe" width="12.3" height="12.3" patternUnits="userSpaceOnUse">
                <line x1="0" y1="0" x2="0" y2="12.3" stroke="#ffffff" stroke-width="1.4" stroke-opacity="0.48" />
            </pattern>

            // Organic cobblestone / fractured bedrock pattern for geological 2D cross-section cutaways
            <pattern id="geo-bedrock-pebbles" width="128" height="128" patternUnits="userSpaceOnUse">
                <rect x="0" y="0" width="128" height="128" fill="#07131d" />
                <ellipse cx="22" cy="24" rx="17" ry="12" transform="rotate(-12 22 24)" fill="#60717b" opacity="0.72" />
                <ellipse cx="64" cy="18" rx="20" ry="11" transform="rotate(8 64 18)" fill="#6f808a" opacity="0.64" />
                <ellipse cx="104" cy="30" rx="15" ry="12" transform="rotate(20 104 30)" fill="#52626c" opacity="0.74" />
                <ellipse cx="38" cy="62" rx="21" ry="13" transform="rotate(14 38 62)" fill="#687882" opacity="0.68" />
                <ellipse cx="88" cy="68" rx="18" ry="12" transform="rotate(-18 88 68)" fill="#5a6a74" opacity="0.72" />
                <ellipse cx="18" cy="100" rx="17" ry="11" transform="rotate(6 18 100)" fill="#6d7e88" opacity="0.66" />
                <ellipse cx="66" cy="102" rx="19" ry="13" transform="rotate(-10 66 102)" fill="#54656f" opacity="0.72" />
                <ellipse cx="108" cy="106" rx="14" ry="11" transform="rotate(15 108 106)" fill="#73848e" opacity="0.62" />
            </pattern>

            // Warm radial sun glow for upper corners of 2D daylight geological cutaways
            <radialGradient id="geo-cutaway-sun" cx="50%" cy="50%" r="50%">
                <stop offset="0%" stop-color="#ffe785" stop-opacity="0.78" />
                <stop offset="48%" stop-color="#ffd55a" stop-opacity="0.28" />
                <stop offset="100%" stop-color="#ffd55a" stop-opacity="0.0" />
            </radialGradient>

            // Moody dramatic cinema edge vignette (up to 34% dark edges)
            <radialGradient id="geo-vignette" cx="50%" cy="50%" r="74%">
                <stop offset="56%" stop-color="#000000" stop-opacity="0.0" />
                <stop offset="100%" stop-color="#000000" stop-opacity="0.34" />
            </radialGradient>

            // Clean daylight satellite vignette (<10% gentle edge falloff)
            <radialGradient id="geo-vignette-daylight" cx="50%" cy="50%" r="78%">
                <stop offset="66%" stop-color="#000000" stop-opacity="0.0" />
                <stop offset="100%" stop-color="#000000" stop-opacity="0.10" />
            </radialGradient>

            // Soft cloud/spotlight feather blur for Fog-of-War & Abyss Spotlight masks
            <filter id="geo-fog-feather" x="-40%" y="-40%" width="180%" height="180%">
                <feGaussianBlur stdDeviation="36" />
            </filter>

            // 45-degree fine white translucent hatch for 360-degree radar radius discs
            <pattern id="geo-radar-hatch" width="12" height="12" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
                <line x1="0" y1="0" x2="0" y2="12" stroke="#ffffff" stroke-width="1.4" stroke-opacity="0.22" />
            </pattern>

            // Cobalt technical blueprint grid (108px major pitch, 3x3 minor subdivisions)
            <pattern id="geo-blueprint-grid" width="108" height="108" patternUnits="userSpaceOnUse">
                <path d="M 36 0 L 36 108 M 72 0 L 72 108 M 0 36 L 108 36 M 0 72 L 108 72" fill="none" stroke="#ffffff" stroke-width="0.8" stroke-opacity="0.09" />
                <path d="M 108 0 L 0 0 0 108" fill="none" stroke="#ffffff" stroke-width="1.3" stroke-opacity="0.22" />
            </pattern>

            // Feathered vertical shadow-curtain wipe gradient
            <linearGradient id="geo-shadow-wipe-grad" x1="0%" y1="0%" x2="100%" y2="0%">
                <stop offset="0%" stop-color="#060a0e" stop-opacity="0.0" />
                <stop offset="28%" stop-color="#060a0e" stop-opacity="0.96" />
                <stop offset="72%" stop-color="#060a0e" stop-opacity="0.96" />
                <stop offset="100%" stop-color="#060a0e" stop-opacity="0.0" />
            </linearGradient>

            // 35mm projector optical magenta-indigo halation gradient
            <radialGradient id="geo-film-halation" cx="50%" cy="48%" r="62%">
                <stop offset="0%" stop-color="#c96ba8" stop-opacity="0.85" />
                <stop offset="55%" stop-color="#6b3268" stop-opacity="0.42" />
                <stop offset="100%" stop-color="#140c1c" stop-opacity="0.0" />
            </radialGradient>
        </defs>
    )
}
