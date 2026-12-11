#![deny(unsafe_code)]
//! Low-latency audio engine, procedural DSP physical switch synthesis, and Mechvibes support.

pub mod dsp;
pub mod engine;
pub mod mechvibes;
mod zip;

pub use dsp::{DspSoundBank, SAMPLE_RATE};
pub use engine::{AudioEngine, AudioStatus};
pub use mechvibes::{
    DownloadPackCandidate, InstalledPack, MechvibesPack, import_sound_pack, remove_installed_pack,
    scan_downloads_for_packs, scan_installed_packs, validate_pack_dir,
};
