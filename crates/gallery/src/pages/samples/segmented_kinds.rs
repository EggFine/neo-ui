{
    let choices = |segmented: Segmented| {
        segmented
            .child(say!("sample_text.segmented_kinds.compact"))
            .child(say!("sample_text.segmented_kinds.standard"))
            .child(say!("sample_text.segmented_kinds.roomy"))
            .selected_index(self.density)
    };
    v_flex()
        .items_start()
        .gap_3()
        .child(choices(Segmented::new("small").small()))
        .child(choices(Segmented::new("plain")))
        .child(choices(Segmented::new("joined").joined()))
        .child(choices(Segmented::new("off").disabled(true)))
}
