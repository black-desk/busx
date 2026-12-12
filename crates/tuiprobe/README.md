<!--
SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>
SPDX-License-Identifier: MIT
-->

# tuiprobe

PTY-based integration testing for TUI applications. Run the real application as
a child process, send keyboard and mouse events, and query or snapshot the
rendered terminal through `alacritty_terminal`.

## Example

```rust
use portable_pty::CommandBuilder;
use tuiprobe::{KeyCode, TuiProbe};

let mut probe = TuiProbe::new(80, 24)?;
probe.spawn(CommandBuilder::new("my-tui-app"))?;
probe.wait_for(|screen| screen.contains("Welcome"))?;

probe.send_key(KeyCode::Down)?;
probe.send_key(KeyCode::Enter)?;
probe.wait_for(|screen| screen.contains("Settings"))?;

tuiprobe::assert_snapshot!(&mut probe, "tests/snapshots/settings.snap");
# Ok::<(), tuiprobe::Error>(())
```

See the API documentation for [TuiProbe](src/harness.rs),
[screen queries and styles](src/query.rs), and
[snapshot paths and normalization](src/snapshot.rs).

## License

See each file's SPDX declaration and the repository's
[LICENSES/](../../LICENSES/).
