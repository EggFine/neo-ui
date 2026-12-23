Segmented::new("interpreter")
    .joined()
    .child("Python 3.11")
    .description("/usr/bin/python3.11")
    .child("Python 3.12")
    .description("/usr/bin/python3.12")
    .child(say!("sample_text.segmented_described.auto"))
    .description(say!("sample_text.segmented_described.auto_note"))
    .selected_index(self.interpreter)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.interpreter = *ix;
        cx.notify();
    }))
