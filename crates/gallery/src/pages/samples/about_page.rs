About::new(app_icon(), "neo-ui Gallery", env!("CARGO_PKG_VERSION"))
    .website_url("https://github.com/EggFine/neo-ui")
    .website_label("github.com/EggFine/neo-ui")
    .legal(
        vec![say!("sample_text.about_page.legal").into()],
        vec![AboutLink::new(
            "license",
            say!("sample_text.about_page.license"),
            "https://github.com/EggFine/neo-ui/blob/main/LICENSE",
        )],
        vec![],
    )
