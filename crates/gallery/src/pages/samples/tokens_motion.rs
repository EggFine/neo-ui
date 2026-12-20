h_flex().gap_3().children(
    [("FAST", FAST), ("BASE", BASE), ("SLOW", SLOW), ("SLOWER", SLOWER)].map(
        |(name, duration)| {
            v_flex()
                .px_3()
                .py_2()
                .rounded(radius_md(cx))
                .bg(cx.theme().muted)
                .child(div().text_xs().font_medium().child(name))
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("{} ms", duration.as_millis())),
                )
        },
    ),
)
