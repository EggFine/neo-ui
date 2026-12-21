v_flex()
    .w_full()
    .gap_4()
    .child(
        SettingRow::new("自动检查更新")
            .note("有新版本时在后台下载，下次启动时安装。")
            .control(
                Switch::new("auto-update")
                    .accessibility_label("自动检查更新")
                    .checked(self.wifi)
                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                        this.wifi = *on;
                        cx.notify();
                    })),
            )
            .wide(true),
    )
    .child(
        SettingRow::new("界面密度")
            .note("列表和表格的行距。")
            .control(
                Segmented::new("row-density")
                    .child("紧凑")
                    .child("标准")
                    .child("宽松")
                    .selected_index(self.density)
                    .on_click(cx.listener(|this, ix: &usize, _, cx| {
                        this.density = *ix;
                        cx.notify();
                    })),
            )
            .stacked(),
    )
