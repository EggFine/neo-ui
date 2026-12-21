v_flex()
    .w_full()
    .gap_4()
    .child(neo_setting_row(
        "自动检查更新".into(),
        Some("有新版本时在后台下载，下次启动时安装。".into()),
        Switch::new("auto-update")
            .accessibility_label("自动检查更新")
            .checked(self.wifi)
            .on_click(cx.listener(|this, on: &bool, _, cx| {
                this.wifi = *on;
                cx.notify();
            })),
        true,
        cx,
    ))
    .child(neo_setting_stacked(
        "界面密度".into(),
        Some("列表和表格的行距。".into()),
        Segmented::new("row-density")
            .child("紧凑")
            .child("标准")
            .child("宽松")
            .selected_index(self.density)
            .on_click(cx.listener(|this, ix: &usize, _, cx| {
                this.density = *ix;
                cx.notify();
            })),
        cx,
    ))
