h_flex()
    .items_start()
    .gap_6()
    .child(RibbonButton::new("big-picture", IconName::ImagePlus, say!("sample_text.ribbon_buttons.picture")).tooltip(say!("sample_text.ribbon_buttons.insert_picture")))
    .child(
        RibbonButton::new("big-margins", IconName::Proportions, say!("sample_text.ribbon_buttons.margins"))
            .caret()
            .dropdown_menu(|menu, _, _| {
                menu.item(say!("sample_text.ribbon_buttons.normal"))
                    .item(say!("sample_text.ribbon_buttons.narrow"))
                    .separator()
                    .item(say!("sample_text.ribbon_buttons.custom"))
            }),
    )
    .child(
        RibbonSplitButton::new("big-paste", IconName::ClipboardPaste, say!("sample_text.ribbon_buttons.paste"))
            .large()
            .arrow_label(say!("sample_text.ribbon_buttons.paste_options"))
            .menu(|menu, _, _| {
                menu.item(say!("sample_text.ribbon_buttons.keep_source")).item(say!("sample_text.ribbon_buttons.text_only"))
            }),
    )
    .child(
        ribbon_rows()
            .child(
                RibbonSplitButton::new("small-colour", IconName::Baseline, say!("sample_text.ribbon_buttons.font_colour"))
                    .arrow_label(say!("sample_text.ribbon_buttons.font_colour_options"))
                    .menu(|menu, _, _| menu.item(say!("sample_text.ribbon_buttons.red")).item(say!("sample_text.ribbon_buttons.blue"))),
            )
            .child(
                RibbonSplitButton::new("small-highlight", IconName::Highlighter, say!("sample_text.ribbon_buttons.highlight"))
                    .arrow_label(say!("sample_text.ribbon_buttons.highlight_options"))
                    .menu(|menu, _, _| menu.item(say!("sample_text.ribbon_buttons.yellow")).item(say!("sample_text.ribbon_buttons.no_colour"))),
            ),
    )
