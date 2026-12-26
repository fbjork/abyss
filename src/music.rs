// Interleaved signed stereo. No file IO or allocation on the audio thread.
use std::sync::{Arc, Mutex};
const TRACK: &[u8] = include_bytes!("../assets/signal.pcm");
const RATE: u32 = 32000;
const LENGTH: usize = TRACK.len() / 4;
const SEAM: usize = RATE as usize / 8;
#[derive(Default)]
struct Mixer {
    phase: f64,
    gain: f32,
}
fn sample(frame: usize, channel: usize) -> f32 {
    let i = frame * 4 + channel * 2;
    i16::from_le_bytes([TRACK[i], TRACK[i + 1]]) as f32 / 32768.
}
fn loop_sample(frame: usize, c: usize) -> f32 {
    let a = sample(frame, c);
    if frame < LENGTH - SEAM {
        return a;
    }
    let j = frame - (LENGTH - SEAM);
    let f = j as f32 / SEAM as f32;
    a + (sample(j, c) - a) * f
}
impl Mixer {
    fn fill(&mut self, out: &mut [f32], rate: u32, ch: usize, on: bool) {
        let target = if on { 0.72 } else { 0. };
        if !on && self.gain == 0. {
            out.fill(0.);
            return;
        }
        let step = 1.6 / rate as f32;
        for frame in out.chunks_exact_mut(ch) {
            self.gain += (target - self.gain).clamp(-step, step);
            let i = self.phase as usize;
            let next = if i + 1 == LENGTH { SEAM } else { i + 1 };
            let read = |c| {
                let a = loop_sample(i, c);
                (a + (loop_sample(next, c) - a) * self.phase.fract() as f32) * self.gain
            };
            frame.fill(0.);
            if ch == 1 {
                frame[0] = (read(0) + read(1)) * 0.5;
            } else {
                frame[0] = read(0);
                frame[1] = read(1);
            }
            self.phase += RATE as f64 / rate as f64;
            if self.phase >= LENGTH as f64 {
                self.phase -= (LENGTH - SEAM) as f64;
            }
        }
        if self.gain == 0. {
            self.phase = 0.;
        }
    }
}
#[cfg(target_os = "macos")]
type Output = cpal::Stream;
#[cfg(not(target_os = "macos"))]
type Output = miniaudio::Device;
#[cfg(target_os = "macos")]
fn start(on: Arc<Mutex<crate::sound::Commands>>) -> Option<Output> {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let device = cpal::default_host().default_output_device()?;
    let config = device.default_output_config().ok()?.config();
    let (rate, ch) = (config.sample_rate, config.channels as usize);
    let mut mixer = Mixer::default();
    let mut effects = crate::sound::Effects::default();
    let stream = device
        .build_output_stream(
            config,
            move |out: &mut [f32], _| {
                effects.receive(&on);
                mixer.fill(out, rate, ch, effects.music);
                effects.mix(out, rate, ch);
            },
            |e| eprintln!("Audio: {e}"),
            None,
        )
        .ok()?;
    stream.play().ok()?;
    Some(stream)
}
#[cfg(not(target_os = "macos"))]
fn start(on: Arc<Mutex<crate::sound::Commands>>) -> Option<Output> {
    use miniaudio::*;
    let mut config = DeviceConfig::new(DeviceType::Playback);
    config.playback_mut().set_format(Format::F32);
    config.playback_mut().set_channels(2);
    config.set_sample_rate(RATE);
    let mut stream = Device::new(None, &config).ok()?;
    let mut mixer = Mixer::default();
    let mut effects = crate::sound::Effects::default();
    stream.set_data_callback(move |_, out, _| {
        effects.receive(&on);
        let data = out.as_samples_mut::<f32>();
        mixer.fill(data, RATE, 2, effects.music);
        effects.mix(data, RATE, 2);
    });
    stream.start().ok()?;
    Some(stream)
}
pub struct Audio {
    on: Arc<Mutex<crate::sound::Commands>>,
    stream: Option<Output>,
}
impl Audio {
    pub fn new() -> Self {
        let on = Arc::new(Mutex::new(crate::sound::Commands {
            music: true,
            ..Default::default()
        }));
        let stream = start(on.clone());
        if stream.is_none() {
            eprintln!("No audio output. Continuing silently.");
        }
        Self { on, stream }
    }
    pub fn set(&self, enabled: bool, diving: bool, g: &mut crate::Game) {
        let mut cmd = self.on.lock().unwrap();
        cmd.music = enabled;
        cmd.breathing = diving && g.living() > 0;
        if self.stream.is_some() && cmd.cues.len() < 32 {
            cmd.cues.append(&mut g.sounds);
        } else {
            g.sounds.clear();
        }
    }
}
pub fn preview() {
    let mut mixer = Mixer::default();
    let mut samples = vec![0f32; 10 * 48000 * 2];
    let (menu, walk) = samples.split_at_mut(5 * 48000 * 2);
    mixer.fill(menu, 48000, 2, true);
    mixer.fill(walk, 48000, 2, false);
    std::fs::write("intro/track.f32", bytemuck::cast_slice(&samples)).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn title_loop_and_exit_fade() {
        for rate in [32000, 44100, 48000] {
            let mut m = Mixer::default();
            let mut out = vec![0.; rate as usize * 2];
            m.fill(&mut out, rate, 2, true);
            assert!(out.iter().any(|x| x.abs() > 0.001));
            m.phase = LENGTH as f64 - 1.;
            m.fill(&mut out, rate, 2, true);
            assert!(m.phase < LENGTH as f64 && out.iter().all(|x| x.abs() <= 1.));
            m.fill(&mut out, rate, 2, false);
            assert!(out[rate as usize..].iter().all(|&x| x == 0.));
            assert_eq!(m.phase, 0.);
        }
    }
}
