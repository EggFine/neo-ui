h_flex().flex_wrap().gap_4().children(
    [
        ("background", cx.theme().background),
        ("card", neo_look::card(cx)),
        ("muted", cx.theme().muted),
        ("border", cx.theme().border),
        ("primary", cx.theme().primary),
        ("secondary", cx.theme().secondary),
        ("danger", cx.theme().danger),
        ("warning", neo_look::warning(cx)),
        ("success", cx.theme().success),
    ]
    .map(|(name, colour)| {
        v_flex()
            .gap_1()
            .child(
                div()
                    .size_12()
                    .rounded(radius_lg(cx))
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(colour),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(cx.theme().muted_foreground)
                    .child(name),
            )
    }),
)
