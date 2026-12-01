use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let macos_dir = manifest_dir.join("../../macos");

    let watch_sh = macos_dir.join("kvm-watch.sh");
    let config_env = macos_dir.join("config.env");
    let m1ddc_bin = macos_dir.join("m1ddc-src/m1ddc");

    println!("cargo:rerun-if-changed={}", watch_sh.display());
    println!("cargo:rerun-if-changed={}", config_env.display());
    println!("cargo:rerun-if-changed={}", m1ddc_bin.display());

    #[cfg(target_os = "macos")]
    assert!(
        m1ddc_bin.is_file(),
        "missing {}; run `make -C macos/m1ddc-src` first",
        m1ddc_bin.display()
    );

    tauri_build::build()
}
