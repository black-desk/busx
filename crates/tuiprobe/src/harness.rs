// SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
// SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
// SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
// SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
//
// SPDX-License-Identifier: MIT

//! High-level test harness: combines PTY management + terminal emulation
//! into an ergonomic API for driving TUI applications.
//!
//! ```no_run
//! use portable_pty::CommandBuilder;
//! use tuiprobe::{TuiProbe, KeyCode};
//!
//! let mut probe = TuiProbe::new(80, 24)?;
//! probe.spawn(CommandBuilder::new("my-tui-app"))?;
//! probe.wait_for(|s| s.contains("Ready"))?;
//! probe.send_key(KeyCode::Enter);
//! probe.wait_for(|s| s.contains("Results"))?;
//! println!("{}", probe.screen_contents());
//! # Ok::<(), tuiprobe::Error>(())
//! ```

use std::time::{Duration, Instant};

use portable_pty::{CommandBuilder, ExitStatus};

use crate::emulator::Screen;
use crate::error::{Error, Result};
use crate::events::{
    KeyCode, KeyModifiers, MouseButton, ScrollDirection, encode_key, encode_mouse, encode_scroll,
};
use crate::pty::Pty;

/// A PTY-based test harness for TUI applications.
///
/// Spawns the app as a child process in a pseudo-terminal, feeds keyboard /
/// mouse input, polls the rendered output, and waits for conditions.
pub struct TuiProbe {
    pty: Option<Pty>,
    screen: Screen,
    timeout: Duration,
    poll_interval: Duration,
}

/// Builder for customizing [`TuiProbe`] settings.
pub struct TuiProbeBuilder {
    cols: u16,
    rows: u16,
    timeout: Duration,
    poll_interval: Duration,
}

impl TuiProbe {
    /// Create a harness with the given terminal size and default settings
    /// (5s timeout, 10ms poll).
    pub fn new(cols: u16, rows: u16) -> Result<Self> {
        Self::builder().cols(cols).rows(rows).build()
    }

    /// Start a builder for custom configuration.
    pub fn builder() -> TuiProbeBuilder {
        TuiProbeBuilder {
            cols: 80,
            rows: 24,
            timeout: Duration::from_secs(5),
            poll_interval: Duration::from_millis(10),
        }
    }

    /// Spawn a child process in the PTY.
    pub fn spawn(&mut self, cmd: CommandBuilder) -> Result<()> {
        let pty = Pty::spawn(cmd, self.screen.cols() as u16, self.screen.rows() as u16)?;
        self.pty = Some(pty);
        Ok(())
    }

    // ── Input ──────────────────────────────────────────────────────────

    /// Send a single key press (no modifiers).
    pub fn send_key(&mut self, key: KeyCode) -> Result<()> {
        self.send_key_with_mods(key, KeyModifiers::NONE)
    }

    /// Send a key with modifier flags (Ctrl/Alt/Shift).
    pub fn send_key_with_mods(&mut self, key: KeyCode, mods: KeyModifiers) -> Result<()> {
        let bytes = encode_key(key, mods);
        self.write(&bytes)?;
        // No sleep needed: the caller's `wait_for` polls
        // until the target screen is reached, so any intermediate state is
        // handled by the polling loop rather than a fixed delay.
        self.drain_into_emulator();
        Ok(())
    }

    /// Type a string of printable characters (one key event per char).
    pub fn send_text(&mut self, text: &str) -> Result<()> {
        for ch in text.chars() {
            self.send_key(KeyCode::Char(ch))?;
        }
        Ok(())
    }

    /// Simulate a mouse button press + release at `(col, row)` (0-based).
    pub fn mouse_click(&mut self, col: u16, row: u16, button: MouseButton) -> Result<()> {
        let press = encode_mouse(col, row, button, true);
        let release = encode_mouse(col, row, button, false);
        self.write(&press)?;
        self.write(&release)?;
        self.drain_into_emulator();
        Ok(())
    }

    /// Drag with the left mouse button between terminal cells (0-based).
    pub fn mouse_drag(&mut self, from: (u16, u16), to: (u16, u16)) -> Result<()> {
        self.write(&encode_mouse(from.0, from.1, MouseButton::Left, true))?;
        self.write(format!("\x1b[<32;{};{}M", to.0 + 1, to.1 + 1).as_bytes())?;
        self.write(&encode_mouse(to.0, to.1, MouseButton::Left, false))?;
        self.drain_into_emulator();
        Ok(())
    }

    /// Simulate a mouse scroll notch at `(col, row)`.
    pub fn mouse_scroll(&mut self, col: u16, row: u16, dir: ScrollDirection) -> Result<()> {
        let bytes = encode_scroll(col, row, dir);
        self.write(&bytes)?;
        self.drain_into_emulator();
        Ok(())
    }

    // ── Waiting ────────────────────────────────────────────────────────

    /// Wait until the screen contents satisfy `condition`. Polls at the
    /// configured interval. Returns [`Error::Timeout`] if the deadline is
    /// reached (the error includes a screen dump for debugging).
    pub fn wait_for<F: Fn(&str) -> bool>(&mut self, condition: F) -> Result<()> {
        self.wait_for_with_timeout(condition, self.timeout)
    }

    /// Like [`wait_for`](Self::wait_for) but with a custom timeout.
    pub fn wait_for_with_timeout<F: Fn(&str) -> bool>(
        &mut self,
        condition: F,
        timeout: Duration,
    ) -> Result<()> {
        self.wait_for_screen_with_timeout(|screen| condition(&screen.contents()), timeout)
    }

