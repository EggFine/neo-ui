v_flex()
    .gap_3()
    .child(
        Checkbox::new("agree")
            .label("我已阅读并同意")
            .checked(self.agree)
            .on_click(cx.listener(|this, checked: &bool, _, cx| {
                this.agree = *checked;
                cx.notify();
            })),
    )
    .child(Checkbox::new("locked").label("不能更改").checked(true).disabled(true))
