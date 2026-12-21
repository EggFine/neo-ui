div()
    .id("publish-wrap")
    .flex()
    .tooltip(|window, cx| {
        Tooltip::new("先保存才能发布")
            .shortcut("Ctrl+S")
            .build(window, cx)
    })
    .child(
        Button::new("publish")
            .primary()
            .label("发布")
            .disabled(true),
    )
