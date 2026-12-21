{
    let was = neo_look::chosen(cx);
    if look == was {
        return;
    }
    // Before the change: the window as it looks now, if the circle is to play.
    let old_background = cx.theme().sidebar;
    let still = if reveal_should_run(&was, &look, origin, neo_look::motion(cx)) {
        neo_desktop::still::of_window(window, false, old_background)
    } else {
        None
    };
    neo_look::choose(look, cx);
    self.reveal.clear(window);
    if let Some(still) = still {
        self.reveal.begin(still, old_background, origin, window);
    }
    cx.notify();
}
