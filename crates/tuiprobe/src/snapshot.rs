// SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use crate::TuiProbe;

impl TuiProbe {
    /// Wait for a named file text snapshot, returning the last normalized frame.
    ///
    /// Loads the expected text once and uses the probe's timeout and poll interval.
    /// Missing snapshots and changed layouts wait until timeout. No insta assertion
    /// runs while polling; use [`crate::assert_snapshot!`] for the final assertion.
    /// Panics if an existing snapshot cannot be loaded or contains binary data.
    pub fn wait_for_snapshot(
        &mut self,
        path: impl AsRef<Path>,
        normalize: impl Fn(&str) -> String,
    ) -> String {
        let path = path.as_ref();
        let expected = match insta::Snapshot::from_file(path) {
            Ok(snapshot) => Some(snapshot.as_text().expect("text snapshot").to_string()),
            Err(_) if matches!(path.try_exists(), Ok(false)) => None,
            Err(error) => panic!("cannot load {}: {error}", path.display()),
        };
        // Keep precisely the frame evaluated by the last poll, even on timeout.
        let frame = std::cell::RefCell::new(String::new());
        let _ = self.wait_for(|screen| {
            let screen = normalize(screen);
            let matches = expected
                .as_deref()
                .is_some_and(|expected| screen.trim_end() == expected);
            *frame.borrow_mut() = screen;
            matches
        });
        frame.into_inner()
    }
}

/// Wait for a screen snapshot and assert it once with upstream insta.
///
/// The explicit `.snap` path is relative to the calling crate's manifest directory
/// (or absolute). An optional `Fn(&str) -> String` normalizes each screen before
/// comparison and assertion. Uses the probe's timeout and poll interval.
///
/// Only named file text snapshots are supported. A fresh insta settings scope
/// uses the supplied path without module prefixes, automatic names, or inherited
/// filters. Insta's environment-controlled update and diff behavior is preserved.
/// New and changed snapshots wait until timeout before the final assertion.
///
/// ```no_run
/// # let mut probe = tuiprobe::TuiProbe::new(80, 24)?;
/// tuiprobe::assert_snapshot!(&mut probe, "tests/snapshots/welcome.snap");
/// tuiprobe::assert_snapshot!(
///     &mut probe,
///     "tests/snapshots/normalized.snap",
///     |screen: &str| screen.replace("variable", "<VALUE>"),
/// );
/// # Ok::<(), tuiprobe::Error>(())
/// ```
#[macro_export]
macro_rules! assert_snapshot {
    ($probe:expr, $path:expr $(,)?) => {
        $crate::assert_snapshot!($probe, $path, |screen: &str| screen.to_owned())
    };
    ($probe:expr, $path:expr, $normalize:expr $(,)?) => {{
        let path = ::std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join($path);
        assert_eq!(path.extension().and_then(|s| s.to_str()), Some("snap"));
        let screen = ($probe).wait_for_snapshot(&path, $normalize);
        let mut settings = $crate::insta::Settings::new();
        settings.set_snapshot_path(path.parent().expect("snapshot directory"));
        settings.set_prepend_module_to_snapshot(false);
        settings.bind(|| {
            $crate::insta::assert_snapshot!(
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .expect("snapshot name"),
                screen,
            );
        });
    }};
}
