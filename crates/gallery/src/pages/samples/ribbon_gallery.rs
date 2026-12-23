RibbonGallery::new("demo-styles", say!("sample_text.ribbon_gallery.styles"))
    .visible(4)
    .items(
        [
            ("normal", say!("sample_text.ribbon_gallery.normal")),
            ("no-spacing", say!("sample_text.ribbon_gallery.no_spacing")),
            ("heading-1", say!("sample_text.ribbon_gallery.heading_1")),
            ("heading-2", say!("sample_text.ribbon_gallery.heading_2")),
            ("title", say!("sample_text.ribbon_gallery.title")),
            ("subtitle", say!("sample_text.ribbon_gallery.subtitle")),
            ("quote", say!("sample_text.ribbon_gallery.quote")),
            ("emphasis", say!("sample_text.ribbon_gallery.emphasis")),
        ]
        .into_iter()
        // A style is kept by its id: the names follow the language.
        .map(|(id, name)| RibbonGalleryItem::new(id, name)),
    )
    .selected(Some(self.ribbon_style.clone()))
    .on_select(cx.listener(|this, id: &SharedString, _, cx| {
        this.ribbon_style = id.clone();
        cx.notify();
    }))
