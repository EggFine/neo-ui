{
    let view = cx.weak_entity();
    v_flex()
        .gap_2()
        .child(
            ComboBox::new("name-box", self.cell_name.clone())
                .suggestions(self.range_names.clone())
                .filter(ComboFilter::Prefix)
                .size(SelectSize::Small)
                .accessibility_label(say!("sample_text.combobox_name_box.label"))
                .on_commit(move |text, _, cx| {
                    if text.trim().is_empty() {
                        return Err(say!("sample_text.combobox_name_box.empty").into());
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
        .child(say!("sample_text.combobox_name_box.go_to", cell = self.cell_name))
}
