field_set(say!("sample_text.field_set.connection"))
    .child(
        fields()
            .child(field().label(say!("sample_text.field_set.address")).control(Input::new(&self.site)))
            .child(field().label(say!("sample_text.field_set.password")).control(Input::new(&self.password))),
    )
