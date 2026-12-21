# 架构说明

neo-ui 是 NeoCraft 和 NeoServer 共用的界面层，7 个库 crate 和组件展示程序都和具体产品无关：不依赖任何 Minecraft 的 crate，代码、文案和测试里也不出现 Minecraft 相关的词（由 `scripts/check-guardrails.py --all-strict` 的 `ui-layer` 检查）。

## 四个仓库

四个仓库之间只有单向依赖：

```
neo-ui  ←  neo-mc-kit  ←  NeoCraft
                       ←  NeoServer
```

- [neo-ui](https://github.com/EggFine/neo-ui)：和具体产品无关的界面层，不依赖任何人。
- [neo-mc-kit](https://github.com/EggFine/neo-mc-kit)：两个产品共用的 Minecraft 部分，只依赖 neo-ui。
- [NeoCraft](https://github.com/EggFine/NeoCraft) 和 [NeoServer](https://github.com/EggFine/NeoServer)：两个产品，各自依赖上面两个仓库，彼此互不依赖。

产品仓库在 `Cargo.toml` 里把 neo-ui 和 neo-mc-kit 钉在具体的提交上；本机同时改几个仓库时，用 `scripts/neo-deps.py link` 改成直接引用旁边的目录。

## 产品内容从哪里来

框架只提供机制，具体内容由应用传进来：

- **主题目录**：`neo-look` 自带 5 套通用预设和“自定义”卡片，应用可以用 `install_theme_catalog` 换成自己的目录。
- **“关于”页**：网站、联系方式、法律声明和许可证链接都是 `NeoAboutProduct` 的参数。
- **文案**：`neo-i18n` 只放通用文字（`common.*`），产品自己的词典由各自的 crate 提供。

## crate（7 个库，加一个展示程序）

| crate | 职责 |
| --- | --- |
| `neo-ui` | 自研基础控件、数字格式化（`neo_ui::format`）、防抖常量、窗口外壳组件（`neo_chrome`、`neo_settings`），以及应用外壳共用的动效：`MotionStage`（换页、换页签的进场）、`SidebarFold`（侧栏收起成图标栏）、`OverlayPhase` 和 `OverlayMotion`（命令面板这类浮层的进出）、`ThemeReveal`（从点击处圆形扩散的主题切换，配合 Windows 原生背景材质的时序）。截屏用 `neo_desktop::still` |
| `neo-look` | 视觉与主题唯一真源：7 套内置主题预设、`.neotheme.json` 读写协议、统一 `BACKDROP_BLUR` 范围、OKLCH 配色、明暗/纯黑、强调色与底色、界面大小（rem）、四档圆角、列表密度、字体、动效档位、封面取色 |
| `neo-desktop` | 参数化 `AppIdentity` 的跨平台桌面集成（类型安全 `windows = "0.62"` 单实例 IPC、托盘、DWM/`ITaskbarList3`、窗口截帧、快捷方式、崩溃弹窗） |
| `neo-runtime` | `#![forbid(unsafe_code)]` 共享 `TokioBridge`、`settled` 异步解包、`TaskControlHandle`、有界批处理 `EventPump`、`SeqGuard`/`KeyedSeqGuard`、无毒锁与跨平台进程/文件名工具 |
| `neo-media` | `#![forbid(unsafe_code)]` 共享图片解码限额、96×96 高斯光晕光栅化、`O(1)` `BoundedLru`、`StaleImageQueue` 延迟 VRAM 释放队列与防 SSRF 可热换代理 `HttpImageCache` |
| `neo-i18n` | Neo 系列共享国际化字典（`common.yml`）、唯一 `define_crate_text_macro!` 宏生成器、语言切换辅助与统一品牌 URL 常量 |
| `neo-winres` | 双端共享 `build.rs` Windows `.rc`/`.res`/Manifest 资源生成辅助（自动探测 Windows SDK，零个人本机路径） |
| `neo-gallery` | 组件展示程序（可执行文件，不给别的 crate 依赖）：每页一个组件，示例放在 `src/pages/samples/` 下，一个文件一个表达式，页面用 `include!` 运行、用 `include_str!` 显示，所以屏幕上的代码就是画出示例的代码；发版走 `.github/workflows/gallery-release.yml`，打 `gallery-v<版本>` 标签即发布到 Releases |
