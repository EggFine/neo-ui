{
    let done = self.chores.iter().filter(|done| **done).count();
    let all = done == self.chores.len();
    v_flex()
        .gap_2()
        .child(
            Checkbox::new("all")
                .label(say!("sample_text.checkbox_all.all"))
                .checked(all)
                .indeterminate(done > 0 && !all)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.chores = [!all; 3];
                    cx.notify();
                })),
        )
        .children([say!("sample_text.checkbox_all.dishes"), say!("sample_text.checkbox_all.trash"), say!("sample_text.checkbox_all.plants")].into_iter().enumerate().map(
            |(ix, chore)| {
                Checkbox::new(chore)
                    .ml_6()
                    .label(chore)
                    .checked(self.chores[ix])
                    .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                        this.chores[ix] = *checked;
                        cx.notify();
                    }))
            },
        ))
}
