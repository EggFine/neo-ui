PageTabs::new("inner-tabs")
    .with_variant(PageTabsVariant::Compact)
    .tab(PageTab::new("summary", "摘要"))
    .tab(PageTab::new("changes", "改动").count(3))
    .tab(PageTab::new("history", "历史"))
    .selected_index(self.inner_tab)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.inner_tab = *ix;
        cx.notify();
    }))
