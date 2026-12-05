# Geoverum Audio, Music, SFX & AV-Sync Playbook

Audio loudness, ducking, AV-sync pre-lap, diegetic world foley, and 3-class SFX mixing standards for Geoverum productions: broadcast-safe gate target **`-18.6 LUFS`** (or **`-14.5 LUFS`** / `1.9 LU` LRA for hot social-platform delivery), True Peak ceiling **`<= -1.5 dBFS`**, transient density **`2.65 hits/sec`**, `120–300 Hz` music ducking delta **`-20.0 dB`**, stereo dialogue correlation **`~0.99`**, and AV-sync transition pre-lap **`-3.5 to -4.0 frames` (`-117 to -133 ms`)**.

---

## 1. Loudness & Mix Hierarchy Targets

| Layer | Role | Target Level | Stereo Pan | Mixing & Spectral Rule |
| --- | --- | --- | --- | --- |
| **Voiceover (Narration)** | King of mix (`300–3500 Hz`) | **`-17.0` to `-16.5 LUFS`** | `0.0` (center) | High-pass `80–85 Hz`; never let music or SFX mask `2–5 kHz` consonants. |
| **Music Bed** | Emotional momentum & tension arc | **`-30` to `-32 LUFS`** under voice (`-22.5 LUFS` solo) | Stereo | **Duck `-18` to `-22 dB`** (`120–300 Hz` body) under active narration (`80ms` attack / `280ms` release); swell cleanly in `0.3–0.8s` phrase gaps. |
| **Ambience / Texture** | Subconscious place (Arctic wind, surf, airspace hum) | **`-32` to `-34 LUFS`** | Wide stereo | Felt, not consciously heard; crossfade smoothly across world shifts. |
| **Tactile Ticks / Foley** | Counters, pins, arrows, line draws, province pops | **`-22` to `-25 LUFS`** | `±0.15..±0.35` | Dry, crisp transients (`3.5–12 kHz` air + short mid click), `10–16 dB` below voice. |
| **Transitions (Whoosh)** | Whip-pans, 9f white wipes, page-peels, fly-throughs | **`-18` to `-21 LUFS`** | Follow flight dir (`±0.25`) | **Pre-lap `3–4 frames` (`-117ms`)** ahead of visual velocity peak so sound pulls the eye. |
| **Hero Impacts (Max 2–3/video)** | Hook Z-Slam, paradox reversal, massive 3D landing | **`-15` to `-17 LUFS`** | `0.0` | Layer sub weight (`40–100 Hz`) + **mid punch (`300–900 Hz`)** so phone speakers reproduce impact. |

**Master Output Targets:** Broadcast-safe gate **`-18.8` to `-18.2 LUFS`**, LRA **`2.0–4.0 LU`** (or **`-14.5 LUFS` / `1.8–2.2 LU` LRA** when mastering specifically for hot YouTube Shorts/Reels parity), with strict True Peak **`<= -1.5 dBFS`** (hard cap `-1.0 dBFS` — never allow `+0.1..+0.5 dBFS` inter-sample overs).

---

## 2. Audio-Visual Sync Law (`-3.5 Frames` Pre-Lap)

Maintain strict perceptual timing between audio transients and visual motion peaks:
- **Transitions & Swooshes Lead by `3–4 Frames` (`-100` to `-133 ms`):** Start the whoosh/swipe ramp `3–4` frames before the peak visual frame (`av_sync_best_lag_frames ≈ -3.5..-4f`). Hearing the air rush *just* before the camera whips makes motion feel effortless and inevitable.
- **Hard Impacts Land on Contact (`0` to `-1 Frame`):** Z-Slam landings, pin drops, and `×` rejection stamps hit exact frame `0` (never trailing by `> 2 frames`).

---

## 3. Music Mood & Beat Selection Guide

Match musical instrumentation and harmonic tension to the episode's narrative phase—never loop one flat upbeat corporate beat for 90 seconds:

1. **Act I — Curiosity Hook (`0–12s`):** Minimalist pizzicato pulse, subtle clockwork tick, or airy synth ostinato that creates forward intrigue without cluttering the hook question.
2. **Act II — Causal Investigation / Mystery (`12–45s`):** Layered documentary underscore (warm cello pulse, Rhodes/marimba arpeggio, or muted percussion) ducked `-20 dB` beneath `~192 WPM` narration.
3. **Twist Pivot (`"but that's wrong"` / `"until..."`):** Brief **`0.25–0.5s` musical drop-out or filter sweep** right before the twist reveals, resetting audience attention!
4. **Act III — Climax & Payoff (`45–end`):** Lift harmonic register or open percussion groove slightly into the final conceptual punchline, resolving cleanly on the last frame.

---

## 4. Event-to-SFX Mapping Matrix (3 Spectral Classes)

