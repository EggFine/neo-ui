Button::new("reveal-here")
    .primary()
    .icon(if cx.theme().is_dark() { IconName::Sun } else { IconName::Moon })
    .label(if cx.theme().is_dark() { say!("sample_text.theme_reveal.to_light") } else { say!("sample_text.theme_reveal.to_dark") })
    .on_click(cx.listener(|this, click: &ClickEvent, window, cx| {
        this.flip_mode(RevealOrigin::From(click.position()), window, cx);
    }))
