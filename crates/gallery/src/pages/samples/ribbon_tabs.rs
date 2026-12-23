v_flex()
    .w_full()
    .gap_3()
    .child(
        Ribbon::new("demo-ribbon")
            .tab(RibbonTab::app("file", say!("sample_text.ribbon_tabs.file")))
            .tab(RibbonTab::new("home", say!("sample_text.ribbon_tabs.home")))
            .tab(RibbonTab::new("insert", say!("sample_text.ribbon_tabs.insert")))
            .tab(RibbonTab::new("table", say!("sample_text.ribbon_tabs.table")).contextual().hidden(!self.ribbon_in_table))
            .selected(self.ribbon_tab.clone())
            .collapsed(self.ribbon_folded)
            .collapse_shortcut("Ctrl+F1")
            .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                this.ribbon_tab = id.clone();
                cx.notify();
            }))
            .on_app(cx.listener(|this, _, _, cx| {
                this.ribbon_said = say!("sample_text.ribbon_tabs.opened_file").into();
                cx.notify();
            }))
            .on_collapse(cx.listener(|this, folded: &bool, _, cx| {
                this.ribbon_folded = *folded;
                cx.notify();
            }))
            .groups(match self.ribbon_tab.as_ref() {
                "home" => vec![
                    RibbonGroup::new("clipboard", say!("sample_text.ribbon_tabs.clipboard"))
                        .icon(IconName::Clipboard)
                        .child(
                            RibbonButton::new("demo-paste", IconName::ClipboardPaste, say!("sample_text.ribbon_tabs.paste"))
                                .tooltip(with_shortcut(say!("sample_text.ribbon_tabs.paste"), "Ctrl+V"))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.ribbon_said = say!("sample_text.ribbon_tabs.paste").into();
                                    cx.notify();
                                })),
                        )
                        .child(
                            ribbon_rows()
                                .child(ribbon_row().child(
                                    Button::new("demo-cut").ghost().compact().icon(IconName::Scissors).label(say!("sample_text.ribbon_tabs.cut")),
                                ))
                                .child(ribbon_row().child(
                                    Button::new("demo-copy").ghost().compact().icon(IconName::Copy).label(say!("sample_text.ribbon_tabs.copy")),
                                ))
                                .child(ribbon_row().child(
                                    Button::new("demo-painter").ghost().compact().icon(IconName::Paintbrush).label(say!("sample_text.ribbon_tabs.painter")),
                                )),
                        ),
                    RibbonGroup::new("paragraph", say!("sample_text.ribbon_tabs.paragraph"))
                        .icon(IconName::Pilcrow)
                        .launcher(
                            say!("sample_text.ribbon_tabs.paragraph_settings"),
                            cx.listener(|this, _, _, cx| {
                                this.ribbon_said = say!("sample_text.ribbon_tabs.opened_paragraph").into();
                                cx.notify();
                            }),
                        )
                        .child(
                            ribbon_rows()
                                .child(
                                    ribbon_row()
                                        .child(Button::new("demo-bullets").ghost().compact().icon(IconName::List).tooltip(say!("sample_text.ribbon_tabs.bullets")))
                                        .child(Button::new("demo-numbers").ghost().compact().icon(IconName::ListOrdered).tooltip(say!("sample_text.ribbon_tabs.numbering"))),
                                )
                                .child(
                                    ribbon_row()
                                        .child(Button::new("demo-left").ghost().compact().icon(IconName::TextAlignStart).tooltip(say!("sample_text.ribbon_tabs.left")).selected(true))
                                        .child(Button::new("demo-center").ghost().compact().icon(IconName::TextAlignCenter).tooltip(say!("sample_text.ribbon_tabs.center"))),
                                ),
                        ),
                    RibbonGroup::new("editing", say!("sample_text.ribbon_tabs.editing")).icon(IconName::Search).child(
                        ribbon_rows()
                            .child(ribbon_row().child(
                                Button::new("demo-find").ghost().compact().icon(IconName::Search).label(say!("sample_text.ribbon_tabs.find")),
                            ))
                            .child(ribbon_row().child(
                                Button::new("demo-replace").ghost().compact().icon(IconName::Replace).label(say!("sample_text.ribbon_tabs.replace")),
                            ))
                            .child(ribbon_row().child(
                                Button::new("demo-select").ghost().compact().icon(IconName::SquareDashedMousePointer).label(say!("sample_text.ribbon_tabs.select")),
                            )),
                    ),
                ],
                "insert" => vec![RibbonGroup::new("pages", say!("sample_text.ribbon_tabs.pages")).child(
                    RibbonButton::new("demo-page-break", IconName::FilePlus, say!("sample_text.ribbon_tabs.page_break")),
                )],
                _ => vec![RibbonGroup::new("rows", say!("sample_text.ribbon_tabs.rows")).child(
                    RibbonButton::new("demo-row-above", IconName::BetweenHorizontalStart, say!("sample_text.ribbon_tabs.insert_above")),
                )],
            }),
    )
    .child(
        h_flex()
            .gap_4()
            .items_center()
            .child(
                Checkbox::new("demo-in-table")
                    .label(say!("sample_text.ribbon_tabs.in_table"))
                    .checked(self.ribbon_in_table)
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.ribbon_in_table = *checked;
                        if !*checked && this.ribbon_tab.as_ref() == "table" {
                            this.ribbon_tab = "home".into();
                        }
                        cx.notify();
                    })),
            )
            .child(self.ribbon_said.clone()),
    )
