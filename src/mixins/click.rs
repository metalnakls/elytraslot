// Copyright (c) 2026 hakergeniusz. MIT.
fn elytra_slot_click(game: &mut crate::game::Game<'_>, right: bool) -> core::ops::ControlFlow<()> {
    use crate::game::wings;
    use core::ops::ControlFlow::*;
    if !wings::hovered(game) {
        return Continue(());
    }
    if game.remote.is_some() {
        wings::click(game)
    } else {
        wings::host_click(game)
    }
    Break(())
}
