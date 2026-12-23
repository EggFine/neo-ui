EntityHeader::new(
    say!("sample_text.entity_header.project"),
    EntityIcon::monogram(say!("sample_text.entity_header.project"), cx.theme().primary),
)
.breadcrumb(Breadcrumb::new(say!("sample_text.entity_header.all")))
.status(StatusIndicator::new(cx.theme().success).tooltip(say!("sample_text.entity_header.running")))
.core_tag("v1.2.0")
.metadata(say!("sample_text.entity_header.updated"))
.primary_action(
    Button::new("run").primary().icon(IconName::Play).label(say!("sample_text.entity_header.run")),
)
.secondary_action(
    Button::new("more").ghost().icon(IconName::Ellipsis).tooltip(say!("sample_text.entity_header.more")),
)
