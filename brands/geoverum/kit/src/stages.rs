//! Geoverum Show Package recurring visual stages: engineering blueprint grid backdrop and
//! historical parchment ribbon & scroll cards.

use fframes::Svgr;

use crate::svg::{transform_ts, visible_opacity, visible_scaled_opacity};
use crate::theme::{
    ACCENT_YELLOW, BLUEPRINT_GRADIENT_STOPS, BODY_FONT, DISPLAY_FONT, OUTLINE_DARK, PARCHMENT_INK,
    SERIF_FONT,
};

/// Configuration for [`blueprint_grid_stage`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlueprintStageSpec<'a> {
    pub id_suffix: &'a str,
    pub width: f32,
    pub height: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub grid_pitch: f32,
    pub opacity: f32,
}

impl<'a> BlueprintStageSpec<'a> {
    pub const fn new(id_suffix: &'a str, width: f32, height: f32) -> Self {
        Self {
            id_suffix,
            width,
            height,
            pan_x: 0.0,
            pan_y: 0.0,
            grid_pitch: 108.0,
            opacity: 1.0,
        }
    }
}

/// Renders Geoverum's royal-blue radial-vignette engineering blueprint grid stage (World B).
pub fn blueprint_grid_stage(spec: &BlueprintStageSpec<'_>) -> Svgr<'static> {
    let Some(op) = visible_opacity(spec.opacity) else {
        return Svgr::empty();
    };
    let pitch = spec.grid_pitch.max(24.0);
    let sub = pitch * 0.25;
    let grad_id = format!("gv-bp-bg-{}", spec.id_suffix);
    let grad_url = format!("url(#{grad_id})");
    let pat_id = format!("gv-bp-grid-{}", spec.id_suffix);
    let pat_url = format!("url(#{pat_id})");
    let ox = spec.pan_x.rem_euclid(pitch);
    let oy = spec.pan_y.rem_euclid(pitch);
    let pat_tf = format!("translate({ox:.2} {oy:.2})");
    let minor_path = format!(
        "M {sub:.2} 0 V {pitch:.2} M {:.2} 0 V {pitch:.2} M {:.2} 0 V {pitch:.2} M 0 {sub:.2} H {pitch:.2} M 0 {:.2} H {pitch:.2} M 0 {:.2} H {pitch:.2}",
        sub * 2.0,
        sub * 3.0,
        sub * 2.0,
        sub * 3.0
    );
    let major_path = format!("M {pitch:.2} 0 L 0 0 0 {pitch:.2}");

    fframes::svgr!(
        <g opacity={op}>
            <defs>
                <radialGradient id={grad_id} cx="50%" cy="46%" r="68%">
                    <stop offset="0%" stop-color={BLUEPRINT_GRADIENT_STOPS[0]} />
                    <stop offset="58%" stop-color={BLUEPRINT_GRADIENT_STOPS[1]} />
                    <stop offset="100%" stop-color={BLUEPRINT_GRADIENT_STOPS[2]} />
                </radialGradient>
                <pattern
                    id={pat_id}
                    width={pitch}
                    height={pitch}
                    patternUnits="userSpaceOnUse"
                    patternTransform={pat_tf}
                >
                    <path d={minor_path} fill="none" stroke="#82CAFF" stroke-opacity="0.11" stroke-width="1.0" />
                    <path d={major_path} fill="none" stroke="#9BD6FF" stroke-opacity="0.28" stroke-width="1.6" />
                </pattern>
            </defs>
            <rect x="0" y="0" width={spec.width} height={spec.height} fill={grad_url} />
            <rect x="0" y="0" width={spec.width} height={spec.height} fill={pat_url} />
        </g>
    )
}

/// Configuration for [`parchment_ribbon_banner`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibbonBannerSpec<'a> {
    pub label: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub width: f32,
    pub height: f32,
    pub scale: f32,
    pub opacity: f32,
}

