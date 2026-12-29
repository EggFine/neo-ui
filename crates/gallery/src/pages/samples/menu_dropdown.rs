{
    let view = cx.weak_entity();
    let did = move |what: &'static str| {
        let view = view.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            view.update(cx, |this, cx| {
                this.menu_said = what.into();
                cx.notify();
            })
            .ok();
        }
    };
    let menu = move |menu: Menu, _: &mut Window, _: &mut App| {
        menu.accessibility_label(say!("sample_text.menu_dropdown.file"))
            .item(
                MenuItem::new(say!("sample_text.menu_dropdown.open"))
                    .icon(IconName::FolderOpen)
                    .hint(say!("sample_text.menu_dropdown.double_click"))
                    .on_click(did(say!("sample_text.menu_dropdown.open"))),
            )
            .item(
                MenuItem::new(say!("sample_text.menu_dropdown.export"))
                    .icon(IconName::Download)
                    .description(say!("sample_text.menu_dropdown.export_note"))
                    .on_click(did(say!("sample_text.menu_dropdown.export"))),
            )
            .item(MenuItem::new(say!("sample_text.menu_dropdown.share")).icon(IconName::Share2).disabled(true))
            .separator()
            .item(
                MenuItem::new(say!("sample_text.menu_dropdown.delete"))
                    .icon(IconName::Trash)
                    .danger()
                    .on_click(did(say!("sample_text.menu_dropdown.delete"))),
            )
    };
    h_flex()
        .items_center()
        .gap_3()
        .child(say!("sample_text.menu_dropdown.file"))
        .child(
            more_button("report-more")
                .small()
                .dropdown_menu_with_anchor(Anchor::TopRight, menu),
        )
        .child(
            div()
                .text_color(cx.theme().muted_foreground)
                .child(say!("sample_text.menu_dropdown.last", said = self.menu_said)),
        )
}
