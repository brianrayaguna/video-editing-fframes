//! 63% Calm Micro-Creep + 15% Punchy Whip-Swoop 3D Drone Camera choreography for Ep002.
//!
//! Uses `fframes_geoverum_kit::craft::compile_camera_beats` so every reading beat stays calm and
//! grounded (`< 1.5 px/f` micro-creep + organic continuous roll) while geographic transitions hit
//! with snappy `18–26f` whip-swoops, framed naturally inside the 9:16 social media safe zone.

use crate::geo_data::{
    BALIKPAPAN_XZ, DENPASAR_XZ, JAKARTA_XZ, NGURAH_RAI_XZ, PONTIANAK_XZ, SEMARANG_XZ, SINGAPURA_XZ,
};
use fframes_geoverum_kit::{
    craft::{CameraBeat, compile_camera_beats},
    drone3d::{Drone3dPose, Drone3dRig, Drone3dWaypoint, PacingUrgency},
};
use std::sync::OnceLock;

fn mid(a: [f32; 2], b: [f32; 2]) -> [f64; 3] {
    [
        f64::from(a[0] + b[0]) * 0.5,
        0.28,
        f64::from(a[1] + b[1]) * 0.5,
    ]
}

fn beat_schedule() -> &'static [CameraBeat] {
    static BEATS: OnceLock<Vec<CameraBeat>> = OnceLock::new();
    BEATS.get_or_init(|| {
        let java_bali = mid(JAKARTA_XZ, DENPASAR_XZ);
        let ponti_semarang = [
            f64::from(PONTIANAK_XZ[0] + SEMARANG_XZ[0]) * 0.5 + 0.45,
            0.35,
            f64::from(PONTIANAK_XZ[1] + SEMARANG_XZ[1]) * 0.5 + 1.35,
        ];
        let borneo_center = [
            f64::from(PONTIANAK_XZ[0] + BALIKPAPAN_XZ[0]) * 0.50 + 0.9,
            0.28,
            f64::from(PONTIANAK_XZ[1] + BALIKPAPAN_XZ[1]) * 0.50,
        ];
        let nusantara_center = [
            f64::from(SINGAPURA_XZ[0] + DENPASAR_XZ[0]) * 0.52 + 2.35,
            0.30,
            f64::from(SINGAPURA_XZ[1] + DENPASAR_XZ[1]) * 0.50 + 0.25,
        ];

        vec![
            // Beat 1B (f164..340): Whip north -> calm micro-creep along 110E Pontianak vs Jawa Tengah
            CameraBeat {
                arrive_frame: 164.0,
                hold_end_frame: 340.0,
                target: ponti_semarang,
                distance: 15.8,
                azimuth_deg: -8.0,
                elevation_deg: 35.0,
                fov_deg: 36.0,
                roll_deg: -2.2,
                creep_zoom_delta: -0.7,
                creep_az_delta_deg: 5.5,
                creep_roll_delta_deg: 3.4,
            },
            // Beat 2A (f358..478): 1963 Parchment Atlas wide hold behind Archival Page-Peel (Java clearly above subtitle!)
            CameraBeat {
                arrive_frame: 358.0,
                hold_end_frame: 478.0,
                target: [nusantara_center[0] - 0.6, 0.28, nusantara_center[2] + 1.4],
                distance: 26.8,
                azimuth_deg: -6.0,
                elevation_deg: 46.0,
                fov_deg: 38.0,
                roll_deg: -1.2,
                creep_zoom_delta: -0.8,
                creep_az_delta_deg: 3.0,
                creep_roll_delta_deg: 2.0,
            },
            // Beat 2B (f500..754): Transit Jakarta -> Bali 3D airliner corridor hold
            CameraBeat {
                arrive_frame: 500.0,
                hold_end_frame: 754.0,
                target: [java_bali[0] + 1.0, 0.35, java_bali[2] - 0.35],
                distance: 26.8,
                azimuth_deg: 6.0,
                elevation_deg: 37.0,
                fov_deg: 41.0,
                roll_deg: -1.6,
                creep_zoom_delta: -1.1,
                creep_az_delta_deg: 4.5,
                creep_roll_delta_deg: 2.8,
            },
            // Beat 2C (f774..868): Whip north -> unified Amber-Gold Borneo (100% WITA)
            CameraBeat {
                arrive_frame: 774.0,
                hold_end_frame: 868.0,
                target: [borneo_center[0] - 0.4, 0.30, borneo_center[2]],
                distance: 21.0,
                azimuth_deg: -12.0,
                elevation_deg: 43.0,
                fov_deg: 37.0,
                roll_deg: 1.8,
                creep_zoom_delta: -0.7,
                creep_az_delta_deg: 3.5,
                creep_roll_delta_deg: -2.2,
            },
            // Beat 3A (f886..1064): Wipe L->R back to Tropical Satellite — Ngurah Rai direct flights (airliners framed cleanly inside safe zone)
            CameraBeat {
                arrive_frame: 886.0,
                hold_end_frame: 1064.0,
                target: [f64::from(NGURAH_RAI_XZ[0]) + 1.15, 0.35, f64::from(NGURAH_RAI_XZ[1]) - 0.85],
                distance: 16.4,
                azimuth_deg: 16.0,
                elevation_deg: 36.0,
                fov_deg: 37.0,
                roll_deg: -2.0,
                creep_zoom_delta: -0.7,
                creep_az_delta_deg: -3.5,
                creep_roll_delta_deg: 2.4,
            },
            // Beat 3B (f1088..1394): Pull-back along 115E meridian (Java/Bali elevated cleanly above subtitle)
            CameraBeat {
                arrive_frame: 1088.0,
                hold_end_frame: 1394.0,
                target: [f64::from(DENPASAR_XZ[0]) - 0.5, 0.35, f64::from(DENPASAR_XZ[1]) - 1.6],
                distance: 21.2,
                azimuth_deg: -10.0,
                elevation_deg: 41.0,
                fov_deg: 35.0,
                roll_deg: 1.2,
                creep_zoom_delta: -1.4,
                creep_az_delta_deg: 8.0,
                creep_roll_delta_deg: -2.4,
            },
            // Beat 4A (f1414..1534): Whip dive onto Bali for NYE +1 JAM mechanical clock flip
            CameraBeat {
                arrive_frame: 1414.0,
                hold_end_frame: 1534.0,
                target: [f64::from(DENPASAR_XZ[0]) + 0.55, 0.45, f64::from(DENPASAR_XZ[1]) + 0.85],
                distance: 11.8,
                azimuth_deg: -14.0,
                elevation_deg: 36.0,
                fov_deg: 34.0,
                roll_deg: 1.8,
                creep_zoom_delta: -0.5,
                creep_az_delta_deg: 4.0,
                creep_roll_delta_deg: -2.2,
            },
            // Beat 4B (f1554..1708): Whip north to Borneo for Kalbar & Kalteng -1 JAM split
            CameraBeat {
                arrive_frame: 1554.0,
                hold_end_frame: 1708.0,
                target: [borneo_center[0] + 0.5, 0.30, borneo_center[2] + 0.15],
                distance: 22.4,
                azimuth_deg: 12.0,
                elevation_deg: 39.0,
                fov_deg: 38.0,
                roll_deg: -2.0,
                creep_zoom_delta: -0.8,
                creep_az_delta_deg: -4.5,
                creep_roll_delta_deg: 2.5,
            },
            // Beat 4C (f1730..1905): Climax orbital pull-back framing Singapura + Split Borneo + Bali inside safe zone
            CameraBeat {
                arrive_frame: 1730.0,
                hold_end_frame: 1905.0,
                target: nusantara_center,
                distance: 42.0,
                azimuth_deg: -4.0,
                elevation_deg: 49.0,
                fov_deg: 43.0,
                roll_deg: 1.4,
                creep_zoom_delta: -1.6,
                creep_az_delta_deg: 6.5,
                creep_roll_delta_deg: -1.8,
            },
        ]
    })
}

