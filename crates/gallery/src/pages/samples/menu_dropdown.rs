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
        menu.accessibility_label("季度报告.docx")
            .item(
                MenuItem::new("打开")
                    .icon(IconName::FolderOpen)
                    .hint("双击")
                    .on_click(did("打开")),
            )
            .item(
                MenuItem::new("导出")
                    .icon(IconName::Download)
                    .description("存成 PDF 或纯文本")
                    .on_click(did("导出")),
            )
            .item(MenuItem::new("共享").icon(IconName::Share2).disabled(true))
            .separator()
            .item(
                MenuItem::new("删除")
                    .icon(IconName::Trash)
                    .danger()
                    .on_click(did("删除")),
            )
    };
    h_flex()
        .items_center()
        .gap_3()
        .child("季度报告.docx")
        .child(
            more_button("report-more")
                .small()
                .dropdown_menu_with_anchor(Anchor::TopRight, menu),
        )
        .child(
            div()
                .text_color(cx.theme().muted_foreground)
                .child(format!("上次选的：{}", self.menu_said)),
        )
}
