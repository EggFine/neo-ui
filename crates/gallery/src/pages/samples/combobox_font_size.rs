{
    let view = cx.weak_entity();
    let named = self.font_sizes.clone();
    ComboBox::new("font-size", self.font_size.clone())
        .suggestions(self.font_sizes.clone())
        .numeric(true)
        .size(SelectSize::Compact)
        .accessibility_label(say!("sample_text.combobox_font_size.size"))
        .on_commit(move |text, _, cx| {
            let text = text.trim();
            let fits = named.iter().any(|size| size.as_ref() == text)
                || text.parse::<f32>().is_ok_and(|size| (1. ..=409.).contains(&size));
            if !fits {
                return Err(say!("sample_text.combobox_font_size.range").into());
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
