div()
    .id("publish-wrap")
    .flex()
    .tooltip(|window, cx| {
        Tooltip::new(say!("sample_text.tooltip_shortcut.save_first"))
            .shortcut("Ctrl+S")
            .build(window, cx)
    })
    .child(
        Button::new("publish")
            .primary()
            .label(say!("sample_text.tooltip_shortcut.publish"))
            .disabled(true),
    )
