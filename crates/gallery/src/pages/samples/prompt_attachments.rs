// What the app says about each attachment: going up (with how far, when it
// knows), failed (with why, and a button to try again), or ready. Nothing is
// sent while one is going up or has failed. Backspace in the empty box takes
// the last one away.
PromptInput::new(&self.prompt_demo.chips).attach_button(true)
