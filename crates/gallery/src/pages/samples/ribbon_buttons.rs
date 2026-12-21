h_flex()
    .items_start()
    .gap_6()
    .child(RibbonButton::new("big-picture", IconName::ImagePlus, "图片").tooltip("插入图片…"))
    .child(
        RibbonButton::new("big-margins", IconName::Proportions, "页边距")
            .caret()
            .dropdown_menu(|menu, _, _| {
                menu.item("常规")
                    .item("窄")
                    .separator()
                    .item("自定义页边距…")
            }),
    )
    .child(
        RibbonSplitButton::new("big-paste", IconName::ClipboardPaste, "粘贴")
            .large()
            .arrow_label("粘贴选项")
            .menu(|menu, _, _| {
                menu.item("保留源格式").item("只保留文本")
            }),
    )
    .child(
        ribbon_rows()
            .child(
                RibbonSplitButton::new("small-colour", IconName::Baseline, "字体颜色")
                    .arrow_label("字体颜色选项")
                    .menu(|menu, _, _| menu.item("红色").item("蓝色")),
            )
            .child(
                RibbonSplitButton::new("small-highlight", IconName::Highlighter, "文本突出显示颜色")
                    .arrow_label("突出显示颜色选项")
                    .menu(|menu, _, _| menu.item("黄色").item("无颜色")),
            ),
    )
