v_flex()
    .gap_3()
    .child(
        Switch::new("wifi")
            .label("无线网络")
            .checked(self.wifi)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.wifi = *on;
                cx.notify();
            })),
    )
    .child(
        Switch::new("airplane")
            .small()
            .label("飞行模式")
            .checked(self.airplane)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.airplane = *on;
                cx.notify();
            })),
    )
    .child(
        Switch::new("managed")
            .label("由管理员设置")
            .checked(true)
            .disabled(true),
    )
