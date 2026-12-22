RibbonGallery::new("demo-transitions", "切换效果")
    .visible(6)
    .items(
        [
            ("无", IconName::Ban),
            ("淡出", IconName::Blend),
            ("推进", IconName::ArrowRightToLine),
            ("擦除", IconName::Eraser),
            ("分割", IconName::SquareSplitHorizontal),
            ("揭开", IconName::PanelRightOpen),
            ("覆盖", IconName::PanelLeftClose),
            ("闪光", IconName::Zap),
        ]
        .into_iter()
        .map(|(name, icon)| RibbonGalleryItem::new(name, name).icon(icon)),
    )
    .selected(Some(self.ribbon_transition.clone()))
    .on_select(cx.listener(|this, id: &SharedString, _, cx| {
        this.ribbon_transition = id.clone();
        cx.notify();
    }))
