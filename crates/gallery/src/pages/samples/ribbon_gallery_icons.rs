RibbonGallery::new("demo-transitions", say!("sample_text.ribbon_gallery_icons.transitions"))
    .visible(6)
    .items(
        [
            ("none", say!("sample_text.ribbon_gallery_icons.none"), IconName::Ban),
            ("fade", say!("sample_text.ribbon_gallery_icons.fade"), IconName::Blend),
            ("push", say!("sample_text.ribbon_gallery_icons.push"), IconName::ArrowRightToLine),
            ("wipe", say!("sample_text.ribbon_gallery_icons.wipe"), IconName::Eraser),
            ("split", say!("sample_text.ribbon_gallery_icons.split"), IconName::SquareSplitHorizontal),
            ("reveal", say!("sample_text.ribbon_gallery_icons.reveal"), IconName::PanelRightOpen),
            ("cover", say!("sample_text.ribbon_gallery_icons.cover"), IconName::PanelLeftClose),
            ("flash", say!("sample_text.ribbon_gallery_icons.flash"), IconName::Zap),
        ]
        .into_iter()
        .map(|(id, name, icon)| RibbonGalleryItem::new(id, name).icon(icon)),
    )
    .selected(Some(self.ribbon_transition.clone()))
    .on_select(cx.listener(|this, id: &SharedString, _, cx| {
        this.ribbon_transition = id.clone();
        cx.notify();
    }))
