PageTabs::new("tabs")
    .tab(PageTab::new("overview", "概览"))
    .tab(PageTab::new("files", "文件").count(12))
    .tab(PageTab::new("logs", "日志").icon(IconName::ScrollText))
    .tab(PageTab::new("locked", "设置").disabled(true))
    .selected_index(self.tab)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.tab = *ix;
        cx.notify();
    }))
