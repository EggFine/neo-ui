# 贡献指南

谢谢你愿意帮忙。neo-ui 是 NeoCraft 和 NeoServer 共用的界面层，这份指南说明开发时要守的规矩。

English speakers are welcome too: write issues and pull requests in English if that is easier for you.

## 开始之前

- 小的修复（错别字、明显的 bug）可以直接开 pull request。
- 新功能或者较大的改动，请先开 issue 说一下想法，免得做完了方向对不上。

## 开发环境

按 [NeoCraft 的“从源码构建”](https://github.com/EggFine/NeoCraft#从源码构建)装好工具链和系统依赖。neo-ui 本身是库，改动一般要在 NeoCraft 或 NeoServer 里看效果：把它们克隆到旁边，在那边运行 `python scripts/neo-deps.py link`。

## 提交前要跑的检查

CI 会跑下面这些，本地先跑一遍能省不少来回：

```bash
cargo fmt --all
cargo clippy --no-deps --workspace --all-targets -- -D warnings
cargo test --workspace
python scripts/check-guardrails.py --all-strict
```

`check-guardrails.py` 检查的是仓库自己的规矩：各 crate 版本一致、中英文案对齐、没有孤立或重复的素材、单个文件不超过 1,800 行、正式代码里没有 `unwrap()` 和 `panic!`、分层依赖没有越界、换行符是 LF。脚本开头有完整列表。

## 代码约定

- **和具体产品无关。** neo-ui 只能依赖自己的 crate，代码、文案、测试里都不能出现 Minecraft 相关的词；产品相关的内容（品牌、联系方式、主题目录）由应用传进来。护栏脚本的 `ui-layer` 检查会拦住越界的改动。
- **控件的数值取自 `neo-look`**：高度、圆角、字号、动效时长都是变量，不写字面量。
- **`neo-runtime`、`neo-media` 禁止 `unsafe`。** 确实需要 `unsafe` 的平台代码放在 `neo-desktop` 里，每处都写清楚为什么安全。
- **正式代码不用 `unwrap()` 和 `panic!`**（测试里可以）。
- 改了公开接口，记得同时更新 NeoCraft 和 NeoServer 里的用法。

## 界面文字

- 所有界面文字写在各 crate 的 `locales/ui.yml` 里，`zh-CN` 和 `en` 两种都要写。
- 各产品都会用到的通用文字放 `crates/i18n/locales/common.yml`，键以 `common.` 开头。
- 文案说人话：直接说这个按钮做什么、出了什么问题、怎么解决，不写“一站式”“极致体验”这类空话。
- 中文用全角标点。

## 提交信息

沿用 [Conventional Commits](https://www.conventionalcommits.org/) 写法，括号里写改动涉及的 crate 或范围：

```
fix(ui): keep the focus ring inside rounded inputs
feat(look): add a high-contrast accent
```

## Pull request

- 一个 pull request 只做一件事，方便审阅和回退。
- 说明改了什么、为什么改、怎么验证的。
- 改了界面的，附上改动前后的截图，明暗两种模式都看一眼。

## 许可证和贡献者协议

neo-ui 以 GPL-3.0 发布。提交 pull request 前，请先读一遍[贡献者许可协议](CLA.md)，并在 pull request 模板里勾选同意。

简单说：你的贡献会以 GPL-3.0 向所有人开放，同时授权给维护者 EggFine，好让项目以后能调整授权，或者另以其他条款提供。版权仍然归你自己。没有勾选同意的 pull request 不会被合并。

neo-ui 同时提供商业授权（见[授权方式](COMMERCIAL.md)），给不想按 GPL-3.0 开源的闭源软件使用。按这份协议，你的贡献也会包含在商业授权里，同时始终按 GPL-3.0 向所有人公开。

新建源文件时，请在开头加上和其他文件一样的版权头：

```rust
// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.
```
