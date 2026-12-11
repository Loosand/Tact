//! Mechvibes V1 / V2 sound pack parser, validator, and local `.zip` / folder importer.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Component, Path, PathBuf};

use kira::sound::static_sound::StaticSoundData;
use serde_json::Value;
use tact_core::traits::SynthesizedVoice;
use tact_core::{KeyAction, PhysicalKey, SoundSource};

use crate::zip::Archive;

const MAX_ZIP_FILE_BYTES: usize = 32 * 1024 * 1024;
const MAX_ZIP_TOTAL_BYTES: usize = 64 * 1024 * 1024;
const MAX_MANIFEST_BYTES: usize = 256 * 1024;
const MAX_DOWNLOAD_SCAN_ENTRIES: usize = 20;
const MAX_DOWNLOAD_CANDIDATES: usize = 6;

/// Metadata for a locally installed Mechvibes sound pack under `<config_dir>/sounds/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledPack {
    /// Directory slug identifier stored in [`tact_core::SoundSelection::CustomPack`].
    pub id: String,
    /// Display name read from `config.json` (or derived from directory name).
    pub name: String,
    /// Optional pack author from `config.json`.
    pub author: Option<String>,
    /// Pack directory path on disk.
    pub dir: PathBuf,
    /// Total file size in bytes.
    pub size_bytes: u64,
}

/// A Mechvibes sound pack archive or folder discovered in a downloads directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadPackCandidate {
    /// Full path to the `.zip` archive or unpacked pack folder.
    pub path: PathBuf,
    /// Human-readable pack name read from `config.json` (fallback: filename stem).
    pub display_name: String,
    /// Optional pack author from `config.json`.
    pub author: Option<String>,
    /// Whether `path` is a `.zip` file (`false` for an unpacked folder).
    pub is_zip: bool,
}

#[derive(Debug)]
enum PackSpec {
    V1Single {
        audio: PathBuf,
        defines: BTreeMap<String, (f64, f64)>,
    },
    V1Multi {
        generic_down: Vec<PathBuf>,
        generic_up: Vec<PathBuf>,
        defines_down: BTreeMap<String, PathBuf>,
        defines_up: BTreeMap<String, PathBuf>,
    },
    V2Single {
        audio: PathBuf,
        defines: BTreeMap<String, Vec<(f64, f64)>>,
    },
    V2Multi {
        defines: BTreeMap<String, Vec<PathBuf>>,
    },
}

#[derive(Default)]
struct KeySamples {
    down: Vec<StaticSoundData>,
    up: Vec<StaticSoundData>,
}

/// Decoded in-memory Mechvibes V1/V2 sound pack ready for low-latency playback.
pub struct MechvibesPack {
    title: String,
    by_code: HashMap<String, KeySamples>,
    generic_down: Vec<StaticSoundData>,
    generic_up: Vec<StaticSoundData>,
}

impl MechvibesPack {
    /// Loads and decodes a validated Mechvibes pack directory into memory.
    ///
    /// # Errors
    ///
    /// Returns an error description if `config.json` is invalid, referenced audio files are
    /// missing or undecodable, or zero playable samples are produced.
    pub fn load(dir: &Path) -> Result<Self, String> {
        let (title, _) = read_pack_metadata(dir);
        let title = title.unwrap_or_else(|| {
            dir.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Custom Pack")
                .to_string()
        });
        let spec = parse_pack_manifest(dir)?;
        let mut by_code: HashMap<String, KeySamples> = HashMap::new();
        let mut generic_down = Vec::new();
        let mut generic_up = Vec::new();

        match spec {
            PackSpec::V1Single { audio, defines } => {
                let base = StaticSoundData::from_file(&audio)
                    .map_err(|e| format!("failed to decode {}: {e}", audio.display()))?;
                for (code, (start_ms, dur_ms)) in defines {
                    if let Some(slice) = safe_slice_range(&base, start_ms, start_ms + dur_ms) {
                        generic_down.push(slice.clone());
                        by_code.insert(
                            code,
                            KeySamples {
                                down: vec![slice],
                                up: Vec::new(),
                            },
                        );
                    }
                }
            }
            PackSpec::V1Multi {
                generic_down: g_down,
                generic_up: g_up,
                defines_down,
                defines_up,
            } => {
                let mut cache: HashMap<PathBuf, StaticSoundData> = HashMap::new();
                for path in g_down {
                    generic_down.push(load_cached(&mut cache, &path)?);
                }
                for path in g_up {
                    generic_up.push(load_cached(&mut cache, &path)?);
                }
                for (code, path) in defines_down {
                    let data = load_cached(&mut cache, &path)?;
                    if generic_down.is_empty() {
                        generic_down.push(data.clone());
                    }
                    by_code.entry(code).or_default().down.push(data);
                }
                for (code, path) in defines_up {
                    let data = load_cached(&mut cache, &path)?;
                    by_code.entry(code).or_default().up.push(data);
                }
            }
            PackSpec::V2Single { audio, defines } => {
                let base = StaticSoundData::from_file(&audio)
                    .map_err(|e| format!("failed to decode {}: {e}", audio.display()))?;
                for (key_name, timings) in defines {
                    let Some(down) = safe_slice_range(&base, timings[0].0, timings[0].1) else {
                        continue;
                    };
                    let up = timings
                        .get(1)
                        .and_then(|(s, e)| safe_slice_range(&base, *s, *e));
                    generic_down.push(down.clone());
                    by_code.insert(
                        key_name,
                        KeySamples {
                            down: vec![down],
                            up: up.into_iter().collect(),
                        },
                    );
                }
            }
            PackSpec::V2Multi { defines } => {
                let mut cache: HashMap<PathBuf, StaticSoundData> = HashMap::new();
                for (key_name, files) in defines {
                    let down = load_cached(&mut cache, &files[0])?;
                    let up = match files.get(1) {
                        Some(path) => Some(load_cached(&mut cache, path)?),
                        None => None,
                    };
                    generic_down.push(down.clone());
                    by_code.insert(
                        key_name,
                        KeySamples {
                            down: vec![down],
                            up: up.into_iter().collect(),
                        },
                    );
                }
            }
        }

        if generic_down.is_empty() && by_code.values().all(|k| k.down.is_empty()) {
            return Err("sound pack produced zero playable samples".to_string());
        }

        Ok(Self {
            title,
            by_code,
            generic_down,
            generic_up,
        })
    }

