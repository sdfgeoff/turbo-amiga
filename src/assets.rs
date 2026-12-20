use macroquad::audio::{load_sound_from_bytes, Sound};
macro_rules! asset {
    ($n:literal) => {
        include_bytes!(concat!(env!("OUT_DIR"), "/", $n))
    };
}

fn wav(mut data: &[u8], rate: u32) -> Vec<u8> {
    if data.starts_with(b"FORM") {
        let o = data.windows(4).position(|b| b == b"BODY").unwrap() + 8;
        data = &data[o..];
    }
    // Keep low-pitched effects in the sample-rate range accepted by Web Audio.
    let repeat = 8000u32.div_ceil(rate);
    let rate = rate * repeat;
    let len = data.len() as u32 * repeat;
    let mut out = b"RIFF....WAVEfmt \x10\0\0\0\x01\0\x01\0........\x01\0\x08\0data....".to_vec();
    for (i, v) in [(4, 36 + len), (24, rate), (28, rate), (40, len)] {
        out[i..i + 4].copy_from_slice(&v.to_le_bytes())
    }
    out.extend(
        data.iter()
            .flat_map(|b| std::iter::repeat_n(b ^ 128, repeat as usize)),
    );
    out
}

// Periods in Turbo's sample descriptors are measured in audio clock ticks.
pub struct Audio(Vec<(usize, u16, Sound)>, Vec<usize>);
impl Audio {
    pub async fn new() -> Self {
        let mut sounds = vec![];
        for (n, data, periods) in [
            (0, asset!("sounds-expl").as_slice(), &[900, 1000][..]),
            (1, asset!("sounds-missile"), &[900, 950]),
            (2, asset!("sounds-Damage.snd"), &[400]),
            (3, asset!("sounds-TearOut.snd"), &[600, 900, 950]),
            (4, asset!("sounds-siren"), &[360]),
            (5, asset!("sounds-bell"), &[500, 900]),
            (6, asset!("sounds-ungk"), &[2700, 2800]),
            (
                7,
                asset!("sounds-car"),
                &[
                    340, 370, 400, 430, 460, 490, 520, 550, 580, 610, 640, 670, 700,
                ],
            ),
            (8, asset!("sounds-scream"), &[600]),
            (9, asset!("sounds-bass"), &[700, 800]),
        ] {
            for &period in periods {
                let sound = load_sound_from_bytes(&wav(data, 3579545 / period as u32))
                    .await
                    .unwrap();
                sounds.push((n, period, sound))
            }
        }
        Self(sounds, vec![])
    }

    pub fn silence_motors(&mut self) {
        for i in self.1.drain(..) {
            macroquad::audio::stop_sound(&self.0[i].2)
        }
    }
    pub fn frame(&mut self, events: &[(usize, u16)]) {
        use macroquad::audio::{play_sound, stop_sound, PlaySoundParams};
        let mut motors = vec![];
        for &(id, period) in events {
            let Some((i, (_, _, sample))) = self
                .0
                .iter()
                .enumerate()
                .filter(|(_, v)| v.0 == id)
                .min_by_key(|(_, v)| v.1.abs_diff(period))
            else {
                continue;
            };
            let looped = matches!(id, 4 | 7);
            if looped {
                if motors.contains(&i) {
                    continue;
                }
                motors.push(i);
                if self.1.contains(&i) {
                    continue;
                }
            }
            play_sound(
                sample,
                PlaySoundParams {
                    looped,
                    volume: if id == 7 { 0.16 } else { 0.65 },
                },
            );
        }
        for &i in &self.1 {
            if !motors.contains(&i) {
                stop_sound(&self.0[i].2)
            }
        }
        self.1 = motors;
    }
}
