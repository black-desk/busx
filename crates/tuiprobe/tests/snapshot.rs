// SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::process::Command;
use std::time::Duration;

use portable_pty::CommandBuilder;
use tuiprobe::TuiProbe;

// Run assertions in separate test processes so insta environment settings and
// pending files are exercised without changing the parent test environment.
#[test]
fn snapshot_workflows() {
    for mode in ["match", "mismatch", "missing", "update"] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("layout.snap");
        if mode != "missing" {
            let body = if mode == "match" {
                "Ready <PID>"
            } else {
                "Old"
            };
            std::fs::write(&path, format!("---\nsource: fixture\n---\n{body}\n")).unwrap();
        }
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "snapshot_worker", "--nocapture"])
            .env("TUIPROBE_SNAPSHOT_PATH", &path)
            .env("TUIPROBE_SNAPSHOT_MODE", mode)
            .env(
                "INSTA_UPDATE",
                if mode == "update" { "always" } else { "new" },
            )
            .env("INSTA_FORCE_PASS", "0")
            .env("INSTA_FORCE_UPDATE_SNAPSHOTS", "0")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{mode}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
        let pending = path.with_extension("snap.new");
        if matches!(mode, "missing" | "mismatch") {
            assert!(
                std::fs::read_to_string(pending)
                    .unwrap()
                    .ends_with("Ready <PID>\n")
            );
        } else {
            assert!(!pending.exists());
            assert!(
                std::fs::read_to_string(path)
                    .unwrap()
                    .ends_with("Ready <PID>\n")
            );
        }
    }
}

#[test]
fn snapshot_worker() {
    let Some(path) = std::env::var_os("TUIPROBE_SNAPSHOT_PATH") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let mode = std::env::var("TUIPROBE_SNAPSHOT_MODE").unwrap();
    let mut probe = TuiProbe::builder()
        .cols(40)
        .rows(5)
        .timeout(Duration::from_secs(2))
        .build()
        .unwrap();
    let mut cmd = CommandBuilder::new("sh");
    // Deliberately render in pieces to expose a frame that must not be asserted.
    cmd.args([
        "-c",
        r"printf 'Loading'; sleep 0.1; printf '\033[2J\033[HReady 1234'",
    ]);
    probe.spawn(cmd).unwrap();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        tuiprobe::assert_snapshot!(&mut probe, &path, |screen: &str| {
            assert!(!path.with_extension("snap.new").exists());
            screen.replace("1234", "<PID>")
        });
    }));
    assert_eq!(result.is_ok(), matches!(mode.as_str(), "match" | "update"));
}
