v_flex()
    .gap_3()
    .child(
        Checkbox::new("agree")
            .label(say!("sample_text.checkbox_basic.agree"))
            .checked(self.agree)
            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                this.agree = *checked;
                cx.notify();
            })),
    )
    .child(Checkbox::new("locked").label(say!("sample_text.checkbox_basic.locked")).checked(true).disabled(true))
