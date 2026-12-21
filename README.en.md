<div align="center">

<img src="crates/gallery/assets/icon.png" alt="" width="96">

# neo-ui

**A desktop UI layer for Rust, built on GPUI Kit**

Controls | Themes | App shell | Desktop integration | Chinese and English

<br>

<a href="https://github.com/EggFine/neo-ui/releases"><img src="https://img.shields.io/github/v/release/EggFine/neo-ui?display_name=tag&style=flat-square&labelColor=0C1D26&color=3DD5FF&label=Gallery" alt="Gallery release"></a>
<a href="https://github.com/EggFine/neo-ui/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/EggFine/neo-ui/ci.yml?branch=main&style=flat-square&labelColor=0C1D26&label=CI" alt="CI"></a>
<br>
<img src="https://img.shields.io/badge/Rust-1.100-5FDFCB?style=flat-square&labelColor=0C1D26&logo=rust&logoColor=white" alt="Rust 1.100">
<img src="https://img.shields.io/badge/GPUI%20Kit-1.0-A3EA6E?style=flat-square&labelColor=0C1D26" alt="GPUI Kit 1.0">
<img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-8CE6FF?style=flat-square&labelColor=0C1D26" alt="Windows | macOS | Linux">
<a href="COMMERCIAL.md"><img src="https://img.shields.io/badge/License-GPL--3.0%20%7C%20Commercial-8FA6AE?style=flat-square&labelColor=0C1D26" alt="GPL-3.0 | Commercial"></a>

<br>
<br>

[简体中文](README.md) | **English**