    /// Selects a [`StaticSoundData`] sample for the given physical key and press/release action.
    #[must_use]
    pub fn pick(
        &self,
        key: PhysicalKey,
        action: KeyAction,
        rng_idx: usize,
    ) -> Option<StaticSoundData> {
        let pressed = action == KeyAction::Down;
        let pick_from = |list: &[StaticSoundData], offset: usize| -> Option<StaticSoundData> {
            (!list.is_empty()).then(|| list[(offset + rng_idx) % list.len()].clone())
        };

        let entry = key
            .v2_key_name()
            .and_then(|name| self.by_code.get(name))
            .or_else(|| {
                key.v1_scancode()
                    .and_then(|sc| self.by_code.get(&sc.to_string()))
            });

        if let Some(samples) = entry {
            let list = if pressed { &samples.down } else { &samples.up };
            if let Some(found) = pick_from(list, 0) {
                return Some(found);
            }
        }

        let offset = key.variant_seed();
        if pressed {
            pick_from(&self.generic_down, offset)
        } else {
            pick_from(&self.generic_up, offset)
        }
    }
}

impl SoundSource for MechvibesPack {
    fn name(&self) -> &str {
        &self.title
    }

    fn resolve_voice(
        &self,
        key: PhysicalKey,
        action: KeyAction,
        variant_index: usize,
    ) -> Option<SynthesizedVoice> {
        let sample = self.pick(key, action, variant_index)?;
        let (start, end) = sample
            .slice
            .unwrap_or((0, sample.frames.len()))
            .min((sample.frames.len(), sample.frames.len()));
        let slice = sample.frames.get(start..end)?;
        let samples = slice
            .iter()
            .map(|frame| (frame.left + frame.right) * 0.5)
            .collect();
        Some(SynthesizedVoice {
            sample_rate: sample.sample_rate,
            samples,
        })
    }
}

/// Validates that `dir` contains a valid Mechvibes V1/V2 `config.json` and existing audio paths.
///
/// # Errors
///
/// Returns a descriptive error string if the directory, `config.json`, or audio files are invalid.
pub fn validate_pack_dir(dir: &Path) -> Result<(), String> {
    parse_pack_manifest(dir).map(|_| ())
}

/// Resolves the directory containing bundled open-licensed CC BY 4.0 sound packs.
#[must_use]
pub fn resolve_bundled_packs_dir() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        let bundle_packs = exe_dir.join("../Resources/packs");
        if bundle_packs.is_dir() {
            return Some(bundle_packs);
        }
        for ancestor in exe_dir.ancestors() {
            let candidate = ancestor.join("assets").join("packs");
            if candidate.is_dir() {
                return Some(candidate);
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        let candidate = cwd.join("assets").join("packs");
        if candidate.is_dir() {
            return Some(candidate);
        }
    }
    let manifest_packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    if manifest_packs.is_dir() {
        return Some(manifest_packs);
    }
    None
}

/// Scans `bundled_root` for bundled open-licensed sound packs in curated order.
#[must_use]
pub fn scan_bundled_packs(bundled_root: &Path) -> Vec<InstalledPack> {
    const CURATED: &[(&str, &str)] = &[
        ("eg-oreo", "Everglide Oreo"),
        ("eg-crystal-purple", "Everglide Crystal Purple"),
        ("topre-purple-hybrid-pbt", "Topre Purple Hybrid PBT"),
        ("cherrymx-brown-pbt", "Cherry MX Brown PBT"),
        ("cherrymx-blue-pbt", "Cherry MX Blue PBT"),
    ];

    let mut discovered = scan_installed_packs(bundled_root);
    let mut ordered = Vec::with_capacity(discovered.len());
    for &(id, display_name) in CURATED {
        if let Some(pos) = discovered.iter().position(|p| p.id == id) {
            let mut pack = discovered.swap_remove(pos);
            pack.name = display_name.to_string();
            pack.author = Some("Mechvibes (CC BY 4.0)".to_string());
            ordered.push(pack);
        }
    }
    discovered.sort_by_key(|a| a.name.to_lowercase());
    ordered.extend(discovered);
    ordered
}

