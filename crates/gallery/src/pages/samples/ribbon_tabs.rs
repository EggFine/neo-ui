v_flex()
    .w_full()
    .gap_3()
    .child(
        Ribbon::new("demo-ribbon")
            .tab(RibbonTab::app("file", "文件"))
            .tab(RibbonTab::new("home", "开始"))
            .tab(RibbonTab::new("insert", "插入"))
            .tab(RibbonTab::new("table", "表布局").contextual().hidden(!self.ribbon_in_table))
            .selected(self.ribbon_tab.clone())
            .collapsed(self.ribbon_folded)
            .collapse_shortcut("Ctrl+F1")
            .on_select(cx.listener(|this, id: &SharedString, _, cx| {
                this.ribbon_tab = id.clone();
                cx.notify();
            }))
            .on_app(cx.listener(|this, _, _, cx| {
                this.ribbon_said = "打开了“文件”".into();
                cx.notify();
            }))
            .on_collapse(cx.listener(|this, folded: &bool, _, cx| {
                this.ribbon_folded = *folded;
                cx.notify();
            }))
            .groups(match self.ribbon_tab.as_ref() {
                "home" => vec![
                    RibbonGroup::new("clipboard", "剪贴板")
                        .icon(IconName::Clipboard)
                        .child(
                            RibbonButton::new("demo-paste", IconName::ClipboardPaste, "粘贴")
                                .tooltip("粘贴 (Ctrl+V)")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.ribbon_said = "粘贴".into();
                                    cx.notify();
                                })),
                        )
                        .child(
                            ribbon_rows()
                                .child(ribbon_row().child(
                                    Button::new("demo-cut").ghost().xsmall().icon(IconName::Scissors).tooltip("剪切"),
                                ))
                                .child(ribbon_row().child(
                                    Button::new("demo-copy").ghost().xsmall().icon(IconName::Copy).tooltip("复制"),
                                )),
                        ),
                    RibbonGroup::new("paragraph", "段落")
                        .icon(IconName::Pilcrow)
                        .launcher(
                            "段落设置",
                            cx.listener(|this, _, _, cx| {
                                this.ribbon_said = "打开了“段落”对话框".into();
                                cx.notify();
                            }),
                        )
                        .child(
                            ribbon_rows()
                                .child(
                                    ribbon_row()
                                        .child(Button::new("demo-bullets").ghost().xsmall().icon(IconName::List).tooltip("项目符号"))
                                        .child(Button::new("demo-numbers").ghost().xsmall().icon(IconName::ListOrdered).tooltip("编号")),
                                )
                                .child(
                                    ribbon_row()
                                        .child(Button::new("demo-left").ghost().xsmall().icon(IconName::TextAlignStart).tooltip("左对齐").selected(true))
                                        .child(Button::new("demo-center").ghost().xsmall().icon(IconName::TextAlignCenter).tooltip("居中")),
                                ),
                        ),
                    RibbonGroup::new("editing", "编辑")
                        .icon(IconName::Search)
                        .child(RibbonButton::new("demo-find", IconName::Search, "查找")),
                ],
                "insert" => vec![RibbonGroup::new("pages", "页面").child(
                    RibbonButton::new("demo-page-break", IconName::FilePlus, "分页"),
                )],
                _ => vec![RibbonGroup::new("rows", "行和列").child(
                    RibbonButton::new("demo-row-above", IconName::BetweenHorizontalStart, "在上方插入"),
                )],
            }),
    )
    .child(
        h_flex()
            .gap_4()
            .items_center()
            .child(
                Checkbox::new("demo-in-table")
                    .label("光标在表格里")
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
