// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use std::process::Command;

#[test]
fn cli_default_outputs_valid_toml_and_validate_accepts_it() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_sigmaos-live-media");
    let cfg = std::env::temp_dir().join(format!(
        "sigmaos-live-media-it-{}-{}.toml",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));

    // Act
    let def = Command::new(bin).arg("default").output().expect("default");
    assert!(
        def.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&def.stderr)
    );
    std::fs::write(&cfg, &def.stdout).unwrap();
    let val = Command::new(bin)
        .args(["validate", "--file", cfg.to_str().unwrap()])
        .output()
        .expect("validate");

    // Assert
    assert!(
        val.status.success(),
        "stderr={}",
        String::from_utf8_lossy(&val.stderr)
    );
    assert!(String::from_utf8_lossy(&val.stdout).contains("valid:"));
    let _ = std::fs::remove_file(&cfg);
}
