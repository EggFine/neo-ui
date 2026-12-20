# gpui-fast-windows 0.1.23, patched

This is the published `gpui-fast-windows` 0.1.23 from crates.io (Apache-2.0,
see `LICENSE`), with one upstream fix applied on top:

- longbridge/gpui-fast#268, "windows: Avoid lost VSync wakeup when a window is
  not presentable" (merge commit `6b5c9c0518f538cc9694e17607761141287e37fb`).
  The diff as merged is in `upstream-pr-268.diff`; it applies to this copy
  with a one-line offset and no other change.

Without it, a window on 0.1.23 draws three frames and then only repaints
when input arrives: `open_window` asks for a frame before the window is
shown, the VSync worker skips the window, and the pending request is never
cleared.

The workspaces use this copy through `[patch.crates-io]` in their root
`Cargo.toml`. Remove the folder and those entries once a gpui-fast release
after 0.1.23 is out, then run `cargo update -p gpui-fast-windows`.
