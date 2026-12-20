neo-ui Gallery 把 neo-ui 的每个控件和外壳组件实时摆出来，下面附着画出它的代码，可以直接复制。外观、主题、明暗和语言都能在程序里随时切换。

neo-ui Gallery shows every control and shell piece of neo-ui live, with the code that draws it underneath, ready to copy. The look, the theme, light or dark and the language can all be switched inside it.

| 系统 / System | 文件 / File |
| --- | --- |
| Windows 10/11 x64 | `neo-gallery-*-windows-x64.zip`：解压后运行 `neo-gallery.exe` / unzip and run `neo-gallery.exe` |
| macOS 12+ (Apple silicon) | `neo-gallery-*-macos-arm64.zip`：解压后打开 `neo-ui Gallery.app` / unzip and open `neo-ui Gallery.app` |
| Linux x64 | `neo-gallery-*-linux-x64.tar.gz`：解压后运行 `neo-gallery` / extract and run `neo-gallery` |

- macOS 版没有公证。第一次打开时请右键点应用，选“打开”。The macOS build is not notarised: the first time, right-click the app and choose Open.
- Linux 版需要系统里有 Vulkan、Wayland 或 X11，以及 fontconfig。The Linux build needs Vulkan, Wayland or X11, and fontconfig.
- 命令行参数 / Options：`--lang=zh-CN|en`、`--dark`、`--light`、`--page=<id>`（比如 `button`）。
