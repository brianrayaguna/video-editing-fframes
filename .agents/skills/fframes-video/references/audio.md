# Sound for fframes videos

You cannot hear the result. Place sound from the timeline, check it with the numbers below,
and ask the user to listen in `cargo run --release -- preview`.

## Files

- Short SFX and music can live in `media/` (embedded, decoded at compile time; mp3, wav, flac,
  aac, ogg, m4a). Embedded audio is mono unless the macro gets the `stereo` option:
  `include_media_dir!(pub struct Media, "media", stereo)` keeps both channels (twice the size).
- Stereo music, voice-overs and anything large: a folder loaded at runtime keeps stereo:

```rust
let audio_dir = fframes::MediaDirectory::read_folder("audio")?;
let audio = audio_dir.process_media_source()?;
let media = fframes::CombinedMediaProvider::from([&static_media as &dyn fframes::MediaProvider, &audio]);
// RenderOptions { media: Some(&media), .. }
```

- Generating placeholder sounds without assets: `sox` (`sox -n pop.wav synth 0.08 sine 880 fade 0 0.08 0.07`)
  or `ffmpeg -f lavfi -i "sine=frequency=440:duration=0.2" tick.wav`. Tell the user they are
  placeholders.

## Placing tracks

```rust
use fframes::{AudioMap, AudioTrack, AudioTimestamp::*, Ducking, FadeCurve};

fn audio(&self) -> AudioMap<'_> {
    AudioMap::from([
        AudioTrack::new("music.mp3", Second(0.)..Eof).gain_db(-18.).fade_in(1.5).fade_out(2.5)
            .fade_curve(FadeCurve::EqualPower).duck_under_voice(),
        AudioTrack::new("vo_01.wav", Second(0.6)..Eof).voice(),
        AudioTrack::new("vo_02.wav", Second(6.2)..Eof).voice(),
        AudioTrack::new("whoosh.wav", Second(TRANSITION_AT - 0.15)..Eof).gain_db(-10.),
        AudioTrack::new("pop.wav", Second(ITEM_AT + 0.05)..Eof).gain_db(-12.).pan(0.3),
        AudioTrack::new("take.wav", Second(20.)..Second(24.)).offset(3.2),  // file 3.2s..7.2s
    ])
}
```

- Timestamps: `Second(f32)` (sample accurate), `Frame(n)`, `Time { minutes, seconds }`,
  `Eof` as the end (= play to the end of the file), `DurationOfAudio("f")`, and `+`/`-`.
- Scenes can have their own `fn audio` with times relative to the scene start: sounds move
  with the scene when durations change.
- Derive SFX times from the same constants that drive the animation. Whooshes start ~150 ms
  before the movement peak; pops/clicks land on the frame the element appears (+0-50 ms).
- Gain guidelines relative to a normalised voice at 0 dB: music under voice -16 to -22 dB
  (plus ducking), music alone -8 to -12 dB, UI SFX -8 to -14 dB, whooshes -8 to -12 dB.
- `duck_under_voice()` = -12 dB, 0.2 s attack before the voice, 0.3 s hold, 0.8 s release,
  voice gaps under 0.8 s merged. `.duck(Ducking { depth_db: -15., ..Default::default() })` to tune.
- **Native Per-Track DSP (`fframes::AudioTrack`):** Effects run once when the mixer builds
  (in call order, before gain, pan, fades, and ducking):
  - `.highpass(hz)` / `.lowpass(hz)` — 12 dB/oct Butterworth RBJ biquad filters.
  - `.low_shelf(hz, db)` / `.high_shelf(hz, db)` / `.peak(hz, db, q)` — parametric EQ.
  - `.compress(Compressor { threshold_db, ratio, attack, release, .. })` — linked stereo peak compressor.
  - `.normalize_lufs(lufs)` — integrated BS.1770 track normalization.
  - `.width(width)` — mid/side stereo width (`0.0` mono, `1.0` unchanged, `> 1.0` wider).
  - `.rate(rate)` — playback speed/pitch ratio (use subtle `0.95..1.05` variation for repeated SFX).
  - `.effect(Effect::...)` — append any custom `fframes::Effect` variant directly.
- **Studio Audio Presets (`fframes_studio_kit::audio`):**
  - `LoudnessStandard::{Netflix, AtscA85, EbuR128, SocialYoutube, Custom { target_lufs, true_peak_db }}`
    defines broadcast/social LUFS and true-peak targets (`master_mix_options_for(standard)`).
  - `apply_vocal_chain(track, standard)` applies an 80 Hz HPF, de-mud cut, presence lift,
    compression, and dialog normalization; `apply_music_bed_carve(track, depth_db)` carves
    voice-band frequencies and ducks under voice.
  - `SfxVariant::seeded(seed, gain_jitter_db, pitch_jitter_pct)` returns deterministic `{ gain_db, rate }`
    micro-variations for repeated Foley hits; `micro_crossfade_s(req)` enforces click-free edit fades (`5..=15 ms`).
- **Audio-Reactive Visuals:** Pre-extract per-frame RMS, 4-band FFT energy, and spectral-flux
  onsets offline via `python3 studio/pipeline/audio_features.py --audio mix.wav --fps 30 --out features.json`
  and load once in the video constructor via `fframes_studio_kit::audio_reactive::AudioReactiveTrack`
  (zero audio FFT work inside `render_frame`).
- The master bus sums linearly and limits peaks at -1 dBFS (`RenderOptions::audio_mix`), so
  loud overlaps do not distort, but a limiter working hard squashes the mix: fix gains rather
  than relying on it. Use `fframes_studio_kit::delivery::audio_encoder_options_48khz` for 48 kHz
  video delivery (avoiding the 44.1 kHz default).

## Checking without listening

```bash
F timeline                         # every track with its seconds, gain, fades, voice/ducked
F audio at 3.1s,6.2s               # what plays at an event, position in the file, level, ducking
F audio analyze                    # loudness report, per scene
F audio analyze --waveform w.png   # read the image: waveform, loudness curve, scene lines, cue ticks
F audio render Intro -o intro.wav  # the mix of one scene, if the user wants to listen
```

Targets for the report:
- Integrated loudness: about -14 LUFS for web/social (-16 for podcasts, -23 for broadcast).
  More than 2 LU off: adjust gains (all tracks) or `audio_mix.master_gain_db`.
- True peak at or below -1 dBTP; `clipped_samples` 0.
- Loudness range 4-10 LU for music videos and explainers; far higher means quiet and loud
  parts need balancing.
- `silent_ranges` only where silence is intended (an unexpected one means a track ends early
  or a file is missing: check `missing_files` and `timeline`).
- Per scene: scenes with voice should be within ~2 LU of each other.

The waveform image shows cue ticks (yellow) under the scene lines (purple): each sound should
sit where its visual event is. For a precise check use `audio at` on the event time and a
`frame` of the same time.
