//! `tuner~`: listens to a signal and reports the note being played.
//!
//! The audio thread only measures. Each `bang` (from a `qmetro` in the device) sends what was
//! measured out of the outlet as one of:
//!
//! - `note <target midi> <cents> <freq>`: a note is playing; positive cents are sharp.
//! - `none`: no clear note.
//! - `level <dBFS>`: the input level, sent with every bang.
//! - `strings <midi> ...`: the open strings of the tuning, sent when the tuning changes (empty
//!   for chromatic).
//!
//! Attributes: `@reference` (A4 in Hz, default 440) and `@tuning` (the position in
//! `Tuning::ALL`, default 1, standard guitar).

use median::{
    atom::Atom,
    attr::{AttrBuilder, AttrType},
    builder::MSPWrappedBuilder,
    class::Class,
    max_sys::t_atom_long,
    num::{Float64, Int64},
    outlet::OutAnything,
    symbol::SymbolRef,
    wrapper::{attr_get_tramp, attr_set_tramp, MSPObjWrapped, MSPObjWrapper},
};
use std::convert::TryFrom;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;
use tuner_core::analyzer::Analyzer;
use tuner_core::notes::{self, Tuning};
use tuner_core::MINUS_INFINITY_DB;

/// An `f32` shared between the audio thread and the scheduler.
struct SharedF32(AtomicU32);

impl SharedF32 {
    fn new(v: f32) -> Self {
        Self(AtomicU32::new(v.to_bits()))
    }
    fn get(&self) -> f32 {
        f32::from_bits(self.0.load(Ordering::Relaxed))
    }
    fn set(&self, v: f32) {
        self.0.store(v.to_bits(), Ordering::Relaxed)
    }
}

fn sym(s: &str) -> SymbolRef {
    SymbolRef::try_from(s).expect("a valid symbol")
}

median::external! {
    #[name="tuner~"]
    pub struct TunerTilde {
        /// Created in `dsp_setup()`, once the sample rate is known. The audio thread only
        /// `try_lock`s it, so a sample-rate change can never block audio.
        analyzer: Mutex<Option<Analyzer>>,
        /// The current pitch in Hz, or 0 when no note is playing.
        freq: SharedF32,
        level_db: SharedF32,
        reference: Float64,
        tuning: Int64,
        /// The tuning whose strings were last sent, or -1 to send them on the next bang.
        sent_tuning: Int64,
        out: OutAnything,
    }

    impl MSPObjWrapped<TunerTilde> for TunerTilde {
        fn new(builder: &mut dyn MSPWrappedBuilder<Self>) -> Self {
            builder.add_signal_inlets_with_assist(&["(signal) Audio to tune; bang to report"]);
            Self {
                analyzer: Mutex::new(None),
                freq: SharedF32::new(0.0),
                level_db: SharedF32::new(MINUS_INFINITY_DB),
                reference: Float64::new(440.0),
                tuning: Int64::new(Tuning::GuitarStandard.index() as t_atom_long),
                sent_tuning: Int64::new(-1),
                out: builder.add_anything_outlet_with_assist(
                    "note <midi> <cents> <Hz>, none, level <dB>, strings <midi>...",
                ),
            }
        }

        fn dsp_setup(&self, sample_rate: f64) {
            if let Ok(mut analyzer) = self.analyzer.lock() {
                *analyzer = Some(Analyzer::new(sample_rate as f32));
            }
            self.freq.set(0.0);
        }

        fn perform(&self, ins: &[&[f64]], _outs: &mut [&mut [f64]], nframes: usize) {
            let Ok(mut guard) = self.analyzer.try_lock() else { return };
            let Some(analyzer) = guard.as_mut() else { return };
            for &sample in &ins[0][..nframes] {
                if analyzer.push(sample as f32) {
                    self.freq.set(analyzer.freq().unwrap_or(0.0));
                    self.level_db.set(analyzer.level_db());
                }
            }
        }

        fn class_setup(c: &mut Class<MSPObjWrapper<Self>>) {
            c.add_attribute(
                AttrBuilder::new_accessors(
                    "reference",
                    AttrType::Float64,
                    Self::reference_tramp,
                    Self::set_reference_tramp,
                )
                .build()
                .unwrap(),
            )
            .expect("failed to add the reference attribute");
            c.add_attribute(
                AttrBuilder::new_accessors(
                    "tuning",
                    AttrType::Int64,
                    Self::tuning_tramp,
                    Self::set_tuning_tramp,
                )
                .build()
                .unwrap(),
            )
            .expect("failed to add the tuning attribute");
        }
    }

    impl TunerTilde {
        #[bang]
        pub fn bang(&self) {
            let tuning = self.current_tuning();
            if self.sent_tuning.get() != tuning.index() as t_atom_long {
                self.sent_tuning.set(tuning.index() as t_atom_long);
                let strings: Vec<Atom> =
                    tuning.strings().iter().map(|&m| Atom::from(m as i64)).collect();
                let _ = self.out.send_anything(sym("strings"), &strings);
            }

            let _ = self
                .out
                .send_anything(sym("level"), &[Atom::from(self.level_db.get() as f64)]);

            let freq = self.freq.get();
            if freq > 0.0 {
                let reading = notes::reading(freq, self.reference.get() as f32, tuning);
                let _ = self.out.send_anything(
                    sym("note"),
                    &[
                        Atom::from(reading.target as i64),
                        Atom::from(reading.cents as f64),
                        Atom::from(freq as f64),
                    ],
                );
            } else {
                let _ = self.out.send_anything(sym("none"), &[]);
            }
        }

        fn current_tuning(&self) -> Tuning {
            Tuning::from_index(self.tuning.get().max(0) as usize)
        }

        #[attr_get_tramp]
        pub fn reference(&self) -> f64 {
            self.reference.get()
        }

        #[attr_set_tramp]
        pub fn set_reference(&self, v: f64) {
            self.reference.set(v.clamp(415.0, 466.0));
        }

        #[attr_get_tramp]
        pub fn tuning(&self) -> t_atom_long {
            self.tuning.get()
        }

        #[attr_set_tramp]
        pub fn set_tuning(&self, v: t_atom_long) {
            let index = v.clamp(0, Tuning::ALL.len() as t_atom_long - 1);
            self.tuning.set(index);
        }
    }
}
