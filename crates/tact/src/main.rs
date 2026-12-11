#![deny(unsafe_code)]
//! Tact binary entry point.

use std::env;
use std::path::Path;
use std::process::ExitCode;
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use cpui_desktop::{Acquired, SingleInstance};
use tact_audio::{
    AudioEngine, import_sound_pack, resolve_bundled_packs_dir, scan_bundled_packs,
    scan_installed_packs,
};
use tact_core::{
    ConfigStore, DEFAULT_BUNDLED_PACK_ID, EventDispatcher, ListenerEvent, PermissionState,
    SoundSelection,
};
use tact_platform::{
    AudioDeviceChangeGuard, PlatformKeyListener, check_input_permission, input_permission_details,
};

const APP_ID: &str = "io.tact.app";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        return run_gui(true);
    }

    match args[0].as_str() {
        "--help" | "-h" => {
            print_help();
            ExitCode::SUCCESS
        }
        "--panel" => run_gui(true),
        "--background" => run_gui(false),
        "--preview" => {
            let target = args
                .get(1)
                .map(String::as_str)
                .unwrap_or(DEFAULT_BUNDLED_PACK_ID);
            run_preview(target)
        }
        "--import" => {
            let Some(path) = args.get(1) else {
                eprintln!("Usage: tact --import <folder-or-zip-path>");
                return ExitCode::FAILURE;
            };
            run_import(Path::new(path))
        }
        "--headless" => run_headless(),
        "--diagnose" => run_diagnose(),
        other => {
            eprintln!("Unrecognized argument: {other}");
            print_help();
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    let bundled_ids = resolve_bundled_packs_dir()
        .map(|d| {
            scan_bundled_packs(&d)
                .into_iter()
                .map(|p| p.id)
                .collect::<Vec<_>>()
                .join("|")
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_BUNDLED_PACK_ID.to_string());

    println!(
        "Tact — Native mechanical keyboard typing sound utility\n\n\
         USAGE:\n  \
           tact                       Launch Tact and open the control panel window\n  \
           tact --background          Launch silently in the macOS menu bar\n  \
           tact --panel               Open or focus the control panel window\n  \
           tact --headless            Run global CGEventTap audio listener in terminal\n  \
           tact --diagnose            Print macOS input permission, Secure Input, and config state\n  \
           tact --preview <target>    Audition bundled pack ({bundled_ids}) or pack:<id>\n  \
           tact --import <path>       Import a local Mechvibes folder or .zip archive\n  \
           tact --help                Show this help message"
    );
}

fn run_gui(open_panel_on_start: bool) -> ExitCode {
    let Ok(store) = ConfigStore::default_location() else {
        eprintln!("Failed to locate application config directory.");
        return ExitCode::FAILURE;
    };

    let instance = match SingleInstance::acquire(APP_ID) {
        Ok(Acquired::Held(instance)) => instance,
        Ok(Acquired::Forwarded) => return ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Single-instance check failed: {err}");
            return ExitCode::FAILURE;
        }
    };

    if let Err(err) = tact_ui::run_app(store, instance, open_panel_on_start) {
        eprintln!("Tact UI failed: {err}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

fn run_headless() -> ExitCode {
    let store = ConfigStore::default_location().ok();
    let config = store
        .as_ref()
        .and_then(|s| s.load().ok())
        .unwrap_or_default();
    let bundled_dir = resolve_bundled_packs_dir();
    let sounds_dir = store.as_ref().map(ConfigStore::sounds_dir);

    let perm = check_input_permission();
    println!("Input permission status: {perm:?}");
    if perm != PermissionState::Granted {
        println!(
            "Note: Accessibility / Input Monitoring permission is not granted yet. Waiting for authorization..."
        );
    }

    let engine = Arc::new(AudioEngine::start(
        bundled_dir,
        sounds_dir,
        config.active_sound.clone(),
    ));
    let device_engine = Arc::clone(&engine);
    let _device_guard = AudioDeviceChangeGuard::install(move || {
        device_engine.reset_output_device();
    });
    let mut dispatcher =
        EventDispatcher::new(config.enabled, config.spatial_panning, config.volume);
    dispatcher.set_release_volume(config.release_volume);
    dispatcher.set_pan_width(config.pan_width);
    dispatcher.set_dynamic_softening(config.dynamic_softening);

    let (tx, rx) = mpsc::channel();
    let _listener = PlatformKeyListener::start(tx);
    println!("Tact headless listener active. Type anywhere to test; press Ctrl+C to exit.");

    for event in rx {
        match event {
            ListenerEvent::Key(key_ev) => {
                if let Some(trigger) = dispatcher.handle_event(key_ev, Instant::now()) {
                    engine.play(trigger);
                }
            }
            ListenerEvent::ResetPressed => dispatcher.reset_pressed(),
            ListenerEvent::PermissionChanged(new_perm) => {
                println!("Permission state updated: {new_perm:?}");
            }
        }
    }

    ExitCode::SUCCESS
}

fn run_diagnose() -> ExitCode {
    let details = input_permission_details();
    let effective = check_input_permission();
    let bundled_dir = resolve_bundled_packs_dir();
    let bundled_count = bundled_dir
        .as_deref()
        .map_or(0, |d| scan_bundled_packs(d).len());
    let config = ConfigStore::default_location()
        .ok()
        .and_then(|s| s.load().ok())
        .unwrap_or_default();

    println!(
        "Accessibility (AXIsProcessTrusted): {}",
        details.accessibility
    );
    println!(
        "Input Monitoring (CGPreflightListenEventAccess): {}",
        details.input_monitoring
    );
    println!("Effective permission: {effective:?}");
    println!("Secure Input active: {}", details.secure_input);
    println!(
        "Bundled CC BY 4.0 packs: {bundled_count} ({})",
        bundled_dir.map_or_else(|| "not found".to_string(), |p| p.display().to_string())
    );
    println!(
        "Config: enabled={}, volume={:.0}%, spatial_panning={}, language={:?}, active_sound={:?}",
        config.enabled,
        config.volume * 100.0,
        config.spatial_panning,
        config.language,
        config.active_sound
    );
    ExitCode::SUCCESS
}

fn run_preview(target: &str) -> ExitCode {
    let store = ConfigStore::default_location().ok();
    let config = store
        .as_ref()
        .and_then(|s| s.load().ok())
        .unwrap_or_default();
    let bundled_dir = resolve_bundled_packs_dir();
    let sounds_dir = store.as_ref().map(ConfigStore::sounds_dir);

    let (selection, label) = if let Some(pack_id) = target.strip_prefix("pack:") {
        let Some(dir) = sounds_dir.as_ref() else {
            eprintln!("Could not locate local sounds directory.");
            return ExitCode::FAILURE;
        };
        let installed = scan_installed_packs(dir);
        let Some(found) = installed.into_iter().find(|p| p.id == pack_id) else {
            eprintln!("Sound pack '{pack_id}' not found in {}", dir.display());
            return ExitCode::FAILURE;
        };
        (
            SoundSelection::CustomPack(found.id),
            format!("{} (Mechvibes)", found.name),
        )
    } else {
        let bundled = bundled_dir
            .as_deref()
            .map_or_else(Vec::new, scan_bundled_packs);
        if let Some(found) = bundled
            .iter()
            .find(|p| p.id.eq_ignore_ascii_case(target) || p.name.eq_ignore_ascii_case(target))
        {
            (
                SoundSelection::Bundled(found.id.clone()),
                format!("{} (CC BY 4.0)", found.name),
            )
        } else {
            let ids = bundled
                .iter()
                .map(|p| p.id.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            eprintln!("Unknown preview target '{target}'. Expected one of: {ids}, or pack:<id>.");
            return ExitCode::FAILURE;
        }
    };

    println!(
        "Playing cadence preview: {label} at {:.0}% volume...",
        config.volume * 100.0
    );

    let engine = AudioEngine::start(bundled_dir, sounds_dir, selection.clone());
    engine.play_cadence_preview(selection, config.volume, config.spatial_panning);
    thread::sleep(Duration::from_millis(900));
    drop(engine);
    ExitCode::SUCCESS
}

fn run_import(src: &Path) -> ExitCode {
    let Ok(store) = ConfigStore::default_location() else {
        eprintln!("Failed to locate application config directory.");
        return ExitCode::FAILURE;
    };
    let sounds_dir = store.sounds_dir();
    match import_sound_pack(src, &sounds_dir) {
        Ok(id) => {
            println!(
                "Imported Mechvibes pack '{id}' into {}",
                sounds_dir.display()
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("Import failed: {err}");
            ExitCode::FAILURE
        }
    }
}
