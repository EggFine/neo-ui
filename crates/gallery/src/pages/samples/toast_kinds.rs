// Pushed onto the window: they show at its top right.
h_flex()
    .flex_wrap()
    .gap_2()
    .child(
        Button::new("toast-success")
            .label(say!("sample_text.toast_kinds.success"))
            .on_click(|_, window, cx| {
                Toast::success(say!("sample_text.toast_kinds.saved")).show(window, cx);
            }),
    )
    .child(
        Button::new("toast-info")
            .label(say!("sample_text.toast_kinds.info"))
            .on_click(|_, window, cx| {
                Toast::info(say!("sample_text.toast_kinds.updates")).show(window, cx);
            }),
    )
    .child(
        Button::new("toast-warning")
            .label(say!("sample_text.toast_kinds.warning"))
            .on_click(|_, window, cx| {
                Toast::warning(say!("sample_text.toast_kinds.not_copied")).show(window, cx);
            }),
    )
    .child(
        Button::new("toast-error")
            .label(say!("sample_text.toast_kinds.error"))
            .on_click(|_, window, cx| {
                Toast::error(say!("sample_text.toast_kinds.disk"))
                    .title(say!("sample_text.toast_kinds.not_exported"))
                    .show(window, cx);
            }),
    )
