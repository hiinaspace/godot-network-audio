//! Builds the vendored libopus 1.5.2 (opus/, the unmodified v1.5.2 release tarball minus docs,
//! tests, autotools and DNN model data) with CMake and links it statically. Every target gets the
//! same library, so the desktop and the aarch64 Frame cannot differ in codec behaviour.
//!
//! Opt-in prebuilt library: when `OPUS_PREBUILT_DIR` names a directory holding a static `libopus.a`
//! (the same libopus 1.5.2, built elsewhere, e.g. by Nix), that library is linked and CMake never
//! runs. Unset, nothing changes. A directory without `libopus.a` is a build error, not a silent
//! fallback, so a wrong path cannot quietly bring the CMake build back.

fn main() {
    println!("cargo:rerun-if-env-changed=OPUS_PREBUILT_DIR");
    if let Some(dir) = std::env::var_os("OPUS_PREBUILT_DIR").filter(|d| !d.is_empty()) {
        let dir = std::path::PathBuf::from(dir);
        assert!(
            dir.join("libopus.a").is_file(),
            "OPUS_PREBUILT_DIR={} has no libopus.a",
            dir.display()
        );
        println!("cargo:rerun-if-changed={}", dir.join("libopus.a").display());
        println!("cargo:rustc-link-search=native={}", dir.display());
        println!("cargo:rustc-link-lib=static=opus");
        return;
    }
    let src = std::path::Path::new("opus");
    println!("cargo:rerun-if-changed=opus");
    println!("cargo:rerun-if-changed=build.rs");

    let mut cfg = cmake::Config::new(src);
    cfg.profile("Release")
        // opus 1.5.2 declares cmake_minimum_required(3.16), but CMake 4 also rejects the
        // older sub-projects it pulls in without this floor.
        .define("CMAKE_POLICY_VERSION_MINIMUM", "3.5")
        .define("BUILD_SHARED_LIBS", "OFF")
        .define("CMAKE_POSITION_INDEPENDENT_CODE", "ON")
        .define("OPUS_BUILD_PROGRAMS", "OFF")
        .define("OPUS_BUILD_TESTING", "OFF")
        .define("OPUS_INSTALL_PKG_CONFIG_MODULE", "OFF")
        .define("OPUS_INSTALL_CMAKE_CONFIG_MODULE", "OFF")
        .define("OPUS_DRED", "OFF")
        .define("OPUS_OSCE", "OFF")
        .define("OPUS_FIXED_POINT", "OFF");
    let dst = cfg.build();
    for sub in ["lib", "lib64"] {
        println!("cargo:rustc-link-search=native={}/{}", dst.display(), sub);
    }
    println!("cargo:rustc-link-lib=static=opus");
}
