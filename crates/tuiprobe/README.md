<!--
SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
SPDX-License-Identifier: MIT
-->

# tuiprobe

PTY-based integration testing for TUI applications.

Spin up a TUI app (ratatui, cursive, raw crossterm, …) as a **real child
process** inside a pseudo-terminal, send keyboard / mouse events, wait for the
rendered output to reach a known state, and snapshot it.

The terminal emulator is [`alacritty_terminal::Term`] — the same engine that
powers the [Alacritty] terminal emulator. All ANSI escape sequences (cursor
movement, SGR colors, erase operations, alternate screen, …) are handled with
production-grade correctness.

[Alacritty]: https://alacritty.org

## Quick start

```rust
use portable_pty::CommandBuilder;
use tuiprobe::{KeyCode, TuiProbe};

let mut probe = TuiProbe::new(80, 24)?;

let mut cmd = CommandBuilder::new("my-tui-app");
cmd.arg("--config");
cmd.arg("test.toml");
probe.spawn(cmd)?;

// Wait for the app to render its initial screen.
probe.wait_for(|s| s.contains("Welcome"))?;

// Navigate.
probe.send_key(KeyCode::Down);
probe.send_key(KeyCode::Enter);
probe.wait_for(|s| s.contains("Settings"))?;

// Snapshot the rendered terminal.
tuiprobe::assert_snapshot!(&mut probe, "tests/snapshots/settings.snap");

probe.send_key(KeyCode::Char('q'));
# Ok::<(), tuiprobe::Error>(())
```

## Why?

