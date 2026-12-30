//! Playback speed for the built-in player.
//!
//! `SharedSpeed` mirrors `SharedEq`: the interface writes it and the audio
//! thread reads it once per packet. `vis::Tapped` runs the resampler ahead
//! of the equalizer, so what is heard and drawn is the rate-shifted signal.
//! Pitch follows the rate, as a turntable's does. Other devices and Soloist
//! never pass through here and keep their own rate.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use librespot_playback::{NUM_CHANNELS, SAMPLE_RATE};

use crate::resample::Resampler;

/// The slowest and fastest rates the interface offers.
pub const RANGE: std::ops::RangeInclusive<f32> = 0.25..=2.5;
/// One keyboard step.
pub const STEP: f32 = 0.02;
/// The finest setting: Settings moves by it, and every speed lands on it.
pub const FINE: f32 = 0.01;
/// Nearer than this to the target the ramp snaps to it, so floating point
/// drift cannot leave the rate a hair off the chosen step.
const SETTLED: f32 = 0.0001;
/// How much of the remaining gap each packet covers while the speed eases
/// to a new setting. Packets are a few milliseconds, so a step takes about
/// a tenth of a second and does not click.
const RAMP: f32 = 0.10;
/// The resampler's rates are whole hertz and its kernel grows as they grow
/// apart, so the working rate is quantised to hundredths: a step of the
/// setting is always exact, and a mid-ramp rate needs no new filter.
const QUANTUM: f32 = 0.01;

/// The speed settings ask for, read by the audio thread per packet.
pub type SharedSpeed = Arc<AtomicU32>;

/// A shared speed at normal rate.
pub fn shared() -> SharedSpeed {
    Arc::new(AtomicU32::new(1.0f32.to_bits()))
}

/// The speed a shared value holds, within `RANGE`.
pub fn get(speed: &SharedSpeed) -> f32 {
    f32::from_bits(speed.load(Ordering::Relaxed)).clamp(*RANGE.start(), *RANGE.end())
}

/// Stores a speed the audio thread will reach for.
pub fn set(speed: &SharedSpeed, value: f32) {
    speed.store(
        value.clamp(*RANGE.start(), *RANGE.end()).to_bits(),
        Ordering::Relaxed,
    );
}

/// The quantized rates the resampler's whole-hertz input and output express
/// exactly: 44.1 kHz times a hundredth is a whole number.
fn from_hz(rate: f32) -> u32 {
    (rate * SAMPLE_RATE as f32).round() as u32
}

/// Resamples packets on their way to the sink: a rate of two plays every
/// second of signal in half a second, pitch climbing an octave with it.
/// The resampler engages the first time the speed leaves 1 and stays, so
/// coming back to 1 does not break the stream.
pub struct Processor {
    shared: SharedSpeed,
    /// Set once the speed has first left 1; processing stays on from then.
    engaged: bool,
    /// The resampler for the quantized `active` rate, `None` when that is 1.
    resampler: Option<Resampler>,
    /// The rate `resampler` was built for; a move to another step rebuilds.
    built: f32,
    /// The rate being produced, moving toward the setting.
    active: f32,
    /// Input converted for the resampler and its output, kept between calls.
    in_f32: Vec<f32>,
    out_f32: Vec<f32>,
}

impl Processor {
    pub fn new(shared: SharedSpeed) -> Self {
        Self {
            shared,
            engaged: false,
            resampler: None,
            built: 0.0,
            active: 1.0,
            in_f32: Vec::new(),
            out_f32: Vec::new(),
        }
    }

    /// Leaves the signal untouched at normal speed until resampling has
    /// run once; from then on it always processes so rate changes never
    /// interrupt the stream.
    pub fn process(&mut self, samples: &mut Vec<f64>) {
        let target = get(&self.shared);
        if !self.engaged {
            if target == 1.0 {
                return;
            }
            self.engaged = true;
        }
        self.active += (target - self.active) * RAMP;
        if (target - self.active).abs() < SETTLED {
            self.active = target;
        }
        let rate = (self.active / QUANTUM).round() * QUANTUM;
        if rate != self.built {
            self.resampler = Resampler::new(
                from_hz(rate),
                SAMPLE_RATE,
                NUM_CHANNELS as usize,
            );
            self.built = rate;
        }
        let Some(resampler) = &mut self.resampler else {
            return;
        };
        self.in_f32.clear();
        self.in_f32
            .extend(samples.iter().map(|sample| *sample as f32));
        self.out_f32.clear();
        resampler.process_into(&self.in_f32, &mut self.out_f32);
        samples.clear();
        samples.extend(self.out_f32.iter().map(|sample| f64::from(*sample)));
    }

