PageTabs::new("inner-tabs")
    .variant(PageTabsVariant::Compact)
    .tab(PageTab::new("summary", say!("sample_text.tabs_compact.summary")))
    .tab(PageTab::new("changes", say!("sample_text.tabs_compact.changes")).count(3))
    .tab(PageTab::new("history", say!("sample_text.tabs_compact.history")))
    .selected_index(self.inner_tab)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.inner_tab = *ix;
        cx.notify();
    }))
