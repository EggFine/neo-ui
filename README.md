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

## 和具体产品无关 / App-agnostic

neo-ui 只依赖自己的 crate，代码、文案和测试里都不出现 Minecraft 或任何具体产品的内容。品牌、联系方式、主题目录这类东西由应用传进来，比如“关于”页的 `NeoAboutProduct`、主题的 `install_theme_catalog`。`scripts/check-guardrails.py` 会检查这一点。

neo-ui depends only on its own crates, and neither its code, its strings nor its tests mention Minecraft or any particular product. Branding, contacts and theme catalogs come from the app, for example through `NeoAboutProduct` on the About page and `install_theme_catalog` for themes. `scripts/check-guardrails.py` checks this.

## 用法 / Usage

```toml
[dependencies]
neo-ui = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
neo-look = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
```

接口还在随 NeoCraft 和 NeoServer 一起演进，请钉住具体的提交。

The API still evolves together with NeoCraft and NeoServer, so pin a commit.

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
