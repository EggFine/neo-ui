h_flex().child(
    Popover::new("rename-popover")
        .anchor(Anchor::TopRight)
        .title(say!("sample_text.popover_controlled.rename"))
        .open(self.popover_open)
        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
            this.popover_open = *open;
            cx.notify();
        }))
        .trigger(
            Button::new("rename-trigger")
                .outline()
                .small()
                .icon(IconName::Pencil)
                .label(say!("sample_text.popover_controlled.rename")),
        )
        .child(
            v_flex()
                .w(rems(16.))
                .gap_3()
                .child(Input::new(&self.name))
                .child(
                    h_flex()
                        .justify_end()
                        .gap_2()
                        .child(
                            Button::new("rename-cancel")
                                .ghost()
                                .small()
                                .label(say!("sample_text.popover_controlled.cancel"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.popover_open = false;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Button::new("rename-save")
                                .primary()
                                .small()
                                .label(say!("sample_text.popover_controlled.save"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.popover_open = false;
                                    cx.notify();
                                })),
                        ),
                ),
        ),
)
