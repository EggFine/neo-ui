h_flex()
    .items_center()
    .gap_4()
    .child(
        Popover::new("fill-colour")
            .open(self.fill_open)
            .on_open_change(cx.listener(|this, open: &bool, _, cx| {
                this.fill_open = *open;
                cx.notify();
            }))
            .trigger(
                Button::new("fill-colour-button")
                    .outline()
                    .small()
                    .icon(IconName::Palette)
                    .label(say!("sample_text.colour_menu.fill"))
                    .caret(),
            )
            .p_2()
            .child(
                ColourMenu::new("fill-colour-menu")
                    .theme(theme_shades(&neo_look::theme_colours()))
                    .standard(neo_look::standard_colours())
                    .recent(self.fill_recent.clone())
                    .none(say!("sample_text.colour_menu.no_fill"))
                    .more(say!("sample_text.colour_menu.more"))
                    .selected(self.fill)
                    .selected_from(self.fill_from)
                    .on_pick({
                        let view = cx.weak_entity();
                        move |pick, _, cx| {
                            view.update(cx, |this, cx| {
                                this.fill = pick.colour;
                                // Where it was picked, so that only that
                                // swatch is marked: a recent one or one from
                                // the picker is the latest used now.
                                this.fill_from = Some(match pick.from {
                                    ColourSource::Recent(_) | ColourSource::More => {
                                        ColourSource::Recent(0)
                                    }
                                    from => from,
                                });
                                if let Some(colour) = pick.colour {
                                    ColourMenu::remember(&mut this.fill_recent, colour);
                                }
                                this.fill_open = false;
                                cx.notify();
                            })
                            .ok();
                        }
                    }),
            ),
    )
    .child(
        div()
            .size_8()
            .flex()
            .items_center()
            .justify_center()
            .rounded_md()
            .border_1()
            .border_color(cx.theme().border)
            .map(|this| match self.fill {
                Some(fill) => this.bg(neo_look::picked(fill)),
                // No fill: the mark the menu's "No fill" row shows.
                None => this.child(
                    Icon::new(IconName::Ban)
                        .size_4()
                        .text_color(cx.theme().muted_foreground),
                ),
            }),
    )
