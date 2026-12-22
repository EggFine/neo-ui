# 架构说明

neo-ui 是 NeoCraft 和 NeoServer 共用的界面层，7 个库 crate 和组件展示程序都和具体产品无关：不依赖任何 Minecraft 的 crate，代码、文案和测试里也不出现 Minecraft 相关的词（由 `scripts/check-guardrails.py --all-strict` 的 `ui-layer` 检查）。

## 四个仓库

四个仓库之间只有单向依赖：

```
neo-ui  ←  neo-mc-kit  ←  NeoCraft
                       ←  NeoServer
```

- neo-ui（就是这个仓库）：和具体产品无关的界面层，不依赖另外三个仓库。
- neo-mc-kit：两个产品共用的 Minecraft 部分，只依赖 neo-ui。
- NeoCraft 和 NeoServer：两个产品，各自依赖上面两个仓库，彼此互不依赖。

除了 neo-ui，另外三个仓库还没有公开。它们在 `Cargo.toml` 里把 neo-ui 和 neo-mc-kit 钉在具体的提交上；本机同时改几个仓库时，用产品仓库里的 `scripts/neo-deps.py link` 改成直接引用旁边的目录。neo-ui 自己的改动不需要它们，在组件展示程序里就能看效果。

## 产品内容从哪里来

框架只提供机制，具体内容由应用传进来：

- **主题目录**：`neo-look` 自带 5 套通用预设和“自定义”卡片，应用可以用 `install_theme_catalog` 换成自己的目录。
- **“关于”页**：网站、联系方式、法律声明和许可证链接都由应用传给 `settings::About` 的各个设置项。
- **文案**：`neo-i18n` 只放通用文字（`common.*`），产品自己的词典由各自的 crate 提供。

## crate（7 个库，加组件展示程序和 MCP 工具）

| crate | 职责 |
| --- | --- |
| `neo-ui` | 自研基础控件、数字格式化（`neo_ui::format`）、防抖常量、窗口外壳组件（`chrome`、`settings`），以及应用外壳共用的动效：`MotionStage`（换页、换页签的进场）、`SidebarFold`（侧栏收起成图标栏）、`OverlayPhase` 和 `OverlayMotion`（命令面板这类浮层的进出）、`ThemeReveal`（从点击处圆形扩散的主题切换，配合 Windows 原生背景材质的时序）。`neo_ui::prelude` 一次引入常用的 trait 和控件，`menu`、`icon`、`input`、`motion`、`reveal`、`scroll`、`shortcut`、`focus` 按用途分组（根上的名字照旧都在）；`chrome` 里另有自绘标题栏的窗口用的 `chrome::window_options()` 和 `chrome::titlebar_options()`。0.1 的 `neo_chrome`、`neo_settings` 在 0.3 里已经删掉，最后四个悬停和排版函数由 `HoverRow` 和 `Appearance::extra_theme_group` 取代。截屏用 `neo_desktop::still` |
| `neo-look` | 视觉与主题唯一真源：5 套内置主题预设加“自定义”卡片（`DEFAULT_THEME_PRESETS`）、`.neotheme.json` 读写协议、统一 `BACKDROP_BLUR` 范围、OKLCH 配色、明暗/纯黑、强调色与底色、界面大小（rem）、四档圆角、列表密度、字体、动效档位、封面取色 |
| `neo-desktop` | 参数化 `AppIdentity` 的跨平台桌面集成（类型安全 `windows = "0.62"` 单实例 IPC、托盘、DWM/`ITaskbarList3`、窗口截帧、快捷方式、崩溃弹窗） |
| `neo-runtime` | `#![forbid(unsafe_code)]` 共享 `TokioBridge`、`settled` 异步解包、`TaskControlHandle`、有界批处理 `EventPump`、`SeqGuard`/`KeyedSeqGuard`、无毒锁与跨平台进程/文件名工具 |
| `neo-media` | `#![forbid(unsafe_code)]` 共享图片解码限额、96×96 高斯光晕光栅化、`O(1)` `BoundedLru`、`StaleImageQueue` 延迟 VRAM 释放队列与防 SSRF 可热换代理 `HttpImageCache` |
| `neo-i18n` | 通用的中英文词典（`common.yml`，键以 `common.` 开头，`neo_i18n::common` 里有常用词的取用函数）、生成各 crate 文案宏的 `define_crate_text_macro!`、语言常量与切换辅助 |
| `neo-winres` | 在应用的 `build.rs` 里生成 Windows 资源（`.rc`/`.res`、清单、图标），自动探测 Windows SDK，不写死本机路径 |
| `neo-ui-mcp` | 给 AI 编程助手用的 neo-ui（可执行文件，不给别的 crate 依赖，也不依赖它们，只读源码）：用 `syn` 从源码读出公开接口、展示程序的示例、`neo-look` 的设计变量、`ai/guides/` 的指南和 CHANGELOG 的迁移表，生成 `ai/catalog.json`、Agent Skill（`skills/neo-ui/`）和 `llms.txt`/`llms-full.txt`，`serve` 通过 MCP（官方 Rust SDK `rmcp`，stdio）提供同样的内容；CI 跑 `generate --check`，过时就失败 |
| `neo-gallery` | 组件展示程序（可执行文件，不给别的 crate 依赖）：每页一个组件，示例放在 `src/pages/samples/` 下，一个文件一个表达式，页面用 `include!` 运行、用 `include_str!` 显示，所以屏幕上的代码就是画出示例的代码；发版走 `.github/workflows/gallery-release.yml`，打 `gallery-v<版本>` 标签即发布到 Releases |
