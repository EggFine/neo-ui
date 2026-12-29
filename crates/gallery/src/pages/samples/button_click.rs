h_flex()
    .items_center()
    .gap_3()
    .child(
        Button::new("count")
            .primary()
            .label(say!("sample_text.button_click.click_me"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.clicks += 1;
                cx.notify();
            })),
    )
    .child(say!("sample_text.button_click.clicked", clicks = self.clicks))
