v_flex()
    .gap_3()
    .child(
        Switch::new("wifi")
            .label(say!("sample_text.switch_basic.wifi"))
            .checked(self.wifi)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.wifi = *on;
                cx.notify();
            })),
    )
    .child(
        Switch::new("airplane")
            .label(say!("sample_text.switch_basic.airplane"))
            .checked(self.airplane)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.airplane = *on;
                cx.notify();
            })),
    )
    .child(
        Switch::new("managed")
            .label(say!("sample_text.switch_basic.managed"))
            .checked(true)
            .disabled(true),
    )
