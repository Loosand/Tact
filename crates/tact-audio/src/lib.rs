#![deny(unsafe_code)]
//! Low-latency audio engine and Mechvibes V1/V2 open-licensed / local pack loader.

pub mod engine;
pub mod mechvibes;
mod zip;

pub use engine::{AudioEngine, AudioStatus};
pub use mechvibes::{
    DownloadPackCandidate, InstalledPack, MechvibesPack, import_sound_pack, remove_installed_pack,
    resolve_bundled_packs_dir, scan_bundled_packs, scan_downloads_for_packs, scan_installed_packs,
    validate_pack_dir,
};
