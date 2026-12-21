div()
    .id("demo-backstage-frame")
    .w_full()
    .h(rems(22.))
    .border_1()
    .border_color(cx.theme().border)
    .rounded_md()
    .overflow_hidden()
    .child(if self.backstage_open {
        Backstage::new("demo-backstage")
            .focus(&self.backstage_focus)
            .item(BackstageItem::page("open", "打开").icon(IconName::FolderOpen))
            .item(BackstageItem::page("info", "信息").icon(IconName::Info))
            .item(
                BackstageItem::command(
                    "save",
                    "保存",
                    cx.listener(|this, _, _, cx| {
                        this.ribbon_said = "保存了".into();
                        cx.notify();
                    }),
                )
                .icon(IconName::Save)
                .tooltip(with_shortcut("保存", "Ctrl+S")),
            )
            .separator()
            .item(BackstageItem::page("export", "导出").icon(IconName::FileOutput))
            .selected(self.backstage_page.clone())
            .on_select(cx.listener(|this, page: &SharedString, _, cx| {
                this.backstage_page = page.clone();
                cx.notify();
            }))
            .on_back({
                let gallery = cx.entity().downgrade();
                move |_, cx| {
                    let _ = gallery.update(cx, |this, cx| {
                        this.backstage_open = false;
                        cx.notify();
                    });
                }
            })
            .child(match self.backstage_page.as_ref() {
                "open" => v_flex()
                    .gap_2()
                    .items_start()
                    .child("最近使用的文档")
                    .child(Button::new("demo-browse").outline().icon(IconName::FolderOpen).label("浏览…"))
                    .into_any_element(),
                "info" => div().child("文档的属性").into_any_element(),
                _ => Button::new("demo-pdf").primary().label("创建 PDF").into_any_element(),
            })
            .into_any_element()
    } else {
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child("文档")
            .child(
                Button::new("demo-backstage-open")
                    .outline()
                    .label("文件")
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.backstage_open = true;
                        window.focus(&this.backstage_focus, cx);
                        cx.notify();
                    })),
            )
            .into_any_element()
    })
