div()
    .id("node-status")
    .flex()
    .items_center()
    .gap_2()
    .child(
        div()
            .size(rems(0.5))
            .rounded(rems(0.25))
            .bg(cx.theme().success),
    )
    .child(say!("sample_text.tooltip_rich.online"))
    .tooltip(|window, cx| {
        Tooltip::element(|_, cx| {
            v_flex()
                .py_1()
                .gap_0p5()
                .child(div().font_weight(FontWeight::MEDIUM).child(say!("sample_text.tooltip_rich.people")))
                .child(
                    div()
                        .text_size(CAPTION)
                        .text_color(cx.theme().muted_foreground)
                        .child(say!("sample_text.tooltip_rich.details")),
                )
        })
        .accessibility_label(say!("sample_text.tooltip_rich.label"))
        .build(window, cx)
    })
