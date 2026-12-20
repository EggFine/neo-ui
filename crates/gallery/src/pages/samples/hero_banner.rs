render_neo_hero_banner(
    NeoHeroBanner::new("欢迎回来")
        .eyebrow("今天")
        .subtitle("继续上次的工作，或者从一个新项目开始。")
        .primary_cta(Button::new("hero-continue").primary().label("继续"))
        .secondary_cta(Button::new("hero-new").outline().label("新建项目")),
    cx,
)
