//! Captures microphone and system audio and cuts each into utterances (16 kHz mono WAV).
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

const RATE: usize = 16_000;
const FRAME: usize = RATE * 30 / 1000;
// A pause this long ends an utterance.
const END_SILENCE: usize = RATE / 2;
// Past SOFT_LEN of speech, a breath this short ends it too, so a fast talker's words show up within seconds.
const SOFT_LEN: usize = RATE * 4;
const SHORT_PAUSE: usize = RATE * 15 / 100;
const MIN_SPEECH: usize = RATE * 3 / 10;
const MAX_LEN: usize = RATE * 8;
/// Clips waiting for transcription are joined up to this length (Whisper reads 30 seconds at a time),
/// with a short silence between them so words at the joins stay apart.
pub const MAX_BATCH: usize = RATE * 25;
pub const GAP: usize = RATE / 5;
// ponytail: fixed energy gate; raise it if a noisy room triggers it, or swap in a real VAD.
const GATE: f32 = 0.006;

#[derive(Default)]
pub struct Segmenter {
    pending: Vec<f32>,
    speech: Vec<f32>,
    voiced: usize,
    silence: usize,
}

impl Segmenter {
    /// Feeds 16 kHz mono samples; returns the utterances that finished.
    pub fn push(&mut self, samples: &[f32]) -> Vec<Vec<f32>> {
        self.pending.extend_from_slice(samples);
        let mut done = vec![];
        while self.pending.len() >= FRAME {
            let frame: Vec<f32> = self.pending.drain(..FRAME).collect();
            let rms = (frame.iter().map(|s| s * s).sum::<f32>() / FRAME as f32).sqrt();
            if rms > GATE {
                self.voiced += FRAME;
                self.silence = 0;
            } else {
                self.silence += FRAME;
            }
            self.speech.extend(frame);
            if self.voiced == 0 {
                // Keep a short lead-in so the first syllable is not clipped.
                let extra = self.speech.len().saturating_sub(FRAME * 8);
                self.speech.drain(..extra);
            } else if self.silence >= END_SILENCE
                || (self.speech.len() >= SOFT_LEN && self.silence >= SHORT_PAUSE)
                || self.speech.len() >= MAX_LEN
            {
                done.extend(self.flush());
            }
        }
        done
    }

    pub fn flush(&mut self) -> Option<Vec<f32>> {
        let speech = std::mem::take(&mut self.speech);
        let voiced = std::mem::take(&mut self.voiced);
        self.silence = 0;
        (voiced >= MIN_SPEECH).then_some(speech)
    }
}

/// Averages input samples into 16 kHz bins, carrying the remainder between chunks.
pub struct Resampler {
    step: f64,
    pos: f64,
    sum: f32,
    n: u32,
    last: f32,
}

impl Resampler {
    pub fn new(from: u32) -> Self {
        Self { step: RATE as f64 / from as f64, pos: 0.0, sum: 0.0, n: 0, last: 0.0 }
    }
    pub fn run(&mut self, input: &[f32]) -> Vec<f32> {
        let mut out = vec![];
        for s in input {
            self.sum += s;
            self.n += 1;
            self.pos += self.step;
            while self.pos >= 1.0 {
                self.pos -= 1.0;
                if self.n > 0 {
                    self.last = self.sum / self.n as f32;
                    self.sum = 0.0;
                    self.n = 0;
                }
                out.push(self.last);
            }
        }
        out
    }
}

