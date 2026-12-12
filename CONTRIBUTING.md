<!--
SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>

SPDX-License-Identifier: MIT
-->

# Contributing

en | [zh_CN](CONTRIBUTING.zh_CN.md)

> [!WARNING]
>
> Early development: code has **never been human-reviewed**; the CLI surface may
> change frequently.

> [!NOTE]
>
> Translated from the Chinese version; may contain errors.

Conventions for contributing to `busx`.

## Development entry points

Clone with `--recurse-submodules`; the `.format` submodule provides shared
formatting configuration.

This is a Cargo workspace with `crates/busx/` as its default member. Test
fixtures live in `crates/testbus/`, and the PTY test tool lives in
`crates/tuiprobe/`. Run Cargo commands from the repository root.

## Testing

**Test busx end to end through its public interfaces; do not write unit tests
for internal modules.** CLI tests launch the real binary, and TUI tests drive it
through a PTY. Do not expose internal interfaces for testing. Add relevant cases
for behavior changes.

Tests connect through `--address` to the private bus provided by
`testbus::bus_owned()`, independent of the host system or session bus. The test
environment needs `dbus-daemon` and `busctl`. See
[list.rs](crates/busx/tests/list.rs) for CLI examples and
[tui_pty.rs](crates/busx/tests/tui_pty.rs) for TUI examples.

TUI tests wait for visible outcomes instead of using fixed delays to arrange
interactions. Verify behavior, values, and styles with queries or actual D-Bus
effects. Use snapshots for representative layouts; avoid repeating full-screen
snapshots for every specialized case. Snapshots live in
`crates/busx/tests/snapshots/`; accept only intentional layout or text changes.
See the [insta documentation](https://insta.rs/docs/cli/) for reviewing them.

## Code style and checks

Follow the configuration in [.format](.format/) and the existing shell style in
[scripts/](scripts/). Run the relevant checks for your changes before
submitting:

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --workspace
npx prettier --check '**/*.md'
reuse lint
```

## Documentation

**Document only project-specific information that readers need to look up when
using or contributing to the project.**

- Keep the README focused on purpose, main capabilities, installation, and a few
  typical examples.
- Keep CONTRIBUTING focused on required conventions, project-specific
  development requirements, and essential entry points.
- Use `--help`, TUI help, and interface hints as the reference for arguments and
  shortcuts; do not duplicate complete lists. Keep necessary examples and
  limitations that affect correct use, without cataloguing layout, focus, or
  clickable areas.
- Put API usage, contracts, and limitations in the corresponding API docs.
  Project docs need only an overview and essential examples.

**Comments explain reasons, constraints, and trade-offs that the code cannot
express clearly.** Put implementation details or design reasons near the
relevant code or tests when they help maintenance. Do not restate obvious
behavior. Deleted documentation need not all become comments or new documents.

Avoid generic tool tutorials and descriptions already clear from configuration,
code, or tests. Prefer links to the source over maintaining duplicate
explanations.

**Keep existing documentation accurate and Chinese and English versions in
sync.** Update or delete outdated descriptions in the same PR as the change. Not
every feature or interface change needs new documentation; additions must meet
the criteria above.

## Commit messages

Follow [Conventional Commits](https://www.conventionalcommits.org/). CI checks
commit messages; subject, body, and footer lines must not exceed 100 columns.

## AI-assisted changes

Any change made with an AI tool must include this commit-message trailer:

```text
Assisted-by: LLM
```

No tool name or model version is required.

## License and REUSE

Busx code and existing maintenance scripts primarily use **GPL-3.0-or-later**;
documentation and configuration use **MIT**. Each file's SPDX declaration
specifies its license; full license texts are in [LICENSES/](LICENSES/).

The repository follows the
[REUSE specification](https://reuse.software/spec-3.3/). New or modified files
must carry appropriate SPDX copyright and license declarations; follow similar
files for formatting. Use the current year for new copyright records. For
substantive changes to existing files, append the applicable record without
overwriting the original year. CI checks REUSE compliance.
