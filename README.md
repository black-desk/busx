<!--
SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>

SPDX-License-Identifier: MIT
-->

# busx

[![checks][badge-shields-io-checks]][actions]
[![codecov][badge-shields-io-codecov]][codecov]
[![commit activity][badge-shields-io-commit-activity]][commits]
[![contributors][badge-shields-io-contributors]][contributors]
[![release date][badge-shields-io-release-date]][releases]
![commits since release][badge-shields-io-commits-since-release]

[badge-shields-io-checks]:
  https://img.shields.io/github/check-runs/black-desk/busx/master
[actions]: https://github.com/black-desk/busx/actions
[badge-shields-io-commit-activity]:
  https://img.shields.io/github/commit-activity/w/black-desk/busx/master
[commits]: https://github.com/black-desk/busx/commits/master
[badge-shields-io-contributors]:
  https://img.shields.io/github/contributors/black-desk/busx
[contributors]: https://github.com/black-desk/busx/graphs/contributors
[badge-shields-io-release-date]:
  https://img.shields.io/github/release-date/black-desk/busx
[releases]: https://github.com/black-desk/busx/releases
[badge-shields-io-commits-since-release]:
  https://img.shields.io/github/commits-since/black-desk/busx/latest
[badge-shields-io-codecov]:
  https://codecov.io/github/black-desk/busx/graph/badge.svg?token=9DDJPR1SVE
[codecov]: https://codecov.io/github/black-desk/busx

en | [zh_CN](README.zh_CN.md)

> [!WARNING]
>
> This project is in an **early development stage**; its code has **never been
> reviewed by a human**. Do not use it in production.

> [!NOTE]
>
> This English README is translated from the Chinese version and may contain
> errors.

`busx` is a D-Bus TUI / command-line tool written in Rust (on top of [zbus]), in
the lineage of `dbus-send` and d-feet / d-spy.

[zbus]: https://crates.io/crates/zbus

## Features

- Browse D-Bus services, objects, and interfaces in a terminal; call methods and
  read or write properties.
- Use independent tabs to connect to different buses, retain operation context,
  and watch messages.
- Filter browsing results and copy operations as busx or other D-Bus tool
  commands.
- Use the CLI to list services, introspect objects, call methods, access
  properties, and monitor messages in scripts. `--json` provides
  machine-readable output, preserving D-Bus types for method results and
  property values.

Run `busx` without a subcommand for the TUI. See its `?` help for shortcuts and
input syntax (press `Esc` first while editing). For CLI arguments, see
`busx --help` and `busx <subcommand> --help`. The default connection is the
session bus, falling back to the system bus on failure; use `--system` or
`--address` to select a bus. Watching method calls requires permission to become
a bus monitor.

## Install

```bash
cargo install --git https://github.com/black-desk/busx
```

## Examples

```bash
# Interactive browser
busx

# List services on the system bus
busx --system list

# Get an object's raw introspection XML
busx --system introspect org.freedesktop.systemd1 /org/freedesktop/systemd1

# Call a method with no arguments; the empty signature is required
busx --system call org.freedesktop.systemd1 /org/freedesktop/systemd1 \
  org.freedesktop.systemd1.Manager ListUnits ""

# Read all properties of an interface
busx --system --json get org.freedesktop.systemd1 /org/freedesktop/systemd1 \
  org.freedesktop.systemd1.Manager

# Watch property changes; filter out the subscription-ready event
busx --json monitor --type signal --interface org.freedesktop.DBus.Properties \
  --member PropertiesChanged | jq 'select(.type)'
```

Generate dynamic completion with `busx completion bash` or
`busx completion zsh`. Completion queries services, paths, and members on the
bus. For example, add to your Bash configuration:

```bash
eval "$(busx completion bash)"
```

## Contributing

See [CONTRIBUTING](CONTRIBUTING.md) for development conventions.

## License

Busx primarily uses **GPL-3.0-or-later**; documentation and configuration use
**MIT**. Each file's SPDX declaration specifies its license; full license texts
are in [LICENSES/](LICENSES/).
