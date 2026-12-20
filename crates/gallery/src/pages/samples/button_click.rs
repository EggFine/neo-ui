h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("count")
            .primary()
            .label("点我")
            .on_click(cx.listener(|this, _, _, cx| {
                this.clicks += 1;
                cx.notify();
            })),
    )
    .child(format!("点了 {} 次", self.clicks))
