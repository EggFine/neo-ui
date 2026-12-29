PageTabs::new("tabs")
    .tab(PageTab::new("overview", say!("sample_text.tabs_basic.overview")))
    .tab(PageTab::new("files", say!("sample_text.tabs_basic.files")).count(12))
    .tab(PageTab::new("logs", say!("sample_text.tabs_basic.logs")).icon(IconName::ScrollText))
    .tab(PageTab::new("locked", say!("sample_text.tabs_basic.settings")).disabled(true))
    .selected_index(self.tab)
    .on_click(cx.listener(|this, ix: &usize, _, cx| {
        this.tab = *ix;
        cx.notify();
    }))