/// Scans `sounds_root` for valid locally installed Mechvibes sound packs.
#[must_use]
pub fn scan_installed_packs(sounds_root: &Path) -> Vec<InstalledPack> {
    let Ok(entries) = fs::read_dir(sounds_root) else {
        return Vec::new();
    };
    let mut packs = Vec::new();
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let Some(id) = dir
            .file_name()
            .and_then(|s| s.to_str())
            .filter(|id| is_safe_pack_id(id))
            .map(str::to_owned)
        else {
            continue;
        };
        if validate_pack_dir(&dir).is_err() {
            continue;
        }
        let (name, author) = read_pack_metadata(&dir);
        let size_bytes = dir_size_bytes(&dir);
        packs.push(InstalledPack {
            name: name.unwrap_or_else(|| id.clone()),
            author,
            id,
            dir,
            size_bytes,
        });
    }
    packs.sort_by_key(|a| a.name.to_lowercase());
    packs
}

/// Scans recent top-level entries in `downloads_dir` for valid Mechvibes `.zip` packs or folders.
#[must_use]
pub fn scan_downloads_for_packs(downloads_dir: &Path) -> Vec<DownloadPackCandidate> {
    let Ok(entries) = fs::read_dir(downloads_dir) else {
        return Vec::new();
    };
    let mut recent: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        let is_candidate = if meta.is_dir() {
            true
        } else {
            meta.is_file()
                && meta.len() <= MAX_ZIP_TOTAL_BYTES as u64
                && path
                    .extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("zip"))
        };
        if is_candidate {
            let modified = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
            recent.push((modified, path));
        }
    }

    recent.sort_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    let mut found = Vec::new();
    for (_, path) in recent.into_iter().take(MAX_DOWNLOAD_SCAN_ENTRIES) {
        if let Some(candidate) = inspect_download_candidate(&path) {
            found.push(candidate);
            if found.len() >= MAX_DOWNLOAD_CANDIDATES {
                break;
            }
        }
    }
    found
}

fn inspect_download_candidate(path: &Path) -> Option<DownloadPackCandidate> {
    if path.is_dir() {
        let cfg = path.join("config.json");
        let meta = fs::metadata(&cfg).ok()?;
        if !meta.is_file() || meta.len() > MAX_MANIFEST_BYTES as u64 {
            return None;
        }
        let raw = fs::read(&cfg).ok()?;
        let (name, author) = parse_mechvibes_manifest_summary(&raw)?;
        let fallback = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("Mechvibes Pack")
            .to_string();
        return Some(DownloadPackCandidate {
            path: path.to_path_buf(),
            display_name: name.unwrap_or(fallback),
            author,
            is_zip: false,
        });
    }

    let bytes = fs::read(path).ok()?;
    let archive = Archive::open(&bytes).ok()?;
    for i in 0..archive.entry_count() {
        let Some(raw_name) = archive.entry_name(i) else {
            continue;
        };
        if raw_name.ends_with('/') {
            continue;
        }
        let Ok(rel) = clean_zip_rel_path(raw_name) else {
            continue;
        };
        if is_ignored_zip_path(&rel) {
            continue;
        }
        let is_manifest = match rel.as_slice() {
            [file] => file.eq_ignore_ascii_case("config.json"),
            [_, file] => file.eq_ignore_ascii_case("config.json"),
            _ => false,
        };
        if !is_manifest {
            continue;
        }
        let data = archive.read_at_limit(i, MAX_MANIFEST_BYTES)?.ok()?;
        let (name, author) = parse_mechvibes_manifest_summary(&data)?;
        let fallback = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Mechvibes Pack")
            .to_string();
        return Some(DownloadPackCandidate {
            path: path.to_path_buf(),
            display_name: name.unwrap_or(fallback),
            author,
            is_zip: true,
        });
    }
    None
}

fn parse_mechvibes_manifest_summary(raw: &[u8]) -> Option<(Option<String>, Option<String>)> {
    let val: Value = serde_json::from_slice(raw).ok()?;
    let obj = val.as_object()?;
    if !obj.contains_key("definitions") && !obj.contains_key("defines") {
        return None;
    }
    let name = obj
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let author = obj
        .get("author")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    Some((name, author))
}

