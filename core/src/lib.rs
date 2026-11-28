//! Everything the tuner knows about pitch, shared by the VST3/CLAP plugin and the Max external.
//! It has no plugin-framework dependencies, so both can link it.

pub mod analyzer;
pub mod notes;
pub mod pitch;

/// The level reported for silence, in dBFS.
pub const MINUS_INFINITY_DB: f32 = -100.0;

/// Converts a linear amplitude to dBFS, flooring at [`MINUS_INFINITY_DB`].
pub fn gain_to_db(gain: f32) -> f32 {
    if gain > 0.0 {
        (20.0 * gain.log10()).max(MINUS_INFINITY_DB)
    } else {
        MINUS_INFINITY_DB
    }
}