Maintain balance across **`sub_impact` (`20–120 Hz`)**, **`mid_whoosh` (`120–300 Hz`)**, and **`high_tick_click` (`3.5–12 kHz`)** at **`~2.55 transients/sec`** (Walter Murch's *Law of 2.5*: never trigger 3 unrelated SFX in 1 second):

| Visual / Narrative Event | SFX Texture | Spectral Class | Precision Timing (30 FPS) |
| --- | --- | --- | --- |
| **Camera whip-swoosh / polar flip / fly-through** | Filtered clean air whoosh (`0.3–0.8s`) | `mid_whoosh` | Pre-lap **`-3 to -4f`** before peak camera speed |
| **Slow logarithmic pull-out / globe fold** | Soft atmospheric low air swell | `mid_whoosh` + `sub` | Smooth fade-in across pull-out onset |
| **9f White-Bar Wipe / 8f Iris Ink Wipe** | Crisp paper/cloth swipe + soft air | `mid_whoosh` + `high` | Pre-lap `-2f`; peak at wipe peak (`u ≈ 0.72`) |
| **Archival Page Peel (`10f`) / Split-Screen** | Dry parchment turn / crisp panel snap | `high_tick_click` | Exact fold/slide onset (`0f`) |
| **6f Lens-Flare Photo Cut / Radar Reveal** | Subtle camera shutter + air shimmer | `high_tick_click` | Peak at flash peak (`f+3`) |
| **Organic Ink-Bleed / Tonal Fill (`13–20f`)** | Soft brush sweep / low filtered bloom | `mid_whoosh` | `0f` onset, smooth decay as contour closes |
| **Province Cascade / Swarm Pop / Icon Wave** | Soft tactile UI bubble pops (2 alternating variants, ascending `.rate(0.92..1.18)` + stereo pan matching screen X) | `high_tick_click` | Trigger on `30–40%` of dense items or `100%` of small 3–4 item sets (`0f` onset) |
| **Number Ticker / Counter Roll (`0 → N`)** | Dry mechanical gear/counter roll spanning exact count duration + subtle confirmation chime/lock pop at final digit | `high_tick_click` | Start exact ticker `start_f`; land lock chime on final value frame (`0f`) |
| **City Pins / Scale-Transplant Stamps / Crop Sprouts** | Clean rounded pop-click (`.rate(0.94 → 1.04 → 1.14)`) panned to map anchor (`±0.34`) | `high_tick_click` | Exact pop-in contact (`0f`) |
| **3D Airliner Flight Arc** | Soft airy high-altitude jet passby (`fade_in 0.25s`, `fade_out 0.45s`) panned along flight corridor | `mid_whoosh` | Span core flight trajectory (`-10` to `-12 dB` below voice) |
| **Highlighter Tape (`13f`) / Oval Lasso (`12f`)** | Dry felt-tip marker or pencil sketch + soft pop onset | `high_tick_click` | Spans draw duration (`5–13f`) |
| **3-State Color Morph (`SIMPLE → ?`) / Reject `×`** | Crisp punctuation pop (`.rate(1.15)`) + dry click/muted thud | `sub_impact` + `high` | Lands exact frame `0` of suffix/state flip |
| **Hero Z-Slam / 2D Cross-Section Depth Drop / Padlock Slam** | Layered impact (sub + `>300Hz` mid body; metallic clank on padlock/iron ball + brief music drop-out) | `sub_impact` | Lands exact contact frame (`0f` or `-1f`) |
| **35mm Film Gate / Book Curl / Rubber Stamp / Solari Flap** | Authentic mechanical foley (projector clatter, crisp page flip, heavy ink-stamp thud, split-flap clatter, record-scratch on `1f` VHS freeze) | `high_tick_click` + `sub` | Exact physical contact frame (`0f`) |
| **Diegetic World Foley & Physical Metaphor Props** | Sculpt beat-specific sound worlds: graphite pencil scratch (*Brazil*), fountain-pen nib ASMR (*Saint Martin*), electric fan whir + crack (*El Niño*), treadmill hum + sheep baas (*Dingo*), kitchen salt-shaker rattle + underwater muffle + beach surf (*Caspian*), roaring dragon flyover (*Tristan*) | Context Foley | High-pass `100–200 Hz`, measure peak dB before gain-staging so Foley never clips or masks `-17 LUFS` voice |

> **Peak-Measured SFX Gain-Staging Rule:** Always measure each downloaded SFX WAV's actual `max_volume` (`ffmpeg -af volumedetect`) before setting `.gain_db(...)`. Quiet tactile UI pops mastered around `-16 dBFS` need `-1.5` to `-3.5 dB` trim (NOT `-17 dB`, which buries them), whereas hot `-3 dBFS` mechanical rolls or sub hits need `-12` to `-16 dB` trim so every detail SFX reads crisply on phone speakers without clipping or competing with `-18.6 LUFS` narration.

---

## 5. Native `fframes` Audio Wiring & Verification

- **Voice & Loudness Normalization:** Tag narration tracks with `.voice().highpass(85.0).normalize_lufs(-17.0)` and music beds with `.normalize_lufs(-25.5).duck(Ducking { depth_db: -6.5, attack: 0.16, hold: 0.22, release: 0.70, merge_gap: 0.75 })`.
- **Master Bus Ceiling:** Pass `audio_mix: fframes_geoverum_kit::tokens::audio::master_mix_options()` in `RenderOptions` so `fframes::AudioMixOptions` enforces the calibrated `-1.5 dBFS` True Peak limiter ceiling.
- **CLI Loudness Gate:** Verify the live mix directly via `cargo run --release -p <episode> -- audio analyze --waveform productions/<episode>/output/preview/audio_qc.png` before final encode.
