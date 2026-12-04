//! Broadcast-calibrated Geoverum audio map for Ep002:
//! - 1.3x Indonesian narration (-17.0 LUFS, dead center, highpass 85 Hz)
//! - Bespoke Epidemic Sound score ("Key to the City - Lovren") with automatic voice ducking
//! - Frame-synced tactile Foley SFX (Walter Murch's Law of 2.5, ITU-R BT.1359 exact frame sync)

use fframes::{AudioMap, AudioTimestamp::*, AudioTrack, Ducking, FadeCurve};

pub fn build_audio_map() -> AudioMap<'static> {
    let voice_duck = Ducking {
        depth_db: -6.5,
        attack: 0.16,
        hold: 0.22,
        release: 0.70,
        merge_gap: 0.75,
    };

    AudioMap::from([
        // 1. Master 1.3x Indonesian narration (-17.0 LUFS, center)
        AudioTrack::new("narration_13x.mp3", Second(0.0)..Eof)
            .voice()
            .highpass(85.0)
            .normalize_lufs(-17.0)
            .fade_in(0.03)
            .fade_out(0.15),
        // 2. Epidemic Sound rhythmic documentary score ("Key to the City - Lovren")
        AudioTrack::new("music_bed.mp3", Second(0.0)..Second(63.5))
            .lowpass(14500.0)
            .normalize_lufs(-25.5)
            .fade_in(0.5)
            .fade_out(2.2)
            .fade_curve(FadeCurve::Exponential)
            .duck(voice_duck),
        // 3. Act 1A: Opening whip-dive + Jakarta-Bali clock sync tick
        AudioTrack::new("sfx_whoosh_soft.mp3", Second(0.05)..Eof)
            .gain_db(-11.5)
            .pan(-0.18),
        AudioTrack::new("sfx_tick.mp3", Second(1.55)..Eof)
            .rate(1.02)
            .gain_db(-13.5)
            .pan(0.15),
        // 4. Act 1B: Orbital swing north + 110E longitude beam + "+1 JAM" accent
        AudioTrack::new("sfx_whoosh_soft.mp3", Second(4.82)..Eof)
            .rate(0.95)
            .gain_db(-11.0)
            .pan(-0.22),
        AudioTrack::new("sfx_marker_draw.mp3", Second(6.12)..Eof)
            .highpass(220.0)
            .gain_db(-14.0),
        AudioTrack::new("sfx_tick.mp3", Second(8.00)..Eof)
            .rate(0.94)
            .gain_db(-13.0)
            .pan(-0.12),
        // 5. Act 2A: 9-frame white-bar wipe into 1963 Historical Parchment Atlas (f344 = 11.47s)
        AudioTrack::new("sfx_whoosh_hit.mp3", Second(11.38)..Eof)
            .rate(1.04)
            .gain_db(-9.5)
            .pan(-0.25),
        AudioTrack::new("sfx_impact_deep.mp3", Second(13.60)..Eof)
            .rate(0.96)
            .gain_db(-11.5),
        // 6. Act 2B: 1963 International -> Jakarta -> Bali 3D transit arc & Bali WIB block
        AudioTrack::new("sfx_marker_draw.mp3", Second(16.30)..Eof)
            .rate(1.05)
            .highpass(200.0)
            .gain_db(-13.5)
            .pan(-0.20),
        AudioTrack::new("sfx_stone_slide.mp3", Second(20.80)..Second(22.10))
            .highpass(120.0)
            .gain_db(-16.0)
            .fade_in(0.10)
            .fade_out(0.30)
            .pan(0.18),
        // 7. Act 2C: Unified Borneo WITA rise (f768 = 25.60s)
        AudioTrack::new("sfx_stone_slide.mp3", Second(25.55)..Second(27.00))
            .rate(0.92)
            .highpass(120.0)
            .gain_db(-15.5)
            .fade_in(0.12)
            .fade_out(0.35),
        // 8. Act 3A: 9-frame L->R wipe back to Sunlit Tropical 3D Satellite (f871 = 29.03s) + Ngurah Rai direct flights
        AudioTrack::new("sfx_whoosh_hit.mp3", Second(28.95)..Eof)
            .gain_db(-9.5)
            .pan(0.25),
        AudioTrack::new("sfx_whoosh_soft.mp3", Second(30.10)..Eof)
            .rate(1.06)
            .gain_db(-12.0)
            .pan(0.18),
        // 9. Act 3B: 115E meridian wall + Hero 1988 Z-Slam (f1244 = 41.47s)
        AudioTrack::new("sfx_marker_draw.mp3", Second(36.30)..Eof)
            .rate(0.96)
            .highpass(200.0)
            .gain_db(-14.0),
        AudioTrack::new("sfx_impact_deep.mp3", Second(41.43)..Eof)
            .gain_db(-8.5),
        // 10. Act 4A: NYE Bali +1 JAM hero dive & 3D clock forward sweep (f1408 = 46.93s)
        AudioTrack::new("sfx_whoosh_soft.mp3", Second(46.85)..Eof)
            .rate(1.03)
            .gain_db(-11.0)
            .pan(0.20),
        AudioTrack::new("sfx_tick.mp3", Second(48.80)..Eof)
            .rate(1.08)
            .gain_db(-12.5)
            .pan(0.12),
        // 11. Act 4B: Whip-cut north to Borneo split (-1 JAM Kalbar/Kalteng, f1539 = 51.30s)
        AudioTrack::new("sfx_whoosh_hit.mp3", Second(51.22)..Eof)
            .rate(0.96)
            .gain_db(-9.5)
            .pan(-0.20),
        AudioTrack::new("sfx_stone_slide.mp3", Second(53.20)..Second(54.80))
            .rate(1.02)
            .highpass(120.0)
            .gain_db(-15.0)
            .fade_in(0.10)
            .fade_out(0.35),
        // 12. Act 4C Climax: Golden 3D Arch linking Bali <-> Singapura (UTC+8, f1795 = 59.83s)
        AudioTrack::new("sfx_marker_draw.mp3", Second(59.80)..Eof)
            .rate(1.04)
            .highpass(200.0)
            .gain_db(-13.0)
            .pan(-0.10),
    ])
}
