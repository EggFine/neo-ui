Select::new("font-picker", self.fonts.clone())
    .selected(Some(self.font.clone()))
    .searchable(true)
    .size(SelectSize::Compact)
    .menu_width(rems(14.))
    .accessibility_label(say!("sample_text.select_fonts.font"))
    .on_change(cx.listener(|this, font: &SharedString, _, cx| {
        this.font = font.clone();
        cx.notify();
    }))
    .w(rems(10.))
