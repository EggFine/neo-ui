{
    let choices = |segmented: Segmented| {
        segmented
            .child("紧凑")
            .child("标准")
            .child("宽松")
            .selected_index(self.density)
    };
    v_flex()
        .items_start()
        .gap_3()
        .child(choices(Segmented::new("small").small()))
        .child(choices(Segmented::new("trough").trough()))
        .child(choices(Segmented::new("joined").joined()))
        .child(choices(Segmented::new("off").disabled(true)))
}
