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
            .label(say!("sample_text.button_caret_copy.new"))
            .caret()
            .dropdown_menu(|menu, _, _| {
                menu.item(MenuItem::new(say!("sample_text.button_caret_copy.document")))
                    .item(MenuItem::new(say!("sample_text.button_caret_copy.sheet")))
                    .item(MenuItem::new(say!("sample_text.button_caret_copy.slides")))
            }),
    )
    // It copies, then says so for a moment.
    .child(CopyButton::new("copy-invite", "NEO-UI-2026").tooltip(say!("sample_text.button_caret_copy.copy_invite")))
    .child(
        CopyButton::new("copy-version", "neo-ui Gallery 0.1.1")
            .outline()
            .label(say!("sample_text.button_caret_copy.copy_version")),
    )
