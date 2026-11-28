#[path = "app_identifier.rs"]
mod app_identifier;

use std::path::PathBuf;

fn main() {
    let manifest_dir =
        PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    for config in [
        "tauri.conf.json",
        "tauri.pilot.conf.json",
        "tauri.verification.conf.json",
    ] {
        println!(
            "cargo:rerun-if-changed={}",
            manifest_dir.join(config).display()
        );
    }
    println!("cargo:rerun-if-env-changed=TAURI_CONFIG");
    let base =
        std::fs::read_to_string(manifest_dir.join("tauri.conf.json")).expect("tauri.conf.json");
    let overlay = std::env::var("TAURI_CONFIG").ok();
    let identifier = app_identifier::resolve_app_identifier(&base, overlay.as_deref())
        .unwrap_or_else(|error| panic!("{error}"));
    println!("cargo:rustc-env=CONTRACTORPROJECT_APP_IDENTIFIER={identifier}");
    tauri_build::build()
}
