div().w(rems(22.)).border_1().border_color(cx.theme().border).child(
    Ribbon::new("narrow-ribbon")
        .tab(RibbonTab::new("home", "开始"))
        .selected("home")
        .group(
            RibbonGroup::new("clipboard", "剪贴板")
                .icon(IconName::Clipboard)
                .child(RibbonButton::new("narrow-paste", IconName::ClipboardPaste, "粘贴")),
        )
        .group(
            RibbonGroup::new("font", "字体").icon(IconName::Type).child(
                ribbon_rows()
                    .child(
                        ribbon_row().child(
                            Select::new("narrow-fruit", self.fruits.clone())
                                .selected(Some(self.fruit.clone()))
                                .size(SelectSize::Compact)
                                .accessibility_label("水果")
                                .on_change(cx.listener(|this, fruit: &SharedString, _, cx| {
                                    this.fruit = fruit.clone();
                                    cx.notify();
                                }))
                                .w(rems(9.)),
                        ),
                    )
                    .child(
                        ribbon_row()
                            .child(Button::new("narrow-bold").ghost().compact().icon(IconName::Bold).tooltip("加粗"))
                            .child(Button::new("narrow-italic").ghost().compact().icon(IconName::Italic).tooltip("倾斜")),
                    ),
            ),
        )
        .group(
            RibbonGroup::new("editing", "编辑")
                .icon(IconName::Search)
                .child(RibbonButton::new("narrow-find", IconName::Search, "查找"))
                .child(RibbonButton::new("narrow-replace", IconName::Replace, "替换")),
        ),
)
