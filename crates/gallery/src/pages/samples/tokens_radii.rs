h_flex().gap_4().children(
    [
        ("radius_sm", radius_sm(cx)),
        ("radius_md", radius_md(cx)),
        ("radius_lg", radius_lg(cx)),
        ("radius_xl", radius_xl(cx)),
    ]
    .map(|(name, radius)| {
        v_flex()
            .gap_1()
            .child(
                div()
                    .size_16()
                    .rounded(radius)
                    .bg(cx.theme().primary.opacity(0.18))
                    .border_1()
                    .border_color(cx.theme().primary),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(name),
            )
    }),
)