Testing a TUI app with a mock backend (e.g. ratatui's `TestBackend`) skips
everything between `main()` and the first render — CLI parsing, terminal setup,
the real crossterm event loop, raw-mode negotiation. Bugs in any of those go
uncaught.

`tuiprobe` runs the **real binary** in a **real PTY**, so you test the exact
code path your users hit. The trade-off is that output comes as ANSI escape
sequences rather than a ready-to-read buffer; `tuiprobe` bridges that gap with a
full terminal emulator so you get clean text back.

## API overview

### Construction

| Method                      | Description                                   |
| --------------------------- | --------------------------------------------- |
| `TuiProbe::new(cols, rows)` | Fixed size, default timeout and poll interval |
| `TuiProbe::builder()`       | Configurable size, timeout, and poll interval |

The builder chains `.cols(u16)`, `.rows(u16)`, `.timeout(Duration)`, and
`.poll_interval(Duration)`, then `.build()`:

```rust
use std::time::Duration;

let mut probe = TuiProbe::builder()
    .cols(80)
    .rows(24)
    .timeout(Duration::from_secs(5))
    .poll_interval(Duration::from_millis(20))
    .build()?;
```

### Input

| Method                                    | Description                                  |
| ----------------------------------------- | -------------------------------------------- |
| `send_key(KeyCode)`                       | Single key press (Enter, Down, Char('a'), …) |
| `send_key_with_mods(key, KeyModifiers)`   | Ctrl/Alt/Shift combos                        |
| `send_text("&str")`                       | Type a string (one Char event per character) |
| `mouse_click(col, row, MouseButton)`      | Click at screen coordinates                  |
| `mouse_scroll(col, row, ScrollDirection)` | Scroll wheel                                 |

### Waiting (Cypress-style)

| Method                                       | Description                                   |
| -------------------------------------------- | --------------------------------------------- |
| `wait_for(\|screen\| screen.contains("x"))`  | Custom condition, polls until true or timeout |
| `wait_for_with_timeout(cond, 2s)`            | Same, with a custom timeout                   |
| `wait_for_rect(x, y, w, h, cond)`            | Poll a cropped sub-rectangle                  |
| `wait_for_rect_with_timeout(x,y,w,h,cond,t)` | Cropped-rect wait, with a custom timeout      |

### Output

| Method                             | Description                             |
| ---------------------------------- | --------------------------------------- |
| `screen_contents()`                | Full visible screen as a trimmed string |
| `screen_contents_crop(x, y, w, h)` | Text within a sub-rectangle             |
| `contains("text")`                 | Quick check for text presence           |

### Process control

| Method               | Description                            |
| -------------------- | -------------------------------------- |
| `is_running()`       | Check if the child is still alive      |
| `wait_exit()`        | Block until child exits, return status |
| `resize(cols, rows)` | Resize the PTY window                  |

### Text, regex, counts, and styles

`screen()` exposes the last drained terminal screen. Its `find_text` and
`find_regex` queries search the visible grid, independent of widget position.
They count non-overlapping matches after applying style conditions:

```rust
use tuiprobe::{Regex, Style};

probe.screen().find_text("Read").assert_count(1);
probe
    .screen()
    .find_text("Read")
    .with_style(Style::Inverse)
    .assert_count(1);

let current = Regex::new(r"(?m)Current[ \t]+0\.5[ \t]*(?:│|$)")?;
probe.wait_for_screen(|screen| screen.find_regex(&current).count() == 1)?;

probe.wait_for_screen(|screen| {
    screen.find_text("Read").with_style(Style::Inverse).count() == 1
})?;
```

The first two assertions require exactly one `Read` in total and require it to
be entirely reversed. Without the first assertion, another unselected `Read`
would be allowed. `with_style` requires an attribute on every matched cell;
`without_style` requires its absence on every matched cell. Conditions can be
combined. Other attributes and colors remain unconstrained. Available attributes
are `Inverse`, `Bold`, `Italic`, `Underline`, `Dim`, and `Strikeout`.

Queries use the terminal emulator's current cell attributes, rather than ANSI
output history. Cursor movement, incremental redraws, and distant SGR commands
therefore do not affect the meaning of a style query. Wide-character spacer
cells are omitted and combining characters (including emoji variation selectors)
are preserved. Rows are separated by newlines; trailing spaces are trimmed. Use
`[ \t]+` for horizontal spacing and `(?m)` for per-row anchors. Empty matches
are ignored. Literal queries do not interpret regex syntax.

Compile regexes outside polling loops. Construct queries inside
`wait_for_screen` to observe refreshed output; a query itself captures one
frame. A failed `assert_count` reports the pattern, style conditions, text match
count before style filtering, and screen contents. Existing `contains`,
`wait_for`, and text snapshots keep their original behavior.

### Layout snapshots

`assert_snapshot!` combines snapshot loading, polling, and one final upstream
insta assertion. Supply a `.snap` path relative to the calling crate's manifest
directory, or an absolute path. Optional normalization belongs to the caller:

```rust
tuiprobe::assert_snapshot!(
    &mut probe,
    "tests/snapshots/status.snap",
    |screen: &str| screen.replace("PID 1234", "PID <PID>"),
);
```

The expected text is loaded once. Each poll compares the normalized screen with
it; trailing whitespace at the end of the screen is ignored, as by insta. The
probe's configured timeout and poll interval apply. Intermediate frames never
invoke insta or create pending files. On a match or timeout, the final assertion
uses exactly the last polled frame. Missing snapshots and intentional layout
changes wait for the timeout, then produce insta's normal diff and pending
snapshot. `INSTA_UPDATE` retains its usual behavior.

The macro supports explicit file text snapshots using a fresh insta settings
scope: no automatic naming, module prefix, or inherited filters. Normalization
must be deterministic and belongs in the supplied closure. Callers need no
direct insta dependency. `TuiProbe::wait_for_snapshot(path, normalize)` exposes
the polling step separately and returns the last normalized frame without an
assertion; its path is used directly, relative to the working directory when not
absolute.

## How it works

```
 ┌───────────────────┐           ┌──────────────────────┐
 │   TuiProbe (you)  │           │   Child process      │
 │                   │           │  (your TUI app)      │
 │  send_key(Enter)  │  bytes    │                      │
 │  ────────────────►│──────────►│  crossterm::read()   │
 │                   │  (\r)     │  ratatui::draw()     │
 │  screen_contents()│  ANSI     │                      │
 │  ◄────────────────│◄──────────│  stdout (diff render)│
 │                   │  escapes  │                      │
 │  ┌─────────────┐  │           └──────────────────────┘
 │  │alacritty_   │  │
 │  │terminal::Term│ │
 │  │  (grid)     │  │
 │  └─────────────┘  │
 └───────────────────┘
```

1. **PTY** (`portable-pty`): creates a pseudo-terminal pair (master + slave).
   The child gets the slave as its stdin/stdout/stderr; `tuiprobe` holds the
   master.

2. **Background reader thread**: clones the PTY reader **once** at spawn time
   and continuously drains it into an mpsc channel. The main thread reads from
   the channel — never touching the PTY fd directly. (This avoids the data-loss
   bug that arises from cloning the reader on every `read()` call.)

3. **Terminal emulator** (`alacritty_terminal::Term`): PTY output bytes are fed
   through `vte`'s parser into `Term`, which maintains the screen grid — exactly
   what Alacritty does to render its window.

## Key encoding details

`tuiprobe` encodes keys the way **crossterm in raw mode** expects them. This
matters because most Rust TUI apps (ratatui, cursive) use crossterm as their
backend.

The critical gotcha: **Enter is `\r` (CR, 0x0D), not `\n` (LF, 0x0A)**. In raw
mode crossterm maps `\r` → `KeyCode::Enter` but leaves `\n` as `Ctrl+J`. If your
key encoder sends `\n` for Enter (as some libraries do), Enter will silently not
work and you'll spend hours debugging.

## License

MIT
