<div align="center">

<img src="crates/gallery/assets/icon.png" alt="" width="96">

# neo-ui

**建在 GPUI Kit 上的 Rust 桌面界面层**

控件 | 主题 | 应用外壳 | 桌面集成 | 中英双语

<br>

<a href="https://github.com/EggFine/neo-ui/releases"><img src="https://img.shields.io/github/v/release/EggFine/neo-ui?display_name=tag&style=flat-square&labelColor=0C1D26&color=3DD5FF&label=Gallery" alt="Gallery release"></a>
<a href="https://github.com/EggFine/neo-ui/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/EggFine/neo-ui/ci.yml?branch=main&style=flat-square&labelColor=0C1D26&label=CI" alt="CI"></a>
<br>
<img src="https://img.shields.io/badge/Rust-1.100-5FDFCB?style=flat-square&labelColor=0C1D26&logo=rust&logoColor=white" alt="Rust 1.100">
<img src="https://img.shields.io/badge/GPUI%20Kit-1.1-A3EA6E?style=flat-square&labelColor=0C1D26" alt="GPUI Kit 1.1">
<img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-8CE6FF?style=flat-square&labelColor=0C1D26" alt="Windows | macOS | Linux">
<a href="COMMERCIAL.md"><img src="https://img.shields.io/badge/License-GPL--3.0%20%7C%20Commercial-8FA6AE?style=flat-square&labelColor=0C1D26" alt="GPL-3.0 | Commercial"></a>

<br>
<br>

**简体中文** | [English](README.en.md)