/// Imports a local Mechvibes directory or `.zip` archive into `sounds_root`, returning the new ID.
///
/// # Errors
///
/// Returns an error if the source does not exist, fails archive safety/size checks, has invalid
/// `config.json` / missing audio files, or fails to copy atomically into `sounds_root`.
pub fn import_sound_pack(src: &Path, sounds_root: &Path) -> Result<String, String> {
    fs::create_dir_all(sounds_root).map_err(|e| e.to_string())?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let staging = sounds_root.join(format!(".tmp-import-{}-{stamp}", std::process::id()));
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|e| e.to_string())?;

    let result = (|| -> Result<String, String> {
        let fallback_name = src
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("custom-pack");

        if src.is_dir() {
            validate_pack_dir(src)?;
            copy_dir_all(src, &staging)?;
        } else if src.is_file() {
            let meta = fs::metadata(src).map_err(|e| e.to_string())?;
            if meta.len() > MAX_ZIP_TOTAL_BYTES as u64 {
                return Err("sound pack archive exceeds 64 MiB limit".to_string());
            }
            let bytes = fs::read(src).map_err(|e| e.to_string())?;
            extract_zip_pack(&bytes, &staging)?;
        } else {
            return Err("selected sound pack path does not exist".to_string());
        }

        validate_pack_dir(&staging)?;
        let (title, _) = read_pack_metadata(&staging);
        let base_slug = sanitize_slug(title.as_deref().unwrap_or(fallback_name));
        let final_id = unique_pack_id(sounds_root, &base_slug);
        let dest = sounds_root.join(&final_id);
        fs::rename(&staging, &dest).map_err(|e| e.to_string())?;
        Ok(final_id)
    })();

    if result.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    result
}

