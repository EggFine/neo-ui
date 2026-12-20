h_flex().items_end().gap_3().children(
    [
        ("CONTROL_XS", CONTROL_XS),
        ("CONTROL_SM", CONTROL_SM),
        ("CONTROL", CONTROL),
        ("CONTROL_LG", CONTROL_LG),
    ]
    .map(|(name, height)| {
        h_flex()
            .h(height)
            .px_3()
            .rounded(radius_md(cx))
            .border_1()
            .border_color(cx.theme().border)
            .text_xs()
            .child(name)
    }),
)
