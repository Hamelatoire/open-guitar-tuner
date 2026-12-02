use nice_plug::prelude::*;
use nice_plug_egui::EguiEditorState;
use std::sync::atomic::Ordering;
use std::sync::Arc;

mod editor;

use tuner_core::analyzer::Analyzer;
use tuner_core::notes::Tuning;

/// What the audio thread hands to the editor.
pub struct Shared {
    /// The current pitch in Hz, or 0 when no note is playing.
    pub freq: AtomicF32,
    /// The input level in dBFS, for the level meter.
    pub level_db: AtomicF32,
}

pub struct Tuner {
    params: Arc<TunerParams>,
    editor_state: Arc<EguiEditorState>,
    shared: Arc<Shared>,

    /// Created in `activate()`, once the sample rate is known.
    analyzer: Option<Analyzer>,
}

#[derive(Params)]
pub struct TunerParams {
    /// The pitch of A4 in Hz.
    #[id = "reference"]
    pub reference: FloatParam,

    /// The position of the tuning in [`Tuning::ALL`]. An int rather than an `EnumParam`
    /// because the list lives in `tuner-core`, which doesn't depend on nice-plug.
    #[id = "tuning"]
    pub tuning: IntParam,

    /// Silences the output, so the audience doesn't hear you tune.
    #[id = "mute"]
    pub mute: BoolParam,
}

impl Default for TunerParams {
    fn default() -> Self {
        Self {
            reference: FloatParam::new(
                "Reference A4",
                440.0,
                FloatRange::Linear {
                    min: 415.0,
                    max: 466.0,
                },
            )
            .with_step_size(1.0)
            .with_unit(" Hz"),
            tuning: IntParam::new(
                "Tuning",
                Tuning::Chromatic.index() as i32,
                IntRange::Linear {
                    min: 0,
                    max: Tuning::ALL.len() as i32 - 1,
                },
            )
            .with_value_to_string(Arc::new(|i| Tuning::from_index(i as usize).name().to_owned()))
            .with_string_to_value(Arc::new(|s| {
                Tuning::ALL
                    .iter()
                    .find(|t| t.name().eq_ignore_ascii_case(s.trim()))
                    .map(|t| t.index() as i32)
            })),
            mute: BoolParam::new("Mute", false),
        }
    }
}

impl TunerParams {
    pub fn tuning(&self) -> Tuning {
        Tuning::from_index(self.tuning.value() as usize)
    }
}

impl Default for Tuner {
    fn default() -> Self {
        Self {
            params: Arc::new(TunerParams::default()),
            editor_state: editor::default_state(),
            shared: Arc::new(Shared {
                freq: AtomicF32::new(0.0),
                level_db: AtomicF32::new(tuner_core::MINUS_INFINITY_DB),
            }),
            analyzer: None,
        }
    }
}

impl Plugin for Tuner {
    const NAME: &'static str = "Open Guitar Tuner";
    const VENDOR: &'static str = "hamelatoire";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];

    type Editor = editor::Editor;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        editor::create(
            self.editor_state.clone(),
            self.params.clone(),
            self.shared.clone(),
        )
    }

    fn activate(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl ActivateContext<Self>,
    ) -> bool {
        self.analyzer = Some(Analyzer::new(buffer_config.sample_rate));
        true
    }

    fn reset(&mut self) {
        if let Some(analyzer) = self.analyzer.as_mut() {
            analyzer.reset();
        }
        self.shared.freq.store(0.0, Ordering::Relaxed);
        self.shared
            .level_db
            .store(tuner_core::MINUS_INFINITY_DB, Ordering::Relaxed);
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let mute = self.params.mute.value();
        // Measuring only matters while someone can see the result.
        let mut analyzer = self
            .analyzer
            .as_mut()
            .filter(|_| self.editor_state.is_open());

        for mut samples in buffer.iter_samples() {
            if let Some(analyzer) = analyzer.as_deref_mut() {
                let channels = samples.len() as f32;
                let mono = samples.iter_mut().map(|s| *s).sum::<f32>() / channels;
                if analyzer.push(mono) {
                    let freq = analyzer.freq().unwrap_or(0.0);
                    self.shared.freq.store(freq, Ordering::Relaxed);
                    self.shared
                        .level_db
                        .store(analyzer.level_db(), Ordering::Relaxed);
                }
            }
            if mute {
                for s in samples.iter_mut() {
                    *s = 0.0;
                }
            }
        }

        ProcessStatus::Normal
    }
}

impl ClapPlugin for Tuner {
    const CLAP_ID: &'static str = "com.hamelatoire.tuner";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("A guitar and bass tuner");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Analyzer,
        ClapFeature::Utility,
        ClapFeature::Mono,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for Tuner {
    const VST3_CLASS_ID: [u8; 16] = *b"HamelatoireTuner";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Fx,
        Vst3SubCategory::Analyzer,
        Vst3SubCategory::Tools,
    ];
}

nice_export_clap!(Tuner);
nice_export_vst3!(Tuner);
