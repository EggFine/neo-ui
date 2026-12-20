render_neo_entity_header(
    NeoEntityHeader::new(
        "示例项目",
        NeoEntityIcon::monogram("示例项目", cx.theme().primary),
    )
    .breadcrumb(NeoBreadcrumbItem::label_only("全部项目"))
    .status(NeoStatusIndicator::new(cx.theme().success).tooltip("运行中"))
    .core_tag("v1.2.0")
    .metadata("3 分钟前更新")
    .primary_action(
        Button::new("run").primary().icon(IconName::Play).label("运行"),
    )
    .secondary_action(
        Button::new("more").ghost().icon(IconName::Ellipsis).tooltip("更多"),
    ),
    cx,
)