/// Deletes an installed custom sound pack directory from `sounds_root`.
///
/// # Errors
///
/// Returns an error if `id` is unsafe/reserved or removal fails.
pub fn remove_installed_pack(id: &str, sounds_root: &Path) -> Result<(), String> {
    if !is_safe_pack_id(id) {
        return Err("invalid sound pack identifier".to_string());
    }
    let dir = sounds_root.join(id);
    if dir.exists() {
        fs::remove_dir_all(&dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn parse_pack_manifest(dir: &Path) -> Result<PackSpec, String> {
    if !dir.is_dir() {
        return Err("sound pack folder does not exist".to_string());
    }
    let config_path = dir.join("config.json");
    let text =
        fs::read_to_string(&config_path).map_err(|e| format!("failed to read config.json: {e}"))?;
    let root: Value =
        serde_json::from_str(&text).map_err(|e| format!("invalid config.json: {e}"))?;

    if root.get("config_version").and_then(Value::as_str) == Some("2") {
        let method = root
            .get("definition_method")
            .and_then(Value::as_str)
            .ok_or_else(|| "missing definition_method in V2 config.json".to_string())?;
        let defs_obj = root
            .get("definitions")
            .and_then(Value::as_object)
            .ok_or_else(|| "missing definitions object in V2 config.json".to_string())?;

        return match method {
            "single" => {
                let audio_rel = root
                    .get("audio_file")
                    .and_then(Value::as_str)
                    .ok_or_else(|| "missing audio_file in V2 single config.json".to_string())?;
                let audio = resolve_safe_rel_path(dir, audio_rel)?;
                if !audio.is_file() {
                    return Err(format!("missing audio file: {}", audio.display()));
                }
                let defines = parse_v2_single_timings(defs_obj)?;
                Ok(PackSpec::V2Single { audio, defines })
            }
            "multi" => {
                let mut defines = BTreeMap::new();
                for (key, val) in defs_obj {
                    let mut files = Vec::new();
                    if let Some(arr) = val.get("audio_files").and_then(Value::as_array) {
                        for rel in arr.iter().filter_map(Value::as_str) {
                            let path = resolve_safe_rel_path(dir, rel)?;
                            if path.is_file() {
                                files.push(path);
                            }
                        }
                    } else if let Some(single) = val.get("audio_file").and_then(Value::as_str) {
                        let path = resolve_safe_rel_path(dir, single)?;
                        if path.is_file() {
                            files.push(path);
                        }
                    } else if let Some(single) = val.as_str() {
                        let path = resolve_safe_rel_path(dir, single)?;
                        if path.is_file() {
                            files.push(path);
                        }
                    }
                    if !files.is_empty() {
                        defines.insert(key.clone(), files);
                    }
                }
                if defines.is_empty() {
                    return Err("no valid audio files in V2 multi config.json".to_string());
                }
                Ok(PackSpec::V2Multi { defines })
            }
            other => Err(format!("unsupported definition_method: {other}")),
        };
    }

    let kind = root
        .get("key_define_type")
        .and_then(Value::as_str)
        .unwrap_or("single");
    let defs_obj = root
        .get("defines")
        .and_then(Value::as_object)
        .ok_or_else(|| "missing defines object in config.json".to_string())?;

    match kind {
        "single" => {
            let sound_rel = root
                .get("sound")
                .and_then(Value::as_str)
                .ok_or_else(|| "missing sound file in V1 single config.json".to_string())?;
            let audio = resolve_safe_rel_path(dir, sound_rel)?;
            if !audio.is_file() {
                return Err(format!("missing sound file: {}", audio.display()));
            }
            let mut defines = BTreeMap::new();
            for (key, val) in defs_obj {
                if let Some((start, dur)) = parse_timing_pair(val) {
                    defines.insert(key.clone(), (start, dur));
                }
            }
            if defines.is_empty() {
                return Err("no valid key slices in V1 config.json".to_string());
            }
            Ok(PackSpec::V1Single { audio, defines })
        }
        "multi" => {
            let mut generic_down = Vec::new();
            if let Some(pattern) = root.get("sound").and_then(Value::as_str) {
                for rel in expand_brace_pattern(pattern) {
                    let path = resolve_safe_rel_path(dir, &rel)?;
                    if path.is_file() {
                        generic_down.push(path);
                    }
                }
            }
            let mut generic_up = Vec::new();
            if let Some(pattern) = root.get("soundup").and_then(Value::as_str) {
                for rel in expand_brace_pattern(pattern) {
                    let path = resolve_safe_rel_path(dir, &rel)?;
                    if path.is_file() {
                        generic_up.push(path);
                    }
                }
            }
            let mut defines_down = BTreeMap::new();
            let mut defines_up = BTreeMap::new();
            for (key, val) in defs_obj {
                if let Some(rel) = val.as_str().filter(|s| !s.trim().is_empty()) {
                    let path = resolve_safe_rel_path(dir, rel)?;
                    if path.is_file() {
                        if let Some(base_key) = key.strip_suffix("-up") {
                            defines_up.insert(base_key.to_string(), path);
                        } else {
                            defines_down.insert(key.clone(), path);
                        }
                    }
                }
            }
            if generic_down.is_empty() && defines_down.is_empty() {
                return Err("no valid key audio files in V1 multi config.json".to_string());
            }
            Ok(PackSpec::V1Multi {
                generic_down,
                generic_up,
                defines_down,
                defines_up,
            })
        }
        other => Err(format!("unsupported key_define_type: {other}")),
    }
}

fn parse_v2_single_timings(
    defs_obj: &serde_json::Map<String, Value>,
) -> Result<BTreeMap<String, Vec<(f64, f64)>>, String> {
    let mut defines = BTreeMap::new();
    for (key, val) in defs_obj {
        if let Some(timings) = val.get("timing").and_then(Value::as_array) {
            let mut parsed = Vec::new();
            for item in timings {
                if let Some((start, end)) = parse_timing_pair(item) {
                    parsed.push((start, end));
                }
            }
            if !parsed.is_empty() {
                defines.insert(key.clone(), parsed);
            }
        }
    }
    if defines.is_empty() {
        return Err("no valid key timings in V2 config.json".to_string());
    }
    Ok(defines)
}

fn expand_brace_pattern(pattern: &str) -> Vec<String> {
    let Some(open) = pattern.find('{') else {
        return vec![pattern.to_string()];
    };
    let Some(rel_close) = pattern[open + 1..].find('}') else {
        return vec![pattern.to_string()];
    };
    let close = open + 1 + rel_close;
    let inner = &pattern[open + 1..close];
    let Some((start_s, end_s)) = inner.split_once('-') else {
        return vec![pattern.to_string()];
    };
    let (Ok(start), Ok(end)) = (start_s.parse::<usize>(), end_s.parse::<usize>()) else {
        return vec![pattern.to_string()];
    };
    if end < start || end - start > 32 {
        return vec![pattern.to_string()];
    }
    let prefix = &pattern[..open];
    let suffix = &pattern[close + 1..];
    (start..=end)
        .map(|i| format!("{prefix}{i}{suffix}"))
        .collect()
}

fn parse_timing_pair(value: &Value) -> Option<(f64, f64)> {
    let arr = value.as_array()?;
    if arr.len() < 2 {
        return None;
    }
    let a = arr[0].as_f64()?;
    let b = arr[1].as_f64()?;
    (a.is_finite() && b.is_finite() && a >= 0.0 && b > 0.0).then_some((a, b))
}

fn resolve_safe_rel_path(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let path = Path::new(rel);
    if path.is_absolute() || rel.contains('\\') {
        return Err(format!("unsafe audio path in config.json: {rel}"));
    }
    let mut joined = root.to_path_buf();
    for comp in path.components() {
        match comp {
            Component::Normal(seg) => joined.push(seg),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(format!("unsafe relative audio path in config.json: {rel}"));
            }
        }
    }
    Ok(joined)
}

fn load_cached(
    cache: &mut HashMap<PathBuf, StaticSoundData>,
    path: &Path,
) -> Result<StaticSoundData, String> {
    if let Some(existing) = cache.get(path) {
        return Ok(existing.clone());
    }
    let decoded = StaticSoundData::from_file(path)
        .map_err(|e| format!("failed to decode {}: {e}", path.display()))?;
    cache.insert(path.to_path_buf(), decoded.clone());
    Ok(decoded)
}

fn safe_slice_range(base: &StaticSoundData, start_ms: f64, end_ms: f64) -> Option<StaticSoundData> {
    if !start_ms.is_finite() || !end_ms.is_finite() || start_ms < 0.0 || end_ms <= start_ms {
        return None;
    }
    let len = base.frames.len();
    if len == 0 || base.sample_rate == 0 {
        return None;
    }
    let start_frame = ((start_ms * 0.001 * f64::from(base.sample_rate)).round() as usize).min(len);
    let end_frame = ((end_ms * 0.001 * f64::from(base.sample_rate)).round() as usize).min(len);
    if end_frame <= start_frame {
        return None;
    }
    let mut sliced = base.clone();
    sliced.slice = Some((start_frame, end_frame));
    Some(sliced)
}

fn read_pack_metadata(dir: &Path) -> (Option<String>, Option<String>) {
    let Ok(raw) = fs::read_to_string(dir.join("config.json")) else {
        return (None, None);
    };
    let Ok(val) = serde_json::from_str::<Value>(&raw) else {
        return (None, None);
    };
    let name = val
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let author = val
        .get("author")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    (name, author)
}

fn extract_zip_pack(bytes: &[u8], dest: &Path) -> Result<(), String> {
    let archive =
        Archive::open(bytes).map_err(|_| "invalid or unsupported zip archive".to_string())?;
    let mut entries = Vec::new();
    for i in 0..archive.entry_count() {
        let Some(raw_name) = archive.entry_name(i) else {
            continue;
        };
        if raw_name.ends_with('/') {
            continue;
        }
        let rel = clean_zip_rel_path(raw_name)?;
        if is_ignored_zip_path(&rel) {
            continue;
        }
        entries.push((i, rel));
    }
    if entries.is_empty() {
        return Err("zip archive contains no files".to_string());
    }

    let has_root_config = entries
        .iter()
        .any(|(_, rel)| rel.len() == 1 && rel[0].eq_ignore_ascii_case("config.json"));
    let strip_prefix = if !has_root_config {
        let first_top = entries.first().and_then(|(_, rel)| rel.first()).cloned();
        if let Some(top) = first_top
            && entries
                .iter()
                .all(|(_, rel)| rel.len() >= 2 && rel[0] == top)
        {
            Some(top)
        } else {
            None
        }
    } else {
        None
    };

    let mut total_written = 0_usize;
    for (idx, rel) in entries {
        let parts = if strip_prefix.is_some() {
            &rel[1..]
        } else {
            &rel[..]
        };
        if parts.is_empty() {
            continue;
        }
        let data = archive
            .read_at_limit(idx, MAX_ZIP_FILE_BYTES)
            .ok_or_else(|| "missing zip entry".to_string())?
            .map_err(|_| "failed to decompress zip entry".to_string())?;
        total_written = total_written.saturating_add(data.len());
        if total_written > MAX_ZIP_TOTAL_BYTES {
            return Err("extracted sound pack exceeds 64 MiB limit".to_string());
        }
        let mut out_path = dest.to_path_buf();
        for seg in parts {
            out_path.push(seg);
        }
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        fs::write(&out_path, &data).map_err(|e| e.to_string())?;
    }

    Ok(())
}

fn clean_zip_rel_path(raw: &str) -> Result<Vec<String>, String> {
    if raw.starts_with('/') || raw.contains('\\') || raw.chars().any(char::is_control) {
        return Err(format!("unsafe path in zip archive: {raw}"));
    }
    if raw.len() >= 2 && raw.as_bytes()[1] == b':' {
        return Err(format!("unsafe drive path in zip archive: {raw}"));
    }
    let mut parts = Vec::new();
    for seg in raw.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return Err(format!("path traversal in zip archive: {raw}"));
        }
        parts.push(seg.to_string());
    }
    if parts.is_empty() {
        return Err("empty entry path in zip archive".to_string());
    }
    Ok(parts)
}

