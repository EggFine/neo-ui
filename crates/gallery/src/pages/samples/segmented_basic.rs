Segmented::new("view")
    .trough()
    .child("列表")
    .child("网格")
    .child("看板")
    .selected_index(self.view)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.view = *ix;
        cx.notify();
    }))
