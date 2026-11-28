//! Note names, cents and the tunings the plugin knows.

const NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];

/// The MIDI note number of `freq` as a fraction: 69.0 is A4 at `a4` Hz.
pub fn midi_from_freq(freq: f32, a4: f32) -> f32 {
    69.0 + 12.0 * (freq / a4).log2()
}

pub fn freq_from_midi(midi: i32, a4: f32) -> f32 {
    a4 * 2f32.powf((midi - 69) as f32 / 12.0)
}

/// The note's letter without the octave, such as `"F#"`.
pub fn note_letter(midi: i32) -> &'static str {
    NAMES[midi.rem_euclid(12) as usize]
}

/// The note's octave in scientific pitch notation, where middle C is C4.
pub fn note_octave(midi: i32) -> i32 {
    midi.div_euclid(12) - 1
}

pub fn note_name(midi: i32) -> String {
    format!("{}{}", note_letter(midi), note_octave(midi))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tuning {
    Chromatic,
    GuitarStandard,
    GuitarHalfDown,
    GuitarDropD,
    GuitarDadgad,
    GuitarOpenG,
    Guitar7String,
    Bass4String,
    Bass5String,
    BassDropD,
}

impl Tuning {
    /// Every tuning, in menu order. Hosts and Max save the position in this list, so add new
    /// tunings at the end.
    pub const ALL: [Tuning; 10] = [
        Tuning::Chromatic,
        Tuning::GuitarStandard,
        Tuning::GuitarHalfDown,
        Tuning::GuitarDropD,
        Tuning::GuitarDadgad,
        Tuning::GuitarOpenG,
        Tuning::Guitar7String,
        Tuning::Bass4String,
        Tuning::Bass5String,
        Tuning::BassDropD,
    ];

    /// The tuning at `index` in [`ALL`][Self::ALL], or chromatic when out of range.
    pub fn from_index(index: usize) -> Tuning {
        Self::ALL.get(index).copied().unwrap_or(Tuning::Chromatic)
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|t| *t == self).unwrap_or(0)
    }

    pub fn name(self) -> &'static str {
        match self {
            Tuning::Chromatic => "Chromatic",
            Tuning::GuitarStandard => "Guitar: Standard",
            Tuning::GuitarHalfDown => "Guitar: Half step down",
            Tuning::GuitarDropD => "Guitar: Drop D",
            Tuning::GuitarDadgad => "Guitar: DADGAD",
            Tuning::GuitarOpenG => "Guitar: Open G",
            Tuning::Guitar7String => "Guitar: 7-string",
            Tuning::Bass4String => "Bass: 4-string",
            Tuning::Bass5String => "Bass: 5-string",
            Tuning::BassDropD => "Bass: Drop D",
        }
    }

    /// The open strings as MIDI notes, lowest first. Empty for chromatic.
    pub fn strings(self) -> &'static [i32] {
        match self {
            Tuning::Chromatic => &[],
            Tuning::GuitarStandard => &[40, 45, 50, 55, 59, 64],
            Tuning::GuitarHalfDown => &[39, 44, 49, 54, 58, 63],
            Tuning::GuitarDropD => &[38, 45, 50, 55, 59, 64],
            Tuning::GuitarDadgad => &[38, 45, 50, 55, 57, 62],
            Tuning::GuitarOpenG => &[38, 43, 50, 55, 59, 62],
            Tuning::Guitar7String => &[35, 40, 45, 50, 55, 59, 64],
            Tuning::Bass4String => &[28, 33, 38, 43],
            Tuning::Bass5String => &[23, 28, 33, 38, 43],
            Tuning::BassDropD => &[26, 33, 38, 43],
        }
    }

    /// The note to tune `midi` towards: the nearest semitone for chromatic, otherwise the
    /// nearest open string.
    pub fn target(self, midi: f32) -> i32 {
        self.strings()
            .iter()
            .copied()
            .min_by(|a, b| {
                let da = (*a as f32 - midi).abs();
                let db = (*b as f32 - midi).abs();
                da.total_cmp(&db)
            })
            .unwrap_or_else(|| midi.round() as i32)
    }
}

/// What the display shows for one detected pitch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reading {
    /// The note being tuned to.
    pub target: i32,
    /// How far the pitch is from the target: positive is sharp.
    pub cents: f32,
}

pub fn reading(freq: f32, a4: f32, tuning: Tuning) -> Reading {
    let midi = midi_from_freq(freq, a4);
    let target = tuning.target(midi);
    Reading {
        target,
        cents: (midi - target as f32) * 100.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_notes_in_scientific_pitch() {
        assert_eq!(note_name(69), "A4");
        assert_eq!(note_name(60), "C4");
        assert_eq!(note_name(40), "E2");
        assert_eq!(note_name(23), "B0");
        assert_eq!(note_name(66), "F#4");
    }

    #[test]
    fn converts_between_notes_and_frequencies() {
        assert!((freq_from_midi(40, 440.0) - 82.407).abs() < 0.01);
        assert!((midi_from_freq(440.0, 440.0) - 69.0).abs() < 1e-5);
        assert!((midi_from_freq(432.0, 432.0) - 69.0).abs() < 1e-5);
    }

    #[test]
    fn chromatic_reads_the_nearest_semitone() {
        let r = reading(445.0, 440.0, Tuning::Chromatic);
        assert_eq!(r.target, 69);
        assert!((r.cents - 19.56).abs() < 0.1);
    }

    #[test]
    fn a_tuning_reads_the_nearest_string_even_when_far_off() {
        // A low E string tuned a whole tone down still reads as E, flat, not as D.
        let d2 = freq_from_midi(38, 440.0);
        let r = reading(d2, 440.0, Tuning::GuitarStandard);
        assert_eq!(r.target, 40);
        assert!((r.cents + 200.0).abs() < 0.1);
    }

    #[test]
    fn the_reference_pitch_moves_every_note() {
        let a1_at_432 = freq_from_midi(33, 432.0);
        let r = reading(a1_at_432, 432.0, Tuning::Bass4String);
        assert_eq!(r.target, 33);
        assert!(r.cents.abs() < 0.1);
        // The same string reads about 32 cents flat against A = 440.
        let r = reading(a1_at_432, 440.0, Tuning::Bass4String);
        assert!((r.cents + 31.77).abs() < 0.1);
    }

    #[test]
    fn every_tuning_lists_its_strings_lowest_first() {
        for tuning in Tuning::ALL {
            let strings = tuning.strings();
            assert!(strings.windows(2).all(|w| w[0] < w[1]));
            assert_eq!(Tuning::from_index(tuning.index()), tuning);
        }
    }
}
