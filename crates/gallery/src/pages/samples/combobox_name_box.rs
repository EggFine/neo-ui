{
    let view = cx.weak_entity();
    v_flex()
        .gap_2()
        .child(
            ComboBox::new("name-box", self.cell_name.clone())
                .suggestions(self.range_names.clone())
                .filter(ComboFilter::Prefix)
                .size(SelectSize::Small)
                .accessibility_label("名称框")
                .on_commit(move |text, _, cx| {
                    if text.trim().is_empty() {
                        return Err("请输入单元格或区域的名称".into());
                    }
                    view.update(cx, |this, cx| {
                        this.cell_name = text.trim().to_uppercase().into();
                        cx.notify();
                    })
                    .ok();
                    Ok(())
                })
                .w(rems(9.)),
        )
        .child(format!("转到 {}", self.cell_name))
}
