Input::new(&self.password)
    .accessibility_label(say!("sample_text.input_password.password"))
    .prefix(Icon::new(IconName::KeyRound).xsmall())
    // The eye at the end shows what is typed, and hides it again.
    .mask_toggle(true)
    .w(rems(18.))