    /// Wait for a condition on the current screen's text and cell styles.
    /// Unlike a query made before polling, queries constructed in this closure
    /// see each newly drained frame.
    pub fn wait_for_screen<F: Fn(&Screen) -> bool>(&mut self, condition: F) -> Result<()> {
        self.wait_for_screen_with_timeout(condition, self.timeout)
    }

    /// Like [`Self::wait_for_screen`] with a custom timeout.
    pub fn wait_for_screen_with_timeout<F: Fn(&Screen) -> bool>(
        &mut self,
        condition: F,
        timeout: Duration,
    ) -> Result<()> {
        let deadline = Instant::now() + timeout;
        loop {
            self.drain_into_emulator();
            if condition(&self.screen) {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(Error::Timeout {
                    what: "condition".to_string(),
                    screen: self.screen.contents(),
                });
            }
            std::thread::sleep(self.poll_interval);
        }
    }

    /// Like [`wait_for`](Self::wait_for) but each frame reads only a cropped
    /// sub-rectangle `(x, y, w, h)` of the screen (0-based top-left). Handy for
    /// waiting on an overlay (e.g. a centered popup) by its content while
    /// ignoring the surrounding background and borders.
    pub fn wait_for_rect<F: Fn(&str) -> bool>(
        &mut self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        condition: F,
    ) -> Result<()> {
        self.wait_for_rect_with_timeout(x, y, w, h, condition, self.timeout)
    }

    /// Like [`wait_for_rect`](Self::wait_for_rect) but with a custom timeout.
    pub fn wait_for_rect_with_timeout<F: Fn(&str) -> bool>(
        &mut self,
        x: usize,
        y: usize,
        w: usize,
        h: usize,
        condition: F,
        timeout: Duration,
    ) -> Result<()> {
        let deadline = Instant::now() + timeout;
        loop {
            self.drain_into_emulator();
            let contents = self.screen.crop(x, y, w, h);
            if condition(&contents) {
                return Ok(());
            }
            if Instant::now() >= deadline {
                return Err(Error::Timeout {
                    what: "condition".to_string(),
                    screen: contents,
                });
            }
            std::thread::sleep(self.poll_interval);
        }
    }

    // ── Output ─────────────────────────────────────────────────────────

    /// Return the full visible screen as a trimmed string (rows joined by
    /// `\n`, trailing spaces removed per line).
    pub fn screen_contents(&self) -> String {
        self.screen.contents()
    }

    /// The last drained screen, for text, regex, count, and style queries.
    /// Use [`Self::wait_for_screen`] to wait for subsequent output.
    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    /// Return the text within a rectangular region, like
    /// [`screen_contents`](Self::screen_contents) but cropped to `(x, y, w, h)`.
    pub fn screen_contents_crop(&self, x: usize, y: usize, w: usize, h: usize) -> String {
        self.screen.crop(x, y, w, h)
    }

    /// Check whether the screen currently contains `text`.
    pub fn contains(&self, text: &str) -> bool {
        self.screen.contains(text)
    }

    // ── Process control ───────────────────────────────────────────────

    /// Whether the child process is still running.
    pub fn is_running(&mut self) -> bool {
        self.pty.as_mut().is_some_and(|p| p.is_running())
    }

    /// Block until the child exits.
    pub fn wait_exit(&mut self) -> Result<ExitStatus> {
        self.pty.as_mut().ok_or(Error::ProcessExited)?.wait_exit()
    }

    /// Resize the PTY window. NOTE: this also recreates the screen emulator at
    /// the new size, discarding all currently-rendered state (no reflow).
    pub fn resize(&mut self, cols: u16, rows: u16) -> Result<()> {
        if let Some(pty) = &mut self.pty {
            pty.resize(cols, rows)?;
        }
        self.screen = Screen::new(cols, rows);
        Ok(())
    }

    // ── Internals ──────────────────────────────────────────────────────

    fn write(&mut self, data: &[u8]) -> Result<()> {
        match &mut self.pty {
            Some(pty) => pty.write(data),
            None => Err(Error::ProcessExited),
        }
    }

    fn drain_into_emulator(&mut self) {
        if let Some(pty) = &mut self.pty {
            let data = pty.drain();
            if !data.is_empty() {
                self.screen.feed(&data);
            }
        }
    }
}

impl Drop for TuiProbe {
    fn drop(&mut self) {
        // Wait for the child to exit *before* the PTY master is dropped (which
        // happens next, in field-destruction order). Closing the PTY first
        // would SIGHUP a still-running child, skipping its LLVM coverage
        // finalizer and leaving a half-written / empty `.profraw` that
        // corrupts `cargo llvm-cov`'s profdata merge. Waiting (PTY still open)
        // lets the child shut down cleanly and flush its profile. Bounded so a
        // stuck child can't hang the test suite.
        if let Some(pty) = self.pty.as_mut() {
            let _ = pty.wait_for_exit_timeout(Duration::from_secs(2));
        }
    }
}

impl TuiProbeBuilder {
    pub fn cols(mut self, cols: u16) -> Self {
        self.cols = cols;
        self
    }
    pub fn rows(mut self, rows: u16) -> Self {
        self.rows = rows;
        self
    }
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
    pub fn poll_interval(mut self, interval: Duration) -> Self {
        self.poll_interval = interval;
        self
    }
    pub fn build(self) -> Result<TuiProbe> {
        Ok(TuiProbe {
            pty: None,
            screen: Screen::new(self.cols, self.rows),
            timeout: self.timeout,
            poll_interval: self.poll_interval,
        })
    }
}
