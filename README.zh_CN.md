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

[en](README.md) | zh_CN

> [!WARNING]
>
> 本项目处于**早期开发阶段**，代码**完全未经人工审核**，请勿用于生产环境。

`busx` 是一个用 Rust（基于 [zbus]）实现的 D-Bus
TUI/命令行工具，类似于 dbus-send 以及 d-feet/d-spy。

[zbus]: https://crates.io/crates/zbus

## 功能

- 在终端中浏览 D-Bus 服务、对象和接口，调用方法、读写属性。
- 使用独立标签页连接不同总线、保留操作上下文并监听消息。
- 过滤浏览内容，将操作复制为 busx 或其他 D-Bus 工具的命令。
- 通过 CLI 在脚本中列出服务、内省对象、调用方法、操作属性和监听消息。 `--json`
  提供机器可读输出，方法返回值和属性值保留 D-Bus 类型信息。

不带子命令运行 `busx` 进入 TUI；快捷键和输入语法见内置 `?` 帮助（编辑时先按
`Esc`）。CLI 参数见 `busx --help` 和
`busx <子命令> --help`。默认连接会话总线，失败时回退系统总线；可用 `--system` 或
`--address` 指定总线。方法调用监听需要总线允许成为 monitor。

## 安装

```bash
cargo install --git https://github.com/black-desk/busx
```

## 用例

```bash
# 交互式浏览器
busx

# 列出系统总线上的服务
busx --system list

# 获取对象的原始内省 XML
busx --system introspect org.freedesktop.systemd1 /org/freedesktop/systemd1

# 调用无参方法；空字符串是必填的参数签名
busx --system call org.freedesktop.systemd1 /org/freedesktop/systemd1 \
  org.freedesktop.systemd1.Manager ListUnits ""

# 读取接口的全部属性
busx --system --json get org.freedesktop.systemd1 /org/freedesktop/systemd1 \
  org.freedesktop.systemd1.Manager

# 监听属性变化；过滤掉订阅就绪事件，只保留消息
busx --json monitor --type signal --interface org.freedesktop.DBus.Properties \
  --member PropertiesChanged | jq 'select(.type)'
```

动态补全通过 `busx completion bash` 或 `busx completion zsh`
生成，补全时查询总线上的服务、路径和成员。例如在 Bash 配置中加入：

```bash
eval "$(busx completion bash)"
```

## 贡献

开发约定见 [贡献指南](CONTRIBUTING.zh_CN.md)。

## 许可证

busx 主要使用 **GPL-3.0-or-later**，文档和配置使用
**MIT**。各文件的具体许可见其 SPDX 标记，许可全文见 [LICENSES/](LICENSES/)。
