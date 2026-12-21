h_flex().child(
    Popover::new("view-options")
        .title("显示")
        .trigger(
            Button::new("view-options-trigger")
                .outline()
                .small()
                .icon(IconName::SlidersHorizontal)
                .label("显示"),
        )
        .child(
            v_flex()
                .w(rems(14.))
                .gap_3()
                .child(
                    Switch::new("show-hidden")
                        .label("显示隐藏的文件")
                        .checked(self.popover_hidden)
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.popover_hidden = *on;
                            cx.notify();
                        })),
                )
                .child(
                    Switch::new("show-sizes")
                        .label("显示文件大小")
                        .checked(self.popover_sizes)
                        .on_click(cx.listener(|this, on: &bool, _, cx| {
                            this.popover_sizes = *on;
                            cx.notify();
                        })),
                ),
        ),
)
