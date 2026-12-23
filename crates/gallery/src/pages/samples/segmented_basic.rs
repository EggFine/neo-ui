Segmented::new("view")
    .trough()
    .child(say!("sample_text.segmented_basic.list"))
    .child(say!("sample_text.segmented_basic.grid"))
    .child(say!("sample_text.segmented_basic.board"))
    .selected_index(self.view)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.view = *ix;
        cx.notify();
    }))
