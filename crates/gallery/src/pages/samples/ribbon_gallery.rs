RibbonGallery::new("demo-styles", "样式")
    .visible(4)
    .items(
        ["正文", "无间隔", "标题 1", "标题 2", "标题", "副标题", "引用", "强调"]
            .into_iter()
            .map(|name| RibbonGalleryItem::new(name, name)),
    )
    .selected(Some(self.ribbon_style.clone()))
    .on_select(cx.listener(|this, id: &SharedString, _, cx| {
        this.ribbon_style = id.clone();
        cx.notify();
    }))
