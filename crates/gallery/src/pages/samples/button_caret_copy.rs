h_flex()
    .items_center()
    .gap_2()
    // The arrow says it opens a menu. Small, as a copy button is, so that
    // the row keeps one height.
    .child(
        Button::new("new-menu")
            .outline()
            .small()
            .icon(IconName::Plus)
            .label("新建")
            .caret()
            .dropdown_menu(|menu, _, _| {
                menu.item(MenuItem::new("文档"))
                    .item(MenuItem::new("表格"))
                    .item(MenuItem::new("演示文稿"))
            }),
    )
    // It copies, then says so for a moment.
    .child(CopyButton::new("copy-invite", "NEO-UI-2026").tooltip("复制邀请码"))
    .child(
        CopyButton::new("copy-version", "neo-ui Gallery 0.1.1")
            .outline()
            .label("复制版本信息"),
    )