[亮点](#亮点) &emsp; [组件展示](#组件展示) &emsp; [包含什么](#包含什么) &emsp; [快速开始](#快速开始) &emsp; [AI 助手](#配合-ai-编程助手使用) &emsp; [开发](#开发) &emsp; [许可证](#许可证)

</div>

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.webp">
  <img src="docs/images/hero-light.webp" alt="neo-ui Gallery 的按钮页：左侧是分组导航，右侧是六种按钮样式和画出它们的代码" width="100%">
</picture>

<p align="center"><sub>附带的组件展示程序 neo-ui Gallery，截图随 GitHub 的明暗主题切换</sub></p>

> [!NOTE]
> neo-ui 还在早期（0.1），接口还会调整。用的时候请钉住具体的提交。

## 亮点

- **一个 Look 管全部外观**：明暗（含纯黑）、强调色、底色、四档圆角、界面大小、列表密度、字体和动效都由同一个 `Look` 决定。换一个，所有控件跟着变。自带 5 套主题预设，主题可以存成 `.neotheme.json`。
- **常用控件齐全**：按钮、开关、勾选框、分段选择、滑块、颜色选择、输入框、搜索框、下拉选择、页签、菜单、提示、浮层、进度条、标签、通知、对话框、加载圈、骨架屏、空状态与错误、保存条、确认框、表单字段、折叠区。
- **现成的应用外壳**：标题栏、设置页侧栏与页头、外观设置面板、“关于”页、详情页头、欢迎横幅、指标条、迷你折线图和任务行。
- **桌面集成**：单实例与进程间通信、托盘、Mica 等窗口效果、快捷方式、崩溃弹窗，以及在 `build.rs` 里生成 Windows 资源（图标、版本信息、清单）。
- **中英双语**：通用文案都有中文和英文，文件大小、速度、下载量这类数字也按语言格式化。
- **有分寸的动效**：换页进场、侧栏收起成图标栏、从点击处圆形扩散的主题切换、浮层进出，悬停、按下、展开和滚动也都带缓动。`Motion` 可以整体调低或关掉。

## 组件展示

`neo-gallery` 是仓库自带的展示程序，思路和 WinUI 3 Gallery 一样：每页讲一个组件，上面是实时效果，下面是画出它的代码，可以一键复制。外观、主题、明暗和语言都能在程序里随时切换。

<table>
  <tr>
    <td width="50%"><img src="docs/images/appearance.webp" alt="外观与主题页：五套主题预设和自定义主题的卡片"><br><sub>外观与主题：改任何一项，整个程序跟着变</sub></td>
    <td width="50%"><img src="docs/images/metrics-dark.webp" alt="指标与任务页，深色：处理器、内存和在线人数的指标条"><br><sub>指标与任务（深色）</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/headers.webp" alt="页头与横幅页：带状态、版本和操作按钮的详情页头"><br><sub>页头与横幅</sub></td>
    <td width="50%"><img src="docs/images/toggles-dark.webp" alt="开关与勾选框页，深色：三个开关和它们的代码"><br><sub>开关与勾选框（深色）</sub></td>
  </tr>
</table>

到 [Releases](https://github.com/EggFine/neo-ui/releases) 下载 Windows x64、macOS（Apple 芯片）和 Linux x64 的打包版，或者从源码运行：

```bash
cargo run -p neo-gallery
cargo run -p neo-gallery -- --lang=en --dark --page=button
```

## 包含什么

| crate | 内容 |
| :-- | :-- |
| `neo-ui` | 控件、设置页和“关于”页的骨架、标题栏等窗口外壳组件、数字格式化 |
| `neo-look` | 主题和设计变量：明暗、强调色、底色、圆角、界面大小、列表密度、字体、动效，以及可替换的主题目录 |
| `neo-desktop` | 桌面集成：单实例与进程间通信、托盘、窗口效果、快捷方式、崩溃弹窗 |
| `neo-runtime` | GPUI 和 Tokio 之间的桥接、异步任务工具 |
| `neo-media` | 图片解码限额、缓存和延迟释放 |
| `neo-i18n` | 中英文通用词典和各 crate 共用的文案宏 |
| `neo-winres` | 在 `build.rs` 里生成 Windows 资源 |
| `neo-gallery` | 组件展示程序 |
| `neo-ui-mcp` | 给 AI 编程助手用的 neo-ui：MCP 服务器，以及生成它的目录、Agent Skill 和 `llms.txt` 的工具 |

## 快速开始

**1. 加上依赖。** neo-ui 还没有发到 crates.io，从 GitHub 引用并钉住提交：

```toml
[dependencies]
gpui-kit = { version = "1.1.0", default-features = false, features = ["gpui-fast", "component", "assets"] }
neo-ui = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
neo-look = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
neo-i18n = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
```

neo-ui 建在 GPUI Kit 的 gpui-fast 后端上：关掉默认特性再选上 `gpui-fast`，不然还会多编一套默认的 GPUI 后端。

**2. 启动应用，放一个控件：**

```rust
use gpui_kit::*;
use neo_look::{Look, Mode};
use neo_ui::Button;

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p_6().child(Button::new("hello").primary().label("你好"))
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            neo_i18n::set_locale("zh-CN");
            neo_look::choose(Look::default().with_mode(Mode::Light), cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Hello))
                .detach();
        });
}
```

**3. 换个外观**，所有控件跟着变：

```rust
let look = neo_look::chosen(cx).with_mode(Mode::Dark).with_accent(Accent::Sky);
neo_look::choose(look, cx);
```

每个控件的更多用法都在组件展示程序里，代码可以直接复制。

## 配合 AI 编程助手使用

neo-ui 用三种方式把自己讲给编程助手听，都由 `neo-ui-mcp` 从源码生成，并在 CI 里检查，所以和代码说的一致。

**MCP 服务器。** `neo-ui-mcp` 通过 stdio 提供查询工具（`search`、`list_components`、`get_component`、`get_example`、`get_theme_tokens`、`get_guide`、`get_migration`），同样的内容也作为 `neo-ui://` 资源提供。它只读、离线可用：目录编译进了程序，所以讲的是构建它的那个提交。在仓库里装一次：

```bash
cargo install --path crates/mcp     # 把 neo-ui-mcp 装进 PATH，不会编译 GPUI
```

然后加到助手里。Claude Code：

```bash
claude mcp add neo-ui -- neo-ui-mcp
```

Cursor（`.cursor/mcp.json`）和 Claude Code 的项目文件（`.mcp.json`）：

```json
{ "mcpServers": { "neo-ui": { "command": "neo-ui-mcp" } } }
```

VS Code（`.vscode/mcp.json`）：

```json
{ "servers": { "neo-ui": { "type": "stdio", "command": "neo-ui-mcp" } } }
```

不安装、直接从仓库运行的话，命令写 `cargo`，参数写 `["run", "--quiet", "--manifest-path", "/path/to/neo-ui/Cargo.toml", "-p", "neo-ui-mcp"]`。

**Agent Skill。** [`skills/neo-ui/`](skills/neo-ui/SKILL.md) 按 [Agent Skills](https://agentskills.io) 格式编写：把这个文件夹复制或链接到助手的 skills 目录（Claude Code 是 `~/.claude/skills/neo-ui` 或项目里的 `.claude/skills/neo-ui`）。

**llms.txt。** [`llms.txt`](llms.txt) 列出可读的内容，[`llms-full.txt`](llms-full.txt) 把它们放在一个文件里。[`AGENTS.md`](AGENTS.md) 写给修改 neo-ui 本身的助手。

## 开发

需要 Rust 1.100（`rust-toolchain.toml` 会自动选中）。Windows 上还需要 MSVC 和 Windows SDK；如果 SDK 没有登记在注册表里，把 `GPUI_FXC_PATH` 设成 SDK 里 `fxc.exe` 的完整路径。macOS 上需要 Xcode，构建时要用它的 Metal 编译器。Linux 需要的系统库列在[贡献指南](CONTRIBUTING.md#开发环境)里。

```bash
cargo clippy --no-deps --workspace --all-targets -- -D warnings
cargo test --workspace
python scripts/check-guardrails.py --all-strict
```

贡献之前请看[贡献指南](CONTRIBUTING.md)和[架构说明](docs/ARCHITECTURE.md)。提交 pull request 前需要同意[贡献者许可协议](CLA.md)。

打一个 `gallery-v<版本>` 标签，[发版工作流](.github/workflows/gallery-release.yml)就会在三个平台上打包组件展示程序，并发布到 Releases。

## 许可证

neo-ui 采用双重授权：

- **开源**：[GPL-3.0-only](LICENSE)。免费，商用也可以，前提是用到 neo-ui 的软件也按 GPL-3.0 开源发布。
- **商业授权**：要在闭源软件里使用，或者不想按 GPL-3.0 公开源码，需要向 EggFine 购买商业授权。

哪些情况需要商业授权、怎么联系，见[授权方式](COMMERCIAL.md)。“NeoCraft”“NeoServer”“NeoMC”这些名称和图标不在任何一种授权范围内。
