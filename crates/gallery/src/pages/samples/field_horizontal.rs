v_flex().w(rems(26.)).child(
    field()
        .horizontal()
        .label(say!("sample_text.field_horizontal.wifi"))
        .description(say!("sample_text.field_horizontal.note"))
        .control(
            Switch::new("wifi-field")
                .checked(self.wifi)
                .on_click(cx.listener(|this, on: &bool, _, cx| {
                    this.wifi = *on;
                    cx.notify();
                })),
        ),
)