pub fn drone_rig() -> &'static Drone3dRig {
    static RIG: OnceLock<Drone3dRig> = OnceLock::new();
    RIG.get_or_init(|| {
        let java_bali = mid(JAKARTA_XZ, DENPASAR_XZ);
        // Single unbroken, silky logarithmic 3D zoom-out from Bali (f1) across Java to full Java-Bali (f144):
        // zero intermediate stops, zero braking, zero whip-jerks!
        let mut wps = vec![
            Drone3dWaypoint {
                frame: 1.0,
                target: [f64::from(DENPASAR_XZ[0]) + 0.15, 0.38, f64::from(DENPASAR_XZ[1]) - 0.10],
                distance: 6.6,
                azimuth_deg: -14.0,
                elevation_deg: 39.0,
                fov_deg: 38.0,
                roll_deg: -2.6,
                focus_blur: 0.0,
                urgency: PacingUrgency::Narrative,
            },
            Drone3dWaypoint {
                frame: 132.0,
                target: [java_bali[0] + 0.85, 0.35, java_bali[2] - 0.35],
                distance: 25.8,
                azimuth_deg: 8.0,
                elevation_deg: 37.0,
                fov_deg: 41.0,
                roll_deg: 1.8,
                focus_blur: 0.0,
                urgency: PacingUrgency::Narrative,
            },
        ];
        let rest = compile_camera_beats(beat_schedule(), 30.0);
        wps.extend(rest.waypoints);
        Drone3dRig::new(wps, 30.0)
    })
}

#[inline]
pub fn evaluate_camera(frame_1idx: usize) -> Drone3dPose {
    drone_rig().evaluate(frame_1idx)
}

/// Returns `"hold_micro_creep"` during calm reading beats, `"zoom_out_flow"` during the continuous
/// opening zoom-out, or `"whip_swoop"` during inter-beat transitions.
pub fn camera_regime_for_frame(f1: f64) -> (&'static str, &'static str) {
    if f1 <= 112.0 {
        return ("zoom_out_flow", "1a_hook_continuous_zoomout");
    }
    if f1 <= 144.0 {
        return ("hold_micro_creep", "1a_hook_continuous_zoomout");
    }
    let names = [
        "1b_meridian_110e",
        "2a_keppres_1963_peel",
        "2b_transit_jakarta_bali",
        "2c_kalimantan_wita",
        "3a_ngurah_rai_direct",
        "3b_keppres_1987_1988",
        "4a_bali_nye_shift",
        "4b_borneo_split",
        "4c_climax_singapura_bali",
    ];
    for (idx, b) in beat_schedule().iter().enumerate() {
        if f1 >= b.arrive_frame && f1 <= b.hold_end_frame {
            return ("hold_micro_creep", names[idx]);
        }
        if f1 < b.arrive_frame {
            return ("whip_swoop", names[idx]);
        }
    }
    ("hold_micro_creep", "4c_climax_singapura_bali")
}
