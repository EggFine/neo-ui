// A reply that comes in a few characters at a time: `simulate_reply` pushes
// each piece into `self.reply` as it comes, and finishes it at the end.
v_flex()
    .w_full()
    .items_start()
    .gap_3()
    .child(
        Button::new("simulate-reply")
            .label(if self.replying {
                say!("sample_text.markdown_stream.replying")
            } else {
                say!("sample_text.markdown_stream.simulate")
            })
            .disabled(self.replying)
            .on_click(cx.listener(|this, _, _, cx| this.simulate_reply(cx))),
    )
    .child(Markdown::stream(&self.reply).w_full())
