// SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
// SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
// SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
// SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
//
// SPDX-License-Identifier: MIT

//! tuiprobe — PTY-based integration testing for TUI applications.
//!
//! Spin up a TUI app (ratatui, cursive, raw crossterm, …) as a child process
//! inside a pseudo-terminal, send keyboard / mouse events, wait for the
//! rendered output to reach a known state, and snapshot it.
//!
//! The terminal emulator is [`alacritty_terminal::Term`] — the same engine
//! that powers the Alacritty terminal emulator. All ANSI escape sequences
//! (cursor movement, SGR colors, erase operations, alternate screen, …) are
//! handled with production-grade correctness.
//!
//! # Quick start
//!
//! ```no_run
//! use portable_pty::CommandBuilder;
//! use tuiprobe::{KeyCode, TuiProbe};
//!
//! let mut probe = TuiProbe::new(80, 24)?;
//! probe.spawn(CommandBuilder::new("my-tui-app"))?;
//!
//! // Wait for the app to render its initial screen.
//! probe.wait_for(|s| s.contains("Welcome"))?;
//!
//! // Navigate.
//! probe.send_key(KeyCode::Down);
//! probe.send_key(KeyCode::Enter);
//! probe.wait_for(|s| s.contains("Settings"))?;
//!
//! // Snapshot the rendered terminal.
//! println!("{}", probe.screen_contents());
//!
//! # Ok::<(), tuiprobe::Error>(())
//! ```

mod emulator;
mod error;
mod events;
mod harness;
mod pty;
mod query;
mod snapshot;

// Re-export for the snapshot macro so callers need no direct insta dependency.
#[doc(hidden)]
pub use insta;

pub use emulator::Screen;
pub use error::{Error, Result};
pub use events::{
    KeyCode, KeyModifiers, MouseButton, ScrollDirection, encode_key, encode_mouse, encode_scroll,
};
pub use harness::{TuiProbe, TuiProbeBuilder};
pub use pty::Pty;
pub use query::{Style, TextMatches};
pub use regex::Regex;
