# neo-ui

[![CI](https://github.com/EggFine/neo-ui/actions/workflows/ci.yml/badge.svg)](https://github.com/EggFine/neo-ui/actions/workflows/ci.yml)
[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](LICENSE)

用 [GPUI Kit](https://github.com/longbridge/gpui-kit) 写桌面程序时的界面层：控件、主题、桌面集成和文案。[NeoCraft](https://github.com/EggFine/NeoCraft) 和 [NeoServer](https://github.com/EggFine/NeoServer) 的界面都建在它上面。

A desktop UI layer on [GPUI Kit](https://github.com/longbridge/gpui-kit): controls, theming, desktop integration and i18n. [NeoCraft](https://github.com/EggFine/NeoCraft) and [NeoServer](https://github.com/EggFine/NeoServer) are built on it.

## 包含什么 / What is inside

| crate | 中文 | English |
| --- | --- | --- |
| `neo-ui` | 控件（按钮、输入框、开关、分段选择、页签…）、设置页和“关于”页的骨架、窗口外壳组件 | Controls (buttons, inputs, switches, segmented choices, tabs…), settings and About page scaffolding, window chrome |
| `neo-look` | 主题和设计变量：明暗、强调色、底色、圆角、界面大小、列表密度、字体、动效，以及可替换的主题目录 | Theme and design tokens: light and dark, accent, tone, roundness, scale, density, typeface, motion, and a replaceable theme catalog |
| `neo-desktop` | 桌面集成：单实例与进程间通信、托盘、窗口效果、快捷方式、崩溃弹窗 | Desktop integration: single instance and IPC, tray, window effects, shortcuts, crash dialog |
| `neo-runtime` | GPUI 和 Tokio 之间的桥接、异步任务工具 | Bridge between GPUI and Tokio, async task helpers |
| `neo-media` | 图片解码限额、缓存和延迟释放 | Image decoding limits, caches and deferred release |
| `neo-i18n` | 中英文通用词典（`common.*`）和各 crate 共用的文案宏 | Shared Chinese and English dictionary (`common.*`) and the text macro every crate uses |
| `neo-winres` | 在 `build.rs` 里生成 Windows 资源（图标、版本信息、清单） | Windows resources from `build.rs` (icon, version info, manifest) |
| `neo-gallery` | 组件展示程序：每个控件和外壳组件的实时效果，以及画出它的代码 | The gallery app: every control and shell piece live, with the code that draws it |

## 组件展示 / Gallery

`neo-gallery` 把所有组件实时摆出来，每个示例下面就是画出它的代码，复制到自己的视图里就能用。外观、主题、明暗和语言都能在程序里切换。Windows、macOS 和 Linux 的打包版在 [Releases](https://github.com/EggFine/neo-ui/releases) 里，也可以从源码运行：

`neo-gallery` shows every piece live, each sample above the code that draws it, ready to copy into your own view. The look, the theme, light or dark and the language can all be switched inside it. Builds for Windows, macOS and Linux are on [Releases](https://github.com/EggFine/neo-ui/releases); or run it from source:

```bash
cargo run -p neo-gallery
cargo run -p neo-gallery -- --lang=en --dark --page=button
```

## 用法 / Usage

```toml
[dependencies]
neo-ui = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
neo-look = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
```

接口还在随 NeoCraft 和 NeoServer 一起演进，请钉住具体的提交。

The API still evolves together with NeoCraft and NeoServer, so pin a commit.

GPUI Kit 1.0.0 带的 gpui-fast 0.1.23 在 Windows 上有个问题：窗口画完 3 帧就不再自己刷新，之后只在有输入时才重画。上游已经修好（longbridge/gpui-fast#268），还没发版。在那之前，应用自己的根 `Cargo.toml` 里也要换上 neo-ui 带的补丁版，rev 和上面一致。Cargo 不会采用依赖包里的 `[patch]`，所以这一行得应用自己写：

On Windows, gpui-fast 0.1.23 (the one GPUI Kit 1.0.0 uses) stops redrawing a window on its own after three frames and then only repaints on input. Upstream has fixed it (longbridge/gpui-fast#268) but not released it yet. Until it does, put the patched copy neo-ui carries in your app's root `Cargo.toml` too, with the same rev; Cargo ignores `[patch]` sections of dependencies, so the app has to declare it:

```toml
[patch.crates-io]
gpui-fast-windows = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
```

gpui-fast 发下一版以后删掉这一段即可。Remove it once the next gpui-fast release is out.

## 开发 / Development

```bash
cargo clippy --no-deps --workspace --all-targets -- -D warnings
cargo test --workspace
python scripts/check-guardrails.py --all-strict
```

详见[贡献指南](CONTRIBUTING.md)和[架构说明](docs/ARCHITECTURE.md)。提交 pull request 前需要同意[贡献者许可协议](CLA.md)。

See the [contributing guide](CONTRIBUTING.md) and the [architecture notes](docs/ARCHITECTURE.md) (both in Chinese). Pull requests need agreement to the [Contributor License Agreement](CLA.md).

## 许可证 / License

[GPL-3.0-only](LICENSE)。“NeoCraft”“NeoServer”“NeoMC”这些名称和图标不在授权范围内。

[GPL-3.0-only](LICENSE). The names "NeoCraft", "NeoServer" and "NeoMC" and their icons are not licensed.

`vendor/gpui-fast-windows` 是 [longbridge/gpui-fast](https://github.com/longbridge/gpui-fast) 的代码，按 Apache-2.0 授权，见其中的 `LICENSE` 和 `PATCHED.md`。

`vendor/gpui-fast-windows` is code from [longbridge/gpui-fast](https://github.com/longbridge/gpui-fast) under Apache-2.0; see its `LICENSE` and `PATCHED.md`.
