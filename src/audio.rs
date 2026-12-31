//! Procedural Original-Xbox-inspired cyber-ambient drone & UI sound synthesizer.

use rodio::{OutputStream, OutputStreamHandle, Sink, Source};
use std::f32::consts::TAU;
use std::time::Duration;

const SAMPLE_RATE: u32 = 44_100;

/// Smooth pulsing organic-sci-fi Original Xbox dashboard ambient drone.
struct XboxAmbientDrone {
    sample_idx: u64,
}

impl Iterator for XboxAmbientDrone {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let t = self.sample_idx as f32 / SAMPLE_RATE as f32;
        self.sample_idx = self.sample_idx.wrapping_add(1);

        // Slow eerie breathing LFOs (classic 2001 Xbox dashboard hum)
        let lfo1 = 0.55 + 0.45 * (TAU * 0.11 * t).sin();
        let lfo2 = 0.50 + 0.50 * (TAU * 0.07 * t + 1.3).sin();
        let shimmer = (TAU * 0.23 * t).sin() * 0.35;

        // Deep sub-bass + detuned fifth + glassy high whisper
        let f1 = (TAU * 55.0 * t).sin() * 0.34;
        let f2 = (TAU * (82.41 + shimmer) * t).sin() * 0.22 * lfo1;
        let f3 = (TAU * 110.25 * t).sin() * 0.16 * lfo2;
        let f4 = (TAU * (220.0 + shimmer * 2.0) * t).sin() * 0.07 * lfo1 * lfo2;
        let f5 = (TAU * 329.63 * t).sin() * 0.03 * (0.5 + 0.5 * (TAU * 0.04 * t).sin());

        Some((f1 + f2 + f3 + f4 + f5) * 0.22)
    }
}

impl Source for XboxAmbientDrone {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        1
    }
    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Short procedural UI tone (glassy sweep / metallic chime / disc spin-up).
struct UiSweep {
    sample_idx: usize,
    total_samples: usize,
    start_freq: f32,
    end_freq: f32,
    harmonic_ratio: f32,
    gain: f32,
}

impl UiSweep {
    fn new(dur_ms: u32, start_freq: f32, end_freq: f32, harmonic_ratio: f32, gain: f32) -> Self {
        Self {
            sample_idx: 0,
            total_samples: ((SAMPLE_RATE as u64 * dur_ms as u64) / 1000) as usize,
            start_freq,
            end_freq,
            harmonic_ratio,
            gain,
        }
    }
}

impl Iterator for UiSweep {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.sample_idx >= self.total_samples {
            return None;
        }
        let progress = self.sample_idx as f32 / self.total_samples as f32;
        let t = self.sample_idx as f32 / SAMPLE_RATE as f32;
        self.sample_idx += 1;

        // Exponential-feel frequency glide
        let freq = self.start_freq + (self.end_freq - self.start_freq) * progress;
        // Fast attack, smooth exponential decay
        let attack = (progress * 18.0).min(1.0);
        let decay = (1.0 - progress).powf(2.1);
        let env = attack * decay;

        let base = (TAU * freq * t).sin();
        let harm = (TAU * freq * self.harmonic_ratio * t).sin() * 0.38;
        let sub = (TAU * freq * 0.5 * t).sin() * 0.18;

        Some((base + harm + sub) * env * self.gain)
    }
}

impl Source for UiSweep {
    fn current_frame_len(&self) -> Option<usize> {
        Some(self.total_samples.saturating_sub(self.sample_idx))
    }
    fn channels(&self) -> u16 {
        1
    }
    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32(
            self.total_samples as f32 / SAMPLE_RATE as f32,
        ))
    }
}

pub struct XboxAudio {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    ambient_sink: Option<Sink>,
    pub sfx_enabled: bool,
    pub ambient_enabled: bool,
    pub master_volume: f32,
    pub ambient_volume: f32,
    suspended: bool,
}

impl XboxAudio {
    pub fn new(
        sfx_enabled: bool,
        ambient_enabled: bool,
        master_volume: f32,
        ambient_volume: f32,
    ) -> Self {
        let (stream, handle, ambient_sink) = match OutputStream::try_default() {
            Ok((st, h)) => {
                let sink = Sink::try_new(&h).ok().map(|s| {
                    s.append(XboxAmbientDrone { sample_idx: 0 });
                    s.set_volume(if ambient_enabled {
                        master_volume * ambient_volume
                    } else {
                        0.0
                    });
                    s
                });
                (Some(st), Some(h), sink)
            }
            Err(_) => (None, None, None),
        };

        Self {
            _stream: stream,
            handle,
            ambient_sink,
            sfx_enabled,
            ambient_enabled,
            master_volume,
            ambient_volume,
            suspended: false,
        }
    }

    fn apply_ambient_volume(&self) {
        if let Some(sink) = &self.ambient_sink {
            if self.suspended || !self.ambient_enabled {
                sink.set_volume(0.0);
                sink.pause();
            } else {
                sink.set_volume(self.master_volume * self.ambient_volume);
                sink.play();
            }
        }
    }

    pub fn set_suspended(&mut self, suspended: bool) {
        if self.suspended != suspended {
            self.suspended = suspended;
            self.apply_ambient_volume();
        }
    }

    pub fn update_settings(
        &mut self,
        sfx_enabled: bool,
        ambient_enabled: bool,
        master_volume: f32,
        ambient_volume: f32,
    ) {
        self.sfx_enabled = sfx_enabled;
        self.ambient_enabled = ambient_enabled;
        self.master_volume = master_volume.clamp(0.0, 1.0);
        self.ambient_volume = ambient_volume.clamp(0.0, 1.0);
        self.apply_ambient_volume();
    }

    fn play_sweep(&self, dur_ms: u32, f0: f32, f1: f32, harm: f32, gain: f32) {
        if self.suspended || !self.sfx_enabled || self.master_volume <= 0.001 {
            return;
        }
        let Some(handle) = &self.handle else {
            return;
        };
        if let Ok(sink) = Sink::try_new(handle) {
            sink.set_volume(self.master_volume);
            sink.append(UiSweep::new(dur_ms, f0, f1, harm, gain));
            sink.detach();
        }
    }

    pub fn play_hover(&self) {
        self.play_sweep(75, 420.0, 680.0, 1.5, 0.14);
    }

    pub fn play_select(&self) {
        self.play_sweep(170, 310.0, 740.0, 2.0, 0.22);
    }

    pub fn play_back(&self) {
        self.play_sweep(150, 560.0, 230.0, 1.5, 0.18);
    }

    pub fn play_launch(&self) {
        self.play_sweep(420, 160.0, 880.0, 1.5, 0.28);
    }
}
