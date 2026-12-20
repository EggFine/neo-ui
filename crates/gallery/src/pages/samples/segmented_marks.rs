Segmented::new("layout")
    .child_with(Icon::new(IconName::List).xsmall(), "列表")
    .child_with(Icon::new(IconName::LayoutGrid).xsmall(), "网格")
    .child_with(Icon::new(IconName::Columns2).xsmall(), "分栏")
    .selected_index(self.align)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.align = *ix;
        cx.notify();
    }))
