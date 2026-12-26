// Mono signed 16-bit effects. Keep all voices on the audio thread.
use crate::hostile::Species;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Boot(bool),
    Rifle,
    Glide(Species),
    Strike(Species),
    Death(Species),
    Land,
}

#[derive(Default)]
pub struct Commands {
    pub music: bool,
    pub breathing: bool,
    pub cues: Vec<Cue>,
}

macro_rules! clip {
    ($name:literal) => {
        include_bytes!(concat!("../assets/fx/", $name, ".pcm"))
    };
}

#[derive(Default)]
struct Voice {
    data: &'static [u8],
    cursor: f64,
    pitch: f32,
    gain: f32,
    pan: f32,
}
impl Voice {
    fn read(&mut self, step: f64) -> f32 {
        let i = self.cursor as usize * 2;
        if i + 3 >= self.data.len() {
            return 0.;
        }
        let sample = |k| i16::from_le_bytes([self.data[k], self.data[k + 1]]) as f32 / 32768.;
        let v = sample(i) + (sample(i + 2) - sample(i)) * self.cursor.fract() as f32;
        self.cursor += step * self.pitch as f64;
        v * self.gain
    }
}

#[derive(Default)]
pub struct Effects {
    voices: [Voice; 16],
    next: usize,
    breath: Voice,
    breathing: bool,
    pub music: bool,
}
fn pitch(kind: Species) -> f32 {
    match kind {
        Species::Siren => 0.94,
        Species::Husk => 0.7,
        Species::Warden => 1.08,
        Species::Reaver => 0.61,
        Species::Knifefin => 1.19,
    }
}
impl Effects {
    pub fn trigger(&mut self, cue: Cue) {
        let mut play = |data: &'static [u8], pitch, gain, pan| {
            self.voices[self.next] = Voice {
                data,
                pitch,
                gain,
                pan,
                cursor: 0.,
            };
            self.next = (self.next + 1) % self.voices.len();
        };
        match cue {
            Cue::Boot(left) => play(
                clip!("boot"),
                if left { 0.88 } else { 1.02 },
                0.82,
                if left { -0.24 } else { 0.24 },
            ),
            Cue::Rifle => play(clip!("rifle"), 1., 1.38, 0.),
            Cue::Glide(k) => {
                if k.armed() {
                    play(clip!("boot"), pitch(k), 0.75, 0.);
                }
                play(clip!("glide"), pitch(k), 1.17, -0.2);
                play(clip!("whisper"), pitch(k) * 0.69, 0.49, 0.23);
            }
            Cue::Strike(k) => {
                if k.armed() {
                    play(clip!("rifle"), pitch(k) * 1.4, 0.83, 0.);
                }
                play(clip!("strike"), pitch(k), 0.62, 0.);
                play(clip!("death"), pitch(k) * 1.65, 0.44, 0.15);
            }
            Cue::Death(k) => play(clip!("death"), pitch(k) * 0.88, 1.12, 0.),
            Cue::Land => play(clip!("land"), 0.87, 1.16, 0.),
        }
    }
    pub fn receive(&mut self, commands: &Mutex<Commands>) {
        if let Ok(mut cmd) = commands.try_lock() {
            self.music = cmd.music;
            self.breathing = cmd.breathing;
            for cue in cmd.cues.drain(..) {
                self.trigger(cue);
            }
        }
    }
    pub fn mix(&mut self, out: &mut [f32], rate: u32, ch: usize) {
        let step = 32000. / rate as f64;
        let fade = 4. / rate as f32;
        for frame in out.chunks_exact_mut(ch) {
            let target = if self.breathing { 0.64 } else { 0. };
            let b = &mut self.breath;
            b.gain += (target - b.gain).clamp(-fade, fade);
            if b.gain == 0. || b.cursor as usize * 2 + 3 >= b.data.len() {
                b.cursor = 0.;
                b.data = clip!("breath");
                b.pitch = 1.;
            }
            let mut sum = b.read(step);
            let mut side = 0.;
            for v in &mut self.voices {
                let x = v.read(step);
                sum += x;
                side += x * v.pan;
            }
            if ch == 1 {
                frame[0] = (frame[0] + sum).clamp(-1., 1.);
            } else {
                frame[0] = (frame[0] + sum - side).clamp(-1., 1.);
                frame[1] = (frame[1] + sum + side).clamp(-1., 1.);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mix_breaths_attacks_and_silence() {
        for (rate, ch) in [(32000, 1), (44100, 2), (48000, 2)] {
            let mut mixer = Effects::default();
            let commands = Mutex::new(Commands {
                breathing: true,
                ..Default::default()
            });
            mixer.receive(&commands);
            let mut data = vec![0.; rate as usize * ch * 6];
            mixer.mix(&mut data, rate, ch);
            for breath in [
                &data[..rate as usize * ch * 3],
                &data[rate as usize * ch * 5..],
            ] {
                assert!(breath.iter().any(|v| v.abs() > 0.01));
            }
            for cue in [
                Cue::Boot(true),
                Cue::Boot(false),
                Cue::Rifle,
                Cue::Glide(Species::Siren),
                Cue::Strike(Species::Husk),
                Cue::Death(Species::Knifefin),
                Cue::Land,
            ] {
                let mut effect = Effects::default();
                effect.trigger(cue);
                let samples = &mut data[..rate as usize * ch];
                samples.fill(0.);
                effect.mix(samples, rate, ch);
                assert!(samples.iter().any(|v| v.abs() > 0.01), "{cue:?}");
                mixer.trigger(cue);
            }
            commands.lock().unwrap().breathing = false;
            mixer.receive(&commands);
            data.fill(0.);
            mixer.mix(&mut data, rate, ch);
            assert!(data.iter().all(|v| v.abs() <= 1.));
            assert!(data[rate as usize * ch * 4..].iter().all(|v| *v == 0.));
        }
    }
}