fn is_ignored_zip_path(parts: &[String]) -> bool {
    parts
        .first()
        .is_some_and(|p| p == "__MACOSX" || p.starts_with('.'))
        || parts.last().is_some_and(|p| p == ".DS_Store")
}

fn copy_dir_all(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    let entries = fs::read_dir(src).map_err(|e| e.to_string())?;
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name() else {
            continue;
        };
        if name.to_string_lossy().starts_with('.') {
            continue;
        }
        let target = dst.join(name);
        if path.is_dir() {
            copy_dir_all(&path, &target)?;
        } else if path.is_file() {
            fs::copy(&path, &target).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn dir_size_bytes(dir: &Path) -> u64 {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| {
            let path = entry.path();
            if path.is_dir() {
                dir_size_bytes(&path)
            } else {
                fs::metadata(&path).map_or(0, |m| m.len())
            }
        })
        .sum()
}

fn is_safe_pack_id(id: &str) -> bool {
    !id.is_empty()
        && !id.starts_with('.')
        && !id.contains('/')
        && !id.contains('\\')
        && id != ".."
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn sanitize_slug(raw: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for c in raw.chars() {
        let lower = c.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            slug.push(lower);
            last_dash = false;
        } else if !last_dash && !slug.is_empty() {
            slug.push('-');
            last_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "custom-pack".to_string()
    } else {
        slug
    }
}

fn unique_pack_id(root: &Path, base: &str) -> String {
    if !root.join(base).exists() {
        return base.to_string();
    }
    for n in 2..=999 {
        let candidate = format!("{base}-{n}");
        if !root.join(&candidate).exists() {
            return candidate;
        }
    }
    format!("{base}-{}", std::process::id())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zip::build_test_zip;

    fn minimal_pcm_wav(sample_rate: u32, num_samples: usize) -> Vec<u8> {
        let data_bytes = (num_samples * 2) as u32;
        let riff_size = 36 + data_bytes;
        let mut out = Vec::with_capacity(44 + data_bytes as usize);
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&riff_size.to_le_bytes());
        out.extend_from_slice(b"WAVE");
        out.extend_from_slice(b"fmt ");
        out.extend_from_slice(&16_u32.to_le_bytes()); // PCM chunk size
        out.extend_from_slice(&1_u16.to_le_bytes()); // PCM format
        out.extend_from_slice(&1_u16.to_le_bytes()); // mono
        out.extend_from_slice(&sample_rate.to_le_bytes());
        out.extend_from_slice(&(sample_rate * 2).to_le_bytes()); // byte rate
        out.extend_from_slice(&2_u16.to_le_bytes()); // block align
        out.extend_from_slice(&16_u16.to_le_bytes()); // bits per sample
        out.extend_from_slice(b"data");
        out.extend_from_slice(&data_bytes.to_le_bytes());
        for i in 0..num_samples {
            let val = (((i as f32) * 0.15).sin() * 12000.0) as i16;
            out.extend_from_slice(&val.to_le_bytes());
        }
        out
    }

    #[test]
    fn v1_and_v2_manifests_decode_and_pick_samples() {
        let base = std::env::temp_dir().join(format!("tact-mv-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let wav = minimal_pcm_wav(44_100, 17_640); // 400 ms WAV

        // V1 single
        let v1_single = base.join("v1-single");
        fs::create_dir_all(&v1_single).unwrap();
        fs::write(v1_single.join("sound.wav"), &wav).unwrap();
        fs::write(
            v1_single.join("config.json"),
            r#"{"name":"V1 Single","key_define_type":"single","sound":"sound.wav","defines":{"30":[0,80],"57":[100,120]}}"#,
        )
        .unwrap();
        let pack = MechvibesPack::load(&v1_single).expect("v1 single should load");
        assert!(pack.pick(PhysicalKey::KeyA, KeyAction::Down, 0).is_some());
        assert!(pack.pick(PhysicalKey::Space, KeyAction::Down, 0).is_some());

        // V1 multi with brace expansion & -up key
        let v1_multi = base.join("v1-multi");
        fs::create_dir_all(v1_multi.join("release")).unwrap();
        fs::write(v1_multi.join("GENERIC_R0.wav"), &wav).unwrap();
        fs::write(v1_multi.join("GENERIC_R1.wav"), &wav).unwrap();
        fs::write(v1_multi.join("SPACE.wav"), &wav).unwrap();
        fs::write(v1_multi.join("release/GENERIC.wav"), &wav).unwrap();
        fs::write(v1_multi.join("release/SPACE.wav"), &wav).unwrap();
        fs::write(
            v1_multi.join("config.json"),
            r#"{"name":"V1 Multi","key_define_type":"multi","sound":"GENERIC_R{0-1}.wav","soundup":"release/GENERIC.wav","defines":{"57":"SPACE.wav","57-up":"release/SPACE.wav"}}"#,
        )
        .unwrap();
        let pack = MechvibesPack::load(&v1_multi).expect("v1 multi should load");
        assert!(pack.pick(PhysicalKey::Space, KeyAction::Down, 0).is_some());
        assert!(pack.pick(PhysicalKey::Space, KeyAction::Up, 0).is_some());
        assert!(pack.pick(PhysicalKey::KeyK, KeyAction::Down, 1).is_some());

        // V2 single
        let v2_single = base.join("v2-single");
        fs::create_dir_all(&v2_single).unwrap();
        fs::write(v2_single.join("pack.wav"), &wav).unwrap();
        fs::write(
            v2_single.join("config.json"),
            r#"{"name":"V2 Single","config_version":"2","definition_method":"single","audio_file":"pack.wav","definitions":{"KeyA":{"timing":[[0,80],[80,140]]}}}"#,
        )
        .unwrap();
        let pack = MechvibesPack::load(&v2_single).expect("v2 single should load");
        assert!(pack.pick(PhysicalKey::KeyA, KeyAction::Down, 0).is_some());
        assert!(pack.pick(PhysicalKey::KeyA, KeyAction::Up, 0).is_some());

        // V2 multi
        let v2_multi = base.join("v2-multi");
        fs::create_dir_all(&v2_multi).unwrap();
        fs::write(v2_multi.join("a_down.wav"), &wav).unwrap();
        fs::write(v2_multi.join("a_up.wav"), &wav).unwrap();
        fs::write(
            v2_multi.join("config.json"),
            r#"{"name":"V2 Multi","config_version":"2","definition_method":"multi","definitions":{"KeyA":{"audio_files":["a_down.wav","a_up.wav"]}}}"#,
        )
        .unwrap();
        let pack = MechvibesPack::load(&v2_multi).expect("v2 multi should load");
        assert!(pack.pick(PhysicalKey::KeyA, KeyAction::Down, 0).is_some());
        assert!(pack.pick(PhysicalKey::KeyA, KeyAction::Up, 0).is_some());

        // Missing audio file must fail
        let missing = base.join("missing");
        fs::create_dir_all(&missing).unwrap();
        fs::write(
            missing.join("config.json"),
            r#"{"key_define_type":"single","sound":"absent.wav","defines":{"30":[0,80]}}"#,
        )
        .unwrap();
        assert!(validate_pack_dir(&missing).is_err());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn zip_importer_handles_deflate_wrapper_dir_and_blocks_traversal() {
        let base = std::env::temp_dir().join(format!("tact-zip-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let sounds_root = base.join("sounds");
        fs::create_dir_all(&sounds_root).unwrap();

        let wav = minimal_pcm_wav(44_100, 4410);
        let manifest = br#"{"name":"Custom Blue","author":"Tester","config_version":"2","definition_method":"single","audio_file":"sound.wav","definitions":{"KeyA":{"timing":[[0,80]]}}}"#;

        let good_zip = base.join("custom-blue.zip");
        let bytes = build_test_zip(
            &[
                ("nested-dir/config.json", manifest),
                ("nested-dir/sound.wav", &wav),
                ("__MACOSX/._config.json", b"junk"),
            ],
            true,
        );
        fs::write(&good_zip, bytes).unwrap();

        let id = import_sound_pack(&good_zip, &sounds_root).expect("zip import should succeed");
        assert_eq!(id, "custom-blue");

        let scanned = scan_installed_packs(&sounds_root);
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].id, "custom-blue");
        assert_eq!(scanned[0].name, "Custom Blue");
        assert_eq!(scanned[0].author.as_deref(), Some("Tester"));

        let loaded = MechvibesPack::load(&scanned[0].dir).expect("imported pack should load");
        assert!(loaded.pick(PhysicalKey::KeyA, KeyAction::Down, 0).is_some());

        // Traversal attempt must be rejected.
        let evil_zip = base.join("evil.zip");
        let evil_bytes = build_test_zip(
            &[
                ("../escape.txt", b"bad"),
                ("config.json", manifest),
                ("sound.wav", &wav),
            ],
            false,
        );
        fs::write(&evil_zip, evil_bytes).unwrap();
        assert!(import_sound_pack(&evil_zip, &sounds_root).is_err());

        // Removal works cleanly.
        remove_installed_pack(&id, &sounds_root).expect("remove succeeds");
        assert!(scan_installed_packs(&sounds_root).is_empty());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn downloads_scanner_detects_valid_zip_and_folder_and_skips_unrelated_zip() {
        let base = std::env::temp_dir().join(format!("tact-dl-scan-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();

        let wav = minimal_pcm_wav(44_100, 1024);
        let manifest = br#"{"name":"K99 Pack","author":"Tester","config_version":"2","definition_method":"single","audio_file":"sound.wav","definitions":{"KeyA":{"timing":[[0,50]]}}}"#;

        let valid_zip = base.join("k99.zip");
        fs::write(
            &valid_zip,
            build_test_zip(
                &[("k99/config.json", manifest), ("k99/sound.wav", &wav)],
                true,
            ),
        )
        .unwrap();

        let valid_dir = base.join("creamy-folder");
        fs::create_dir_all(&valid_dir).unwrap();
        fs::write(
            valid_dir.join("config.json"),
            br#"{"name":"Creamy Pack","key_define_type":"single","sound":"sound.wav","defines":{"30":[0,50]}}"#,
        )
        .unwrap();

        let unrelated_zip = base.join("unrelated.zip");
        fs::write(
            &unrelated_zip,
            build_test_zip(&[("readme.txt", b"hello")], false),
        )
        .unwrap();

        let results = scan_downloads_for_packs(&base);
        assert_eq!(results.len(), 2);
        assert!(results.iter().any(|c| c.display_name == "K99 Pack"
            && c.is_zip
            && c.author.as_deref() == Some("Tester")));
        assert!(
            results
                .iter()
                .any(|c| c.display_name == "Creamy Pack" && !c.is_zip)
        );
        assert!(
            !results
                .iter()
                .any(|c| c.path.file_name().and_then(|n| n.to_str()) == Some("unrelated.zip"))
        );

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn bundled_cc_by_packs_load_and_play_key_down_and_up() {
        let bundled_dir =
            resolve_bundled_packs_dir().expect("assets/packs directory should exist in repo");
        let packs = scan_bundled_packs(&bundled_dir);
        assert_eq!(packs.len(), 5, "expected 5 bundled CC BY 4.0 sound packs");

        for info in packs {
            let pack = MechvibesPack::load(&info.dir)
                .unwrap_or_else(|e| panic!("failed to load bundled pack {}: {e}", info.id));
            assert!(
                pack.pick(PhysicalKey::KeyA, KeyAction::Down, 0).is_some(),
                "{} should have KeyA down",
                info.id
            );
            assert!(
                pack.pick(PhysicalKey::KeyA, KeyAction::Up, 0).is_some(),
                "{} should have KeyA up",
                info.id
            );
            assert!(
                pack.pick(PhysicalKey::Space, KeyAction::Down, 0).is_some(),
                "{} should have Space down",
                info.id
            );
        }
    }
}
