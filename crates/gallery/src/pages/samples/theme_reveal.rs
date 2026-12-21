Button::new("reveal-here")
    .primary()
    .icon(if cx.theme().is_dark() { IconName::Sun } else { IconName::Moon })
    .label(if cx.theme().is_dark() { "从这里切到浅色" } else { "从这里切到深色" })
    .on_click(cx.listener(|this, click: &ClickEvent, window, cx| {
        this.flip_mode(RevealOrigin::From(click.position()), window, cx);
    }))
