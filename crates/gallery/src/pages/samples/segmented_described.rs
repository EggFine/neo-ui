Segmented::new("interpreter")
    .joined()
    .child("Python 3.11")
    .description("/usr/bin/python3.11")
    .child("Python 3.12")
    .description("/usr/bin/python3.12")
    .child("自动")
    .description("用项目要求的版本")
    .selected_index(self.interpreter)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.interpreter = *ix;
        cx.notify();
    }))
