//! Shared by the core workspace's integration tests only. Resolve the exact
//! build output; never fall back to an installed 7-Zip library or the other flavor.
use std::path::PathBuf;

pub fn library(foss: bool) -> PathBuf {
    let os = match std::env::consts::OS {
        "windows" => "win",
        other => other,
    };
    let arch = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    let suffix = if foss { "-foss" } else { "" };
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../build/native")
        .join(format!("{os}-{arch}{suffix}"))
        .join(format!("7z{}", std::env::consts::DLL_SUFFIX))
}
