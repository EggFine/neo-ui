v_flex().w(rems(26.)).child(
    field()
        .horizontal()
        .label("无线网络")
        .description("连接附近的网络")
        .control(
            Switch::new("wifi-field")
                .checked(self.wifi)
                .on_click(cx.listener(|this, on: &bool, _, cx| {
                    this.wifi = *on;
                    cx.notify();
                })),
        ),
)
