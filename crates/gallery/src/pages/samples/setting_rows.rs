v_flex()
    .w_full()
    .gap_4()
    .child(
        SettingRow::new(say!("sample_text.setting_rows.updates"))
            .note(say!("sample_text.setting_rows.updates_note"))
            .control(
                Switch::new("auto-update")
                    .accessibility_label(say!("sample_text.setting_rows.updates"))
                    .checked(self.wifi)
                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                        this.wifi = *on;
                        cx.notify();
                    })),
            )
            .wide(true),
    )
    .child(
        SettingRow::new(say!("sample_text.setting_rows.density"))
            .note(say!("sample_text.setting_rows.density_note"))
            .control(
                Segmented::new("row-density")
                    .child(say!("sample_text.setting_rows.compact"))
                    .child(say!("sample_text.setting_rows.standard"))
                    .child(say!("sample_text.setting_rows.roomy"))
                    .selected_index(self.density)
                    .on_click(cx.listener(|this, ix: &usize, _, cx| {
                        this.density = *ix;
                        cx.notify();
                    })),
            )
            .stacked(),
    )
