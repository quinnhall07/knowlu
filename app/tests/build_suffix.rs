//! v0.4.4 T10b (sources spec D9.1, M-20): `build.rs`'s sidecar placeholder takes its suffix from the
//! system being built for. Its own file because `ui_swap.rs` pins `bundle_config.rs` to the six tests
//! the v0.4.0 swap kept, and no other. The test's working directory is `app/`, which is why the path
//! is bare.
use std::fs;

/// Sources spec D9.1 (M-20): the placeholder's suffix comes from the system being built FOR
/// (`CARGO_CFG_TARGET_OS`, which cargo sets for every build script), never from the machine running
/// the build. `tauri-build` looks for `binaries/knowlu-engine-<triple>` with the target's own
/// suffix, so a placeholder that always ends `.exe` is a missing file on a Mac, and a missing file is
/// a hard error raised before a single test compiles. A build script's own `cfg` and
/// `std::env::consts` describe the building machine, so neither may decide the suffix.
#[test]
fn build_rs_takes_the_placeholders_suffix_from_the_target_system() {
    let build_rs = fs::read_to_string("build.rs").unwrap();
    assert!(build_rs.contains("CARGO_CFG_TARGET_OS"), "the suffix is read from the target system");
    assert!(!build_rs.contains("{target}.exe\""), "the placeholder must not end .exe on every system");
    for host_side in ["cfg!(", "#[cfg(", "EXE_SUFFIX", "consts::OS"] {
        assert!(!build_rs.contains(host_side), "build.rs must not ask the building machine ({host_side})");
    }
}
