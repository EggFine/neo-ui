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
            .item(BackstageItem::page("open", say!("sample_text.ribbon_backstage.open")).icon(IconName::FolderOpen))
            .item(BackstageItem::page("info", say!("sample_text.ribbon_backstage.info")).icon(IconName::Info))
            .item(
                BackstageItem::command(
                    "save",
                    say!("sample_text.ribbon_backstage.save"),
                    cx.listener(|this, _, _, cx| {
                        this.ribbon_said = say!("sample_text.ribbon_backstage.saved").into();
                        cx.notify();
                    }),
                )
                .icon(IconName::Save)
                .tooltip(with_shortcut(say!("sample_text.ribbon_backstage.save"), "Ctrl+S")),
            )
            .separator()
            .item(BackstageItem::page("export", say!("sample_text.ribbon_backstage.export")).icon(IconName::FileOutput))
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
                    .child(say!("sample_text.ribbon_backstage.recent"))
                    .child(Button::new("demo-browse").outline().icon(IconName::FolderOpen).label(say!("sample_text.ribbon_backstage.browse")))
                    .into_any_element(),
                "info" => div().child(say!("sample_text.ribbon_backstage.properties")).into_any_element(),
                _ => Button::new("demo-pdf").primary().label(say!("sample_text.ribbon_backstage.pdf")).into_any_element(),
            })
            .into_any_element()
    } else {
        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child(say!("sample_text.ribbon_backstage.document"))
            .child(
                Button::new("demo-backstage-open")
                    .outline()
                    .label(say!("sample_text.ribbon_backstage.file"))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.backstage_open = true;
                        window.focus(&this.backstage_focus, cx);
                        cx.notify();
                    })),
            )
            .into_any_element()
    })
