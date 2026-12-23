h_flex().child(
    Popover::new("view-options")
        .title(say!("sample_text.popover_basic.view"))
        .trigger(
            Button::new("view-options-trigger")
                .outline()
                .small()
                .icon(IconName::SlidersHorizontal)
                .label(say!("sample_text.popover_basic.view")),
        )
        .child(
            v_flex()
                .w(rems(14.))
                .gap_3()
                .child(
                    Switch::new("show-hidden")
                        .label(say!("sample_text.popover_basic.hidden"))
                        .checked(self.popover_hidden)
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.popover_hidden = *on;
                            cx.notify();
                        })),
                )
                .child(
                    Switch::new("show-sizes")
                        .label(say!("sample_text.popover_basic.sizes"))
                        .checked(self.popover_sizes)
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.popover_sizes = *on;
                            cx.notify();
                        })),
                ),
        ),
)
