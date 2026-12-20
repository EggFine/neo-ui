render_neo_about(
    NeoAboutProduct::new(
        NeoAboutIcon::from_image(app_icon()),
        "neo-ui Gallery",
        env!("CARGO_PKG_VERSION"),
    )
    .website_url("https://github.com/EggFine/neo-ui")
    .website_label("github.com/EggFine/neo-ui")
    .legal(
        vec!["neo-ui 和这个展示程序都按 GPL-3.0-only 发布。".into()],
        vec![NeoAboutLink {
            id: "license",
            label: "许可证".into(),
            url: "https://github.com/EggFine/neo-ui/blob/main/LICENSE".into(),
        }],
        vec![],
    ),
    NeoAboutActions::new(),
    window,
    cx,
)
