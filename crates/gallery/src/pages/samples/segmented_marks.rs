Segmented::new("layout")
    .child_with(Icon::new(IconName::List).xsmall(), say!("sample_text.segmented_marks.list"))
    .child_with(Icon::new(IconName::LayoutGrid).xsmall(), say!("sample_text.segmented_marks.grid"))
    .child_with(Icon::new(IconName::Columns2).xsmall(), say!("sample_text.segmented_marks.columns"))
    .selected_index(self.align)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.align = *ix;
        cx.notify();
    }))
