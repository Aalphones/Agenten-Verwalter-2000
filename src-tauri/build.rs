fn main() {
    // Ein Beispiel, das ein Tauri-Fenster öffnet (`design-probe`), braucht unter Windows die
    // Common-Controls 6; die App bekommt das Manifest von `tauri_build`, Beispiele nicht.
    if std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc") {
        let manifest =
            std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default())
                .join("examples")
                .join("windows-common-controls.manifest");
        println!("cargo:rustc-link-arg-examples=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-examples=/MANIFESTINPUT:{}",
            manifest.display()
        );
    }
    tauri_build::build()
}
