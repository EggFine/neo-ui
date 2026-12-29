// Markdown that is written already: release notes, a message in a history.
Markdown::new(
    "release-notes",
    say!("sample_text.markdown_static.notes"),
)
// A link does only this: here, say where it would go.
.on_link_click(|url, window, cx| {
    Toast::info(say!("sample_text.markdown_static.would_open", url = url)).show(window, cx);
})
