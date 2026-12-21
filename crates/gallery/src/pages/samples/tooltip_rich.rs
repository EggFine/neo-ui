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
    .child("节点在线")
    .tooltip(|window, cx| {
        Tooltip::element(|_, cx| {
            v_flex()
                .py_1()
                .gap_0p5()
                .child(div().font_weight(FontWeight::MEDIUM).child("3 / 20 人在线"))
                .child(
                    div()
                        .text_size(CAPTION)
                        .text_color(cx.theme().muted_foreground)
                        .child("延迟 32 毫秒，已运行 6 小时"),
                )
        })
        .accessibility_label("3 / 20 人在线，延迟 32 毫秒，已运行 6 小时")
        .build(window, cx)
    })