pub fn wav(samples: &[f32]) -> Vec<u8> {
    let data = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + data as usize);
    b.extend(b"RIFF");
    b.extend((36 + data).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend((RATE as u32).to_le_bytes());
    b.extend((RATE as u32 * 2).to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend(data.to_le_bytes());
    for s in samples {
        b.extend(((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    b
}

/// Name of the device system sound plays through.
pub fn output_name() -> Option<String> {
    cpal::default_host().default_output_device()?.description().ok().map(|d| d.name().to_string())
}

/// Runs until `running` clears. Blocking: call it on its own thread.
/// `system` taps the default output device instead of the microphone.
/// While `muted` returns true the sound is replaced with silence.
pub fn capture(
    system: bool,
    running: Arc<AtomicBool>,
    muted: impl Fn() -> bool,
    ready: impl FnOnce(),
    mut on_speech: impl FnMut(Vec<f32>),
) -> Result<(), String> {
    let host = cpal::default_host();
    let (device, config) = if system {
        let d = host.default_output_device().ok_or("No speaker or headphones found")?;
        let c = d.default_output_config().map_err(|e| e.to_string())?;
        (d, c)
    } else {
        let d = host.default_input_device().ok_or("No microphone found")?;
        let c = d.default_input_config().map_err(|e| e.to_string())?;
        (d, c)
    };
    let channels = config.channels() as usize;
    let mut resampler = Resampler::new(config.sample_rate());
    let (tx, rx) = mpsc::channel::<Result<Vec<f32>, String>>();
    let err_tx = tx.clone();
    let on_err = move |e: cpal::Error| {
        // Overruns are recoverable; only a lost device ends the capture.
        if matches!(e.kind(), cpal::ErrorKind::DeviceNotAvailable | cpal::ErrorKind::StreamInvalidated) {
            let _ = err_tx.send(Err(e.to_string()));
        }
    };
    macro_rules! open {
        ($t:ty, $to:expr) => {
            device.build_input_stream(
                config.config(),
                move |data: &[$t], _: &_| {
                    let mono = data
                        .chunks(channels)
                        .map(|c| c.iter().map(|s| $to(*s)).sum::<f32>() / channels as f32)
                        .collect();
                    let _ = tx.send(Ok(mono));
                },
                on_err,
                None,
            )
        };
    }
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => open!(f32, |s: f32| s),
        cpal::SampleFormat::I16 => open!(i16, |s: i16| s as f32 / 32768.0),
        cpal::SampleFormat::I32 => open!(i32, |s: i32| s as f32 / 2147483648.0),
        f => return Err(format!("Unsupported audio format {f}")),
    }
    .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    ready();

    let mut seg = Segmenter::default();
    while running.load(Ordering::Relaxed) {
        let mut samples = match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(Ok(s)) => resampler.run(&s),
            Ok(Err(e)) => {
                seg.flush().into_iter().for_each(&mut on_speech);
                return Err(e);
            }
            // Windows sends nothing while the speakers are idle, so supply the silence ourselves.
            Err(_) => vec![0.0; RATE / 5],
        };
        if muted() {
            samples.fill(0.0);
        }
        seg.push(&samples).into_iter().for_each(&mut on_speech);
    }
    seg.flush().into_iter().for_each(&mut on_speech);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuts_speech_at_silence_and_ignores_clicks() {
        let tone = |n: usize| (0..n).map(|i| (i as f32 * 0.2).sin() * 0.2).collect::<Vec<_>>();
        let mut s = Segmenter::default();
        assert!(s.push(&vec![0.0; RATE * 2]).is_empty());
        assert!(s.push(&tone(RATE)).is_empty());
        let out = s.push(&vec![0.0; RATE]);
        assert_eq!(out.len(), 1);
        assert!(out[0].len() > RATE && out[0].len() < RATE * 2 + FRAME);
        s.push(&tone(FRAME * 2));
        assert!(s.push(&vec![0.0; RATE]).is_empty());
        assert!(s.push(&tone(MAX_LEN + RATE)).len() == 1);
        // Nonstop talk with only short breaths still comes out in pieces of a few seconds.
        let mut s = Segmenter::default();
        let breath = vec![0.0; SHORT_PAUSE + FRAME];
        let talk: Vec<f32> = (0..6).flat_map(|_| [tone(RATE), breath.clone()].concat()).collect();
        let cut = s.push(&talk);
        assert!(cut.len() == 1 && cut[0].len() < MAX_LEN, "cut after about 4 s at a breath");
    }

    #[test]
    fn resamples_by_ratio() {
        for rate in [8_000, 44_100, 48_000] {
            let mut r = Resampler::new(rate);
            let n: usize = (0..100).map(|_| r.run(&vec![0.5; rate as usize / 100]).len()).sum();
            assert!(n.abs_diff(RATE) <= 1, "{rate} gave {n}");
        }
        assert_eq!(wav(&[0.0; 10]).len(), 64);
    }
}