    /// Drops the resampler's memory of the signal, like the equalizer's own
    /// reset: a seek or an interrupted track would otherwise play its tail
    /// over what replaces it. Natural track changes never reset, so the
    /// stream crosses them without a gap.
    pub fn reset(&mut self) {
        self.resampler = None;
        self.built = 0.0;
        self.active = get(&self.shared);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(frames: usize) -> Vec<f64> {
        (0..frames * NUM_CHANNELS as usize)
            .map(|i| (i as f32 * 0.01).sin() as f64)
            .collect()
    }

    #[test]
    fn untouched_at_normal_speed() {
        let shared = shared();
        let mut processor = Processor::new(shared);
        let mut samples = tone(441);
        processor.process(&mut samples);
        assert_eq!(samples.len(), 441 * NUM_CHANNELS as usize);
        assert!(!processor.engaged);
    }

    #[test]
    fn resampled_output_matches_the_rate_once_ramped() {
        let shared = shared();
        set(&shared, 2.0);
        let mut processor = Processor::new(shared);
        let mut total_in = 0;
        let mut total_out = 0;
        for packet in 0..100 {
            let mut samples = tone(441);
            processor.process(&mut samples);
            // The first packets ramp from 1 to the setting; they do not
            // count toward the steady rate.
            if packet >= 50 {
                total_in += 441;
                total_out += samples.len() / NUM_CHANNELS as usize;
            }
        }
        let ratio = total_out as f32 / total_in as f32;
        assert!((ratio - 0.5).abs() < 0.01, "ratio {ratio}");
    }

    #[test]
    fn resampling_follows_the_signal_up_an_octave() {
        let shared = shared();
        set(&shared, 2.0);
        let mut processor = Processor::new(shared);
        // A 1 kHz tone settles into the resampler as 2 kHz comes out.
        let mut out = Vec::new();
        for _ in 0..300 {
            let mut samples: Vec<f64> = (0..441 * NUM_CHANNELS as usize)
                .map(|i| {
                    (i as f64 / NUM_CHANNELS as f64 * 2.0 * std::f64::consts::PI * 1000.0
                        / f64::from(SAMPLE_RATE))
                    .sin()
                })
                .collect();
            processor.process(&mut samples);
            out.extend(samples);
        }
        // Count one channel's zero crossings over the output's last
        // second: twice the input's frequency, within the filter's
        // transient.
        let frames = SAMPLE_RATE as usize;
        let tail = &out[out.len() - frames * NUM_CHANNELS as usize..];
        let left: Vec<f64> = tail.iter().step_by(NUM_CHANNELS as usize).copied().collect();
        let crossings = left
            .windows(2)
            .filter(|pair| pair[0].signum() != pair[1].signum())
            .count();
        let hz = crossings as f64 / 2.0;
        assert!((hz - 2000.0).abs() < 50.0, "heard {hz} Hz, expected 2000");
    }

    #[test]
    fn changing_the_rate_still_consumes_every_input_frame() {
        let shared = shared();
        let mut processor = Processor::new(Arc::clone(&shared));
        set(&shared, 1.5);
        let mut samples = tone(441);
        processor.process(&mut samples);
        set(&shared, 0.75);
        processor.process(&mut samples);
        assert!(processor.active < 1.5);
    }

    #[test]
    fn reset_returns_to_the_setting() {
        let shared = shared();
        set(&shared, 1.5);
        let mut processor = Processor::new(Arc::clone(&shared));
        let mut samples = tone(441);
        processor.process(&mut samples);
        set(&shared, 1.0);
        processor.reset();
        assert_eq!(processor.active, 1.0);
        assert!(processor.resampler.is_none());
    }
}
