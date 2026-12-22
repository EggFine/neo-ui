# 贡献指南

谢谢你愿意帮忙。neo-ui 是建在 GPUI Kit 上的桌面界面层，这份指南说明怎么搭开发环境、开发时要守哪些规矩。

English speakers are welcome too: write issues and pull requests in English if that is easier for you.

## 开始之前

- 小的修复（错别字、明显的 bug）可以直接开 pull request。
- 新功能或者较大的改动，请先开 issue 说一下想法，免得做完了方向对不上。

## 开发环境

- **Rust 1.100**：装好 [rustup](https://rustup.rs/) 就行，仓库里的 `rust-toolchain.toml` 会自动选中这个版本，连同 rustfmt 和 clippy。
- **Windows**：MSVC 生成工具（Visual Studio 里的“使用 C++ 的桌面开发”）和 Windows SDK。SDK 没有登记在注册表里时（比如便携版），把环境变量 `GPUI_FXC_PATH` 设成 SDK 里 `fxc.exe` 的完整路径。
- **macOS**：Xcode，构建时要用它的 Metal 编译器。
- **Linux**：窗口、字体和图形相关的开发库。Debian 和 Ubuntu 上是下面这些，和 [CI 配置](.github/workflows/ci.yml)里装的一样：

  ```bash
  sudo apt-get install pkg-config libwayland-dev libx11-dev libx11-xcb-dev libxcb1-dev \
    libxcb-shape0-dev libxcb-xfixes0-dev libxcb-render0-dev libxkbcommon-dev \
    libxkbcommon-x11-dev libfontconfig1-dev libvulkan-dev libasound2-dev libssl-dev
  ```
- **Python 3**：跑护栏脚本 `scripts/check-guardrails.py` 用。

neo-ui 本身是库，改动在组件展示程序里看效果：

```bash
cargo run -p neo-gallery
cargo run -p neo-gallery -- --lang=en --dark --page=button
```

`--page=<id>` 直接打开某一页，`--dark` 或 `--light` 固定明暗，`--lang=zh-CN` 或 `--lang=en` 选语言。改了控件或外壳，就到对应的页面明暗各看一遍；新加的控件也在展示程序里加一页，示例的写法见[架构说明](docs/ARCHITECTURE.md)里 `neo-gallery` 那一行。

## 提交前要跑的检查

CI 会跑下面这些，本地先跑一遍能省不少来回：

```bash
cargo fmt --all
cargo clippy --no-deps --workspace --all-targets -- -D warnings
cargo test --workspace
python scripts/check-guardrails.py --all-strict
```

`check-guardrails.py` 检查的是仓库自己的规矩：各 crate 版本一致、中英文案对齐、没有孤立或重复的素材、单个文件不超过 1,800 行、正式代码里没有 `unwrap()` 和 `panic!`、分层依赖没有越界、换行符是 LF。脚本开头有完整列表。

### 第三方许可声明

展示程序的发布包里带着 `THIRD-PARTY-NOTICES.md`：编进程序的各个 crate 的版权声明和许可证全文，以及其中一些 crate 自带的图标、语法定义和 FreeType 代码的声明。这个文件由 `scripts/third-party-notices.sh` 生成，不要手改。

**什么时候要重新生成：** 改了 `Cargo.lock`（加、删、升级依赖）、改了展示程序或 neo-ui 的 feature，或者改了 `about.toml`、`about.hbs`、`scripts/third-party-notices.py`。CI 的 “Third-party notices” 会重新生成一遍，和提交的文件不一样就失败并列出差别；发布流程打包前也查一遍，不一致就不打包。

```bash
cargo install cargo-about --locked --features cli --version 0.9.3   # 只装一次，版本和脚本里的 CARGO_ABOUT_VERSION 一致
scripts/third-party-notices.sh            # 重新生成，连同改动一起提交
scripts/third-party-notices.sh --check    # 只检查，CI 跑的就是这个
```

脚本只读 `cargo metadata`，不编译，第一次会下载各 crate 的源码，之后一分多钟跑完。Windows 上在 Git Bash 里跑。

**脚本报 cargo-about 的警告时：** `about.toml` 里给部分 crate 指明了许可文件（`clarify`），每条都记着文件的 SHA-256。新版本改了那个文件，或者那个 crate 已经不在依赖里，cargo-about 就会警告，脚本随之失败。打开新版本的许可文件看一眼：许可没变就更新校验和（`sha256sum` 算出来的值），许可变了就按新的写；crate 不在了就删掉那一条。

**cargo-about 认不出某个 crate 的许可时**（报错，或者生成的文件里那个 crate 只有标准文本、丢了版权行）：在 `about.toml` 末尾给它加一条 `clarify`，写明许可表达式、许可文件的路径和校验和；一个文件里混着几种许可的，用 `start`、`end` 截出各自的一段。新出现的许可要先在 `deny.toml` 里允许，再加进 `about.toml` 的 `accepted`；只出现在某个 crate 捆绑的代码里、cargo-deny 看不到的（比如 freetype-sys 里 FreeType 的 FTL），写进那个 crate 自己的 `accepted`。

## 代码约定

- **和具体产品无关。** neo-ui 只能依赖自己的 crate，代码、文案、测试里都不能出现 Minecraft 相关的词，正式代码和文案里也不写 NeoCraft、NeoMC 这些产品名；产品相关的内容（品牌、联系方式、主题目录）由应用传进来。护栏脚本的 `ui-layer` 和 `product-name` 检查会拦住越界的改动。
- **控件的数值取自 `neo-look`**：高度、圆角、字号、动效时长都是变量，不写字面量。
- **`neo-runtime`、`neo-media` 禁止 `unsafe`。** 确实需要 `unsafe` 的平台代码放在 `neo-desktop` 里，每处都写清楚为什么安全。
- **正式代码不用 `unwrap()` 和 `panic!`**（测试里可以）。
- **改了公开接口**，同时改好展示程序里的示例，并在 pull request 里写清楚用到它的代码要怎么改。neo-ui 还在 0.1，接口可以变，但要让用的人知道怎么跟上。

## 界面文字

- 所有界面文字写在各 crate 的 `locales/` 目录里（比如 `crates/ui/locales/ui.yml`），`zh-CN` 和 `en` 两种都要写。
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
