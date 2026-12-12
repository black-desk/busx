<!--
SPDX-FileCopyrightText: 2026 Chen Linxian <me@black-desk.cn>
SPDX-FileCopyrightText: 2026 Chen Linxuan <me@black-desk.cn>

SPDX-License-Identifier: MIT
-->

# 贡献指南

[en](CONTRIBUTING.md) | zh_CN

> [!WARNING]
>
> 早期开发阶段：代码**从未经过人工审核**，CLI 介面也许会频繁变动。

为 `busx` 贡献的约定。

## 开发入口

克隆时使用 `--recurse-submodules`；`.format` 子模块提供共享格式配置。

本项目是 Cargo workspace，默认成员是 `crates/busx/`。测试夹具在
`crates/testbus/`，PTY 测试工具在
`crates/tuiprobe/`。所有 Cargo 命令在仓库根目录运行。

## 测试

**busx 只在公开接口层做端到端测试，不对内部模块写单元测试。**
CLI 测试启动真实二进制，TUI 测试通过 PTY 驱动真实进程。不要为了测试而暴露内部接口。为行为变更补充相关用例。

测试使用 `testbus::bus_owned()` 提供的私有总线，通过 `--address`
连接，不依赖宿主系统或会话总线。测试环境需要 `dbus-daemon` 和
`busctl`。CLI 用例见 [list.rs](crates/busx/tests/list.rs)，TUI 用例见
[tui_pty.rs](crates/busx/tests/tui_pty.rs)。

TUI 测试等待可见结果，不用固定延时安排交互。行为、数值和样式使用查询或实际 D-Bus 效果验证；只对有代表性的布局使用快照，避免为每个专项用例重复保存整屏快照。快照在
`crates/busx/tests/snapshots/`，只接受有意的布局或文案变化。审核方式见
[insta 文档](https://insta.rs/docs/cli/)。

## 代码风格与检查

格式以 [.format](.format/) 中的配置为准，Shell 脚本沿用 [scripts/](scripts/)
中的风格。提交前按改动范围执行相关检查：

```bash
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --workspace
npx prettier --check '**/*.md'
reuse lint
```

## 文档

**文档只记录读者使用或贡献项目时需要查阅的项目特有信息。**

- `README` 保留项目用途、主要能力、安装方式和少量典型用例。
- `CONTRIBUTING` 保留贡献者必须遵守的约定、项目特有的开发要求和必要入口。
- 参数和快捷键以
  `--help`、TUI 内置帮助及界面提示为准，文档不重复完整清单。必要的用例说明和影响正确使用的限制可以保留；不逐项描述布局、焦点、点击区域等界面细节。
- API 的用法、契约和限制放在对应的 API 文档中，项目文档只保留概述和必要示例。

**注释记录代码本身难以表达的原因、约束和取舍。**
实现细节或设计原因确有维护价值时，写在对应代码或测试附近。代码已清楚表达的行为无需复述；从文档删掉的内容不必全部搬成注释或另建文档。

不写通用工具教程，也不重复配置文件、代码和测试已清楚表达的内容。需要引用时优先链接到对应来源，避免维护多份说明。

**保持已有文档准确，中英文版本同步。**
改动使已有说明失实时，在同一个 PR 中更新或删除相关内容；不要求每次功能或界面变化都新增说明。新增内容也必须符合以上取舍标准。

## 提交信息规范

遵循
[Conventional Commits](https://www.conventionalcommits.org/zh-hans/)。CI 检查提交信息，标题、正文和 footer 每行均不得超过 100 列。

## AI 辅助的变更

任何借助 AI 工具做出的变更都必须在提交信息中添加以下 trailer：

```text
Assisted-by: LLM
```

无需注明具体工具或模型版本。

## 许可证与 REUSE

busx 代码和现有维护脚本主要使用 **GPL-3.0-or-later**，文档和配置使用
**MIT**；各文件的具体许可见其 SPDX 标记，许可全文在 [LICENSES/](LICENSES/)。

仓库遵守
[REUSE 规范](https://reuse.software/spec-3.3/)。新增或修改的文件必须带有适用的 SPDX 版权和许可声明，格式参考同类文件。新增版权记录使用当前年份；对已有文件做实质性改动时，在原记录下追加适用记录，不要覆盖原年份。CI 检查 REUSE 合规性。
