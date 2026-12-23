// What goes with the prompt, chosen at the top of the box before anything is
// sent: here how much of a document, from a menu. The button says what it
// chooses and what is chosen, for the eye and for a screen reader.
{
    let scopes = [say!("sample_text.prompt_context.selection"), say!("sample_text.prompt_context.document"), say!("sample_text.prompt_context.none")];
    let scope = self.prompt_demo.scope;
    let view = cx.weak_entity();
    PromptInput::new(&self.prompt_demo.scoped)
        .context(
            Button::new("prompt-scope")
                .ghost()
                .small()
                .icon(if scope == 2 {
                    IconName::FileX
                } else {
                    IconName::FileText
                })
                .label(scopes[scope])
                .caret()
                .tooltip(say!("sample_text.prompt_context.tooltip"))
                .accessibility_label(say!("sample_text.prompt_context.label", scope = scopes[scope]))
                .dropdown_menu(move |menu, _, _| {
                    scopes.into_iter().enumerate().fold(menu, |menu, (place, label)| {
                        let view = view.clone();
                        menu.item(MenuItem::new(label).checked(place == scope).on_click(
                            move |_, _, cx| {
                                view.update(cx, |this, cx| {
                                    this.prompt_demo.scope = place;
                                    cx.notify();
                                })
                                .ok();
                            },
                        ))
                    })
                }),
        )
}