[Highlights](#highlights) &emsp; [Gallery](#gallery) &emsp; [What is inside](#what-is-inside) &emsp; [Quick start](#quick-start) &emsp; [Development](#development) &emsp; [License](#license)

</div>

<br>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.webp">
  <img src="docs/images/hero-light.webp" alt="The Button page of neo-ui Gallery: grouped navigation on the left, six button variants and the code that draws them on the right" width="100%">
</picture>

<p align="center"><sub>neo-ui Gallery, the app that comes with neo-ui. The screenshot follows GitHub's light or dark theme.</sub></p>

> [!NOTE]
> neo-ui is at an early stage (0.1) and its interfaces still change. Pin a commit when you use it.

## Highlights

- **One Look for the whole appearance.** Light or dark (pure black included), the accent, the tone, four steps of roundness, the interface size, list density, the typeface and motion all come from a single `Look`. Choose another and every control follows. Five theme presets come with it, and a theme can be saved as a `.neotheme.json` file.
- **The everyday controls.** Buttons, switches, checkboxes, segmented choices, sliders, a colour picker, fields, a search field, selects, page tabs, progress bars, tags, empty and error states, a save bar, confirm dialogs, form fields and collapsible sections.
- **An app shell, ready made.** A title bar, a settings sidebar and header, the appearance settings panel, an About page, entity headers, a welcome banner, figure strips, sparklines and task rows.
- **Desktop integration.** Single instance with IPC, a tray icon, window effects such as Mica, shortcuts, a crash dialog, and Windows resources (icon, version info, manifest) from `build.rs`.
- **Chinese and English.** All shared wording comes in both, and sizes, speeds and download counts are written the way each language writes them.
- **Motion with restraint.** Pages that settle in, a sidebar that folds to a rail, a theme that opens in a circle from the click, overlays that ease in and out; hover, press, open and scroll ease too. `Motion` turns it down or off for the whole app.

## Gallery

`neo-gallery` comes with the repository and works like WinUI 3 Gallery: each page is about one piece, live at the top, with the code that draws it underneath and a button that copies it. The look, the theme, light or dark and the language can all be switched inside it.

<table>
  <tr>
    <td width="50%"><img src="docs/images/appearance.webp" alt="The Appearance page: cards for five theme presets and a custom theme"><br><sub>Appearance: change anything and the whole app follows</sub></td>
    <td width="50%"><img src="docs/images/metrics-dark.webp" alt="The Metrics page in dark: a strip of figures for CPU, memory and players online"><br><sub>Metrics and tasks, dark</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/headers.webp" alt="The Headers page: an entity header with its status, version and actions"><br><sub>Headers and banners</sub></td>
    <td width="50%"><img src="docs/images/home-en.webp" alt="The Home page in English: a card for every page of the gallery"><br><sub>Every page of the gallery, in English</sub></td>
  </tr>
</table>

Download it for Windows x64, macOS (Apple silicon) or Linux x64 from [Releases](https://github.com/EggFine/neo-ui/releases), or run it from source:

```bash
cargo run -p neo-gallery
cargo run -p neo-gallery -- --lang=en --dark --page=button
```

## What is inside

| crate | What it holds |
| :-- | :-- |
| `neo-ui` | The controls, scaffolding for settings and About pages, the title bar and other window chrome, number formatting |
| `neo-look` | Themes and design tokens: light and dark, accent, tone, roundness, size, density, typeface, motion, and a replaceable theme catalog |
| `neo-desktop` | Desktop integration: single instance and IPC, tray, window effects, shortcuts, crash dialog |
| `neo-runtime` | The bridge between GPUI and Tokio, async task helpers |
| `neo-media` | Image decoding limits, caches and deferred release |
| `neo-i18n` | The shared Chinese and English dictionary and the text macro every crate uses |
| `neo-winres` | Windows resources from `build.rs` |
| `neo-gallery` | The gallery app |

## Quick start

**1. Add the crates.** neo-ui is not on crates.io yet: take it from GitHub, pinned to a commit.

```toml
[dependencies]
gpui-kit = { version = "1.0.0", default-features = false, features = ["gpui-fast", "component", "assets"] }
neo-ui = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
neo-look = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
neo-i18n = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }

[patch.crates-io]
gpui-fast-windows = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
```

> [!IMPORTANT]
> On Windows, gpui-fast 0.1.23 (the one GPUI Kit 1.0.0 uses) stops redrawing a window on its own after three frames and then only repaints on input. Upstream has fixed it ([longbridge/gpui-fast#268](https://github.com/longbridge/gpui-fast/pull/268)) but not released it yet. Until it does, the last line swaps in the fixed copy neo-ui carries. Cargo ignores the `[patch]` sections of dependencies, so the line has to be in your app's own root `Cargo.toml`. Remove it once the next gpui-fast release is out.

**2. Start the app and put a control in it:**

```rust
use gpui_kit::*;
use neo_look::{Look, Mode};
use neo_ui::Button;

struct Hello;

impl Render for Hello {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().p_6().child(Button::new("hello").primary().label("Hello"))
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            gpui_kit::init(cx);
            neo_i18n::set_locale("en");
            neo_look::choose(Look::default().with_mode(Mode::Light), cx);
            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| cx.new(|_| Hello))
                .detach();
        });
}
```

**3. Change the look**, and every control follows:

```rust
let look = neo_look::chosen(cx).with_mode(Mode::Dark).with_accent(Accent::Sky);
neo_look::choose(look, cx);
```

The gallery shows every control in more ways, with code you can copy as it is.

## Development

You need Rust 1.100, which `rust-toolchain.toml` selects. On Windows you also need MSVC and the Windows SDK; if the SDK is not registered, set `GPUI_FXC_PATH` to the full path of its `fxc.exe`. The system libraries Linux needs are in the [CI workflow](.github/workflows/ci.yml).

```bash
cargo clippy --no-deps --workspace --all-targets -- -D warnings
cargo test --workspace
python scripts/check-guardrails.py --all-strict
```

Before contributing, read the [contributing guide](CONTRIBUTING.md) and the [architecture notes](docs/ARCHITECTURE.md) (both in Chinese). Pull requests need agreement to the [Contributor License Agreement](CLA.md).

A `gallery-v<version>` tag makes the [release workflow](.github/workflows/gallery-release.yml) package the gallery for all three platforms and publish it on Releases.

## License

neo-ui is dual-licensed:

- **Open source**: [GPL-3.0-only](LICENSE). Free, commercial use included, as long as the software that uses neo-ui is also released under GPL-3.0.
- **Commercial**: to use it in closed-source software, or without publishing your source under GPL-3.0, buy a commercial license from EggFine.

[Licensing](COMMERCIAL.md) says when a commercial license is needed and how to ask for one. The names "NeoCraft", "NeoServer" and "NeoMC" and their icons are licensed under neither.

`vendor/gpui-fast-windows` is code from [longbridge/gpui-fast](https://github.com/longbridge/gpui-fast) under Apache-2.0; see its `LICENSE` and `PATCHED.md`.