impl<'a> RibbonBannerSpec<'a> {
    pub const fn new(label: &'a str, cx: f32, cy: f32) -> Self {
        Self {
            label,
            cx,
            cy,
            width: 320.0,
            height: 64.0,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders a swallowtail historical parchment ribbon banner with bold serif lettering.
pub fn parchment_ribbon_banner(spec: &RibbonBannerSpec<'_>) -> Svgr<'static> {
    let trimmed = spec.label.trim();
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    if trimmed.is_empty() {
        return Svgr::empty();
    }
    let hw = spec.width * 0.5;
    let hh = spec.height * 0.5;
    let notch = (spec.height * 0.32).min(hw * 0.4);
    let pts = format!(
        "{:.1},{:.1} {:.1},{:.1} {:.1},0 {:.1},{:.1} {:.1},{:.1} {:.1},0",
        -hw, -hh, hw, -hh, hw - notch, hw, hh, -hw, hh, -hw + notch
    );
    let tf = transform_ts(spec.cx, spec.cy, spec.scale);
    let font_sz = spec.height * 0.62;
    let ty = font_sz * 0.34;
    let txt = trimmed.to_owned();

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <polygon points={pts.clone()} fill="#000000" fill-opacity="0.28" transform="translate(4 6)" />
            <polygon points={pts} fill="#FAF5E6" stroke={PARCHMENT_INK} stroke-width="3.2" stroke-linejoin="round" />
            <text
                x="0"
                y={ty}
                text-anchor="middle"
                font-family={SERIF_FONT}
                font-size={font_sz}
                font-weight="700"
                letter-spacing="1.2"
                fill={PARCHMENT_INK}
            >
                {txt}
            </text>
        </g>
    )
}

/// Configuration for [`parchment_scroll_card`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrollCardSpec<'a> {
    pub id_suffix: &'a str,
    pub lines: [&'a str; 3],
    pub cx: f32,
    pub cy: f32,
    pub scale: f32,
    pub sign_progress: f32,
    pub opacity: f32,
}

impl<'a> ScrollCardSpec<'a> {
    pub const fn new(id_suffix: &'a str, lines: [&'a str; 3], cx: f32, cy: f32) -> Self {
        Self {
            id_suffix,
            lines,
            cx,
            cy,
            scale: 1.0,
            sign_progress: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders a bent-corner golden parchment archival document card with animated ink signature line.
pub fn parchment_scroll_card(spec: &ScrollCardSpec<'_>) -> Svgr<'static> {
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    let grad_id = format!("gv-scroll-{}", spec.id_suffix);
    let grad_url = format!("url(#{grad_id})");
    let tf = transform_ts(spec.cx, spec.cy, spec.scale);
    let active_lines: Vec<&str> = spec
        .lines
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    let line_layout: &[(f32, f32)] = match active_lines.len() {
        1 => &[(-64.0, 54.0)],
        2 => &[(-92.0, 52.0), (-36.0, 48.0)],
        _ => &[(-118.0, 52.0), (-68.0, 44.0), (-16.0, 48.0)],
    };
    let title_nodes: Vec<Svgr<'static>> = active_lines
        .into_iter()
        .zip(line_layout.iter().copied())
        .map(|(line, (y, size))| {
            let txt = line.to_owned();
            fframes::svgr!(
                <text x="0" y={y} text-anchor="middle" font-family={SERIF_FONT} font-size={size} font-weight="700" fill={PARCHMENT_INK}>
                    {txt}
                </text>
            )
        })
        .collect();
    let sp = spec.sign_progress.clamp(0.0, 1.0);
    let sig_len = 260.0_f32;
    let signature_node = (sp > 0.001).then(|| {
        let sig_off = sig_len * (1.0 - sp);
        fframes::svgr!(
            <path
                d="M -92,66 Q -62,56 -32,68 Q -12,74 8,62 M -92,94 Q -54,84 -16,96 M 24,142 Q 52,126 84,146 Q 98,154 114,138"
                fill="none"
                stroke="#2A1C0E"
                stroke-width="3.0"
                stroke-linecap="round"
                stroke-dasharray={sig_len}
                stroke-dashoffset={sig_off}
            />
        )
    });

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <defs>
                <linearGradient id={grad_id} x1="0" y1="0" x2="1" y2="1">
                    <stop offset="0%" stop-color="#F6DA99" />
                    <stop offset="60%" stop-color="#E5BA69" />
                    <stop offset="100%" stop-color="#CB9A4B" />
                </linearGradient>
            </defs>
            <rect x="-152" y="-212" width="310" height="432" rx="6" fill="#000000" fill-opacity="0.38" transform="translate(10 14)" />
            <path d="M -148,-214 L 84,-214 L 152,-148 L 152,210 Q 2,220 -148,210 Z" fill={grad_url} stroke="#6A481E" stroke-width="3.2" />
            <polygon points="84,-214 152,-148 84,-144" fill="#B9833A" stroke="#6A481E" stroke-width="2.2" />
            {title_nodes}
            <line x1="-102" y1="12" x2="102" y2="12" stroke="#453015" stroke-width="2.4" />
            {signature_node}
        </g>
    )
}

/// Configuration for [`cutout_specimen_card`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CutoutSpecimenSpec<'a> {
    pub id_suffix: &'a str,
    pub rank: &'a str,
    pub title: &'a str,
    pub metric: &'a str,
    pub silhouette_path: &'a str,
    pub silhouette_transform: &'a str,
    pub silhouette_fill_hex: &'a str,
    pub cx: f32,
    pub cy: f32,
    pub radius: f32,
    pub scale: f32,
    pub opacity: f32,
}

impl<'a> CutoutSpecimenSpec<'a> {
    pub const fn new(
        id_suffix: &'a str,
        rank: &'a str,
        title: &'a str,
        metric: &'a str,
        cx: f32,
        cy: f32,
    ) -> Self {
        Self {
            id_suffix,
            rank,
            title,
            metric,
            silhouette_path: "",
            silhouette_transform: "",
            silhouette_fill_hex: "#78C257",
            cx,
            cy,
            radius: 108.0,
            scale: 1.0,
            opacity: 1.0,
        }
    }
}

/// Renders a crisp white-outlined cartographic specimen medallion paired with high-contrast
/// Geoverum ranking typography for World B blueprint scale lineups.
pub fn cutout_specimen_card(spec: &CutoutSpecimenSpec<'_>) -> Svgr<'static> {
    let Some(op) = visible_scaled_opacity(spec.opacity, spec.scale) else {
        return Svgr::empty();
    };
    let title = spec.title.trim();
    let metric = spec.metric.trim();
    let sil_d = spec.silhouette_path.trim();
    if title.is_empty() && metric.is_empty() && sil_d.is_empty() {
        return Svgr::empty();
    }
    let r = spec.radius.max(36.0);
    let tf = transform_ts(spec.cx, spec.cy, spec.scale);
    let grad_id = format!("gv-spec-disc-{}", spec.id_suffix);
    let grad_url = format!("url(#{grad_id})");
    let clip_id = format!("gv-spec-clip-{}", spec.id_suffix);
    let clip_url = format!("url(#{clip_id})");

    let sil_node = (!sil_d.is_empty()).then(|| {
        let d = sil_d.to_owned();
        let stf = spec.silhouette_transform.to_owned();
        let sfill = spec.silhouette_fill_hex.to_owned();
        fframes::svgr!(
            <g clip-path={clip_url}>
                <g transform={stf}>
                    <path
                        d={d}
                        fill={sfill}
                        stroke="#FFFFFF"
                        stroke-width="2.6"
                        stroke-linejoin="round"
                        vector-effect="non-scaling-stroke"
                    />
                </g>
            </g>
        )
    });

    let rank_txt = spec.rank.trim();
    let col_left_x = -r - 360.0;
    let rank_node = (!rank_txt.is_empty()).then(|| {
        let rk = rank_txt.to_owned();
        fframes::svgr!(
            <text
                x={col_left_x - 20.0}
                y="-6"
                text-anchor="end"
                font-family={DISPLAY_FONT}
                font-size="44"
                font-weight="900"
                fill={ACCENT_YELLOW}
                stroke={OUTLINE_DARK}
                stroke-width="6"
                paint-order="stroke"
            >
                {rk}
            </text>
        )
    });
    let title_str = title.to_owned();
    let metric_str = metric.to_owned();

    fframes::svgr!(
        <g transform={tf} opacity={op}>
            <defs>
                <radialGradient id={grad_id} cx="38%" cy="32%" r="68%">
                    <stop offset="0%" stop-color="#3FB0EE" />
                    <stop offset="68%" stop-color="#1978C2" />
                    <stop offset="100%" stop-color="#0B4378" />
                </radialGradient>
                <clipPath id={clip_id}>
                    <circle cx="0" cy="0" r={r - 4.0} />
                </clipPath>
            </defs>
            <circle cx="7" cy="11" r={r} fill="#021426" fill-opacity="0.44" />
            <circle cx="0" cy="0" r={r} fill={grad_url} stroke="#FFFFFF" stroke-width="5.5" />
            <line x1={-r + 10.0} y1="0" x2={r - 10.0} y2="0" stroke="#FFFFFF" stroke-opacity="0.22" stroke-width="1.4" />
            <line x1="0" y1={-r + 10.0} x2="0" y2={r - 10.0} stroke="#FFFFFF" stroke-opacity="0.22" stroke-width="1.4" />
            {sil_node}
            {rank_node}
            <text
                x={col_left_x}
                y="-6"
                text-anchor="start"
                font-family={DISPLAY_FONT}
                font-size="42"
                font-weight="900"
                fill={ACCENT_YELLOW}
                stroke={OUTLINE_DARK}
                stroke-width="6"
                paint-order="stroke"
            >
                {title_str}
            </text>
            <text
                x={col_left_x}
                y="38"
                text-anchor="start"
                font-family={BODY_FONT}
                font-size="30"
                font-weight="700"
                fill="#FFFFFF"
                stroke={OUTLINE_DARK}
                stroke-width="5"
                paint-order="stroke"
            >
                {metric_str}
            </text>
        </g>
    )
}
