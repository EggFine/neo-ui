{
    let view = cx.weak_entity();
    let named = self.font_sizes.clone();
    ComboBox::new("font-size", self.font_size.clone())
        .suggestions(self.font_sizes.clone())
        .numeric(true)
        .size(SelectSize::Compact)
        .accessibility_label("字号")
        .on_commit(move |text, _, cx| {
            let text = text.trim();
            let fits = named.iter().any(|size| size.as_ref() == text)
                || text.parse::<f32>().is_ok_and(|size| (1. ..=409.).contains(&size));
            if !fits {
                return Err("请输入 1 到 409 之间的数字".into());
            }
            view.update(cx, |this, cx| {
                this.font_size = text.to_string().into();
                cx.notify();
            })
            .ok();
            Ok(())
        })
        .w(rems(5.))
}
