{
    let target = if self.warm { cx.theme().danger } else { cx.theme().primary };
    let colour = transition_color("swatch", target, SLOW, window, cx);
    h_flex()
        .items_center()
        .gap_4()
        .child(div().size_12().rounded(radius_lg(cx)).bg(colour))
        .child(
            Button::new("swap-colour")
                .outline()
                .small()
                .label(say!("sample_text.colour_transition.swap"))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.warm = !this.warm;
                    cx.notify();
                })),
        )
}
