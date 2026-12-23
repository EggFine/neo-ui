div().w(rems(22.)).border_1().border_color(cx.theme().border).child(
    Ribbon::new("narrow-ribbon")
        .tab(RibbonTab::new("home", say!("sample_text.ribbon_narrow.home")))
        .selected("home")
        .group(
            RibbonGroup::new("clipboard", say!("sample_text.ribbon_narrow.clipboard"))
                .icon(IconName::Clipboard)
                .child(RibbonButton::new("narrow-paste", IconName::ClipboardPaste, say!("sample_text.ribbon_narrow.paste"))),
        )
        .group(
            RibbonGroup::new("font", say!("sample_text.ribbon_narrow.font")).icon(IconName::Type).child(
                ribbon_rows()
                    .child(
                        ribbon_row().child(
                            Select::new("narrow-fruit", self.fruits.clone())
                                .selected(Some(self.fruit.clone()))
                                .size(SelectSize::Compact)
                                .accessibility_label(say!("sample_text.ribbon_narrow.fruit"))
                                .on_change(cx.listener(|this, fruit: &SharedString, _, cx| {
                                    this.fruit = fruit.clone();
                                    cx.notify();
                                }))
                                .w(rems(9.)),
                        ),
                    )
                    .child(
                        ribbon_row()
                            .child(Button::new("narrow-bold").ghost().compact().icon(IconName::Bold).tooltip(say!("sample_text.ribbon_narrow.bold")))
                            .child(Button::new("narrow-italic").ghost().compact().icon(IconName::Italic).tooltip(say!("sample_text.ribbon_narrow.italic"))),
                    ),
            ),
        )
        .group(
            RibbonGroup::new("editing", say!("sample_text.ribbon_narrow.editing"))
                .icon(IconName::Search)
                .child(RibbonButton::new("narrow-find", IconName::Search, say!("sample_text.ribbon_narrow.find")))
                .child(RibbonButton::new("narrow-replace", IconName::Replace, say!("sample_text.ribbon_narrow.replace"))),
        ),
)
