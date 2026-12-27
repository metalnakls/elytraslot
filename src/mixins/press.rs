// Copyright (c) 2026 hakergeniusz. MIT.
// Resolve a carried stack before vanilla starts dragging it across slots.
fn elytra_slot_press(
    game: &crate::game::Game<'_>,
    canceled: &mut bool,
    button: i32,
    screen: &ScreenView<'_>,
) -> core::ops::ControlFlow<()> {
    use crate::game::wings;
    use core::ops::ControlFlow::*;
    if *canceled
        || !matches!(button, 0 | 1)
        || screen.id != "inventory"
        || game.carried.is_none()
        || !wings::hovered(game)
    {
        return Continue(());
    }
    *canceled = true;
    if game.remote.is_some() {
        wings::click(game)
    } else if game
        .carried
        .as_ref()
        .is_some_and(|s| s.item.as_ref() == elytra_slot::ELYTRA)
    {
        elytra_slot::defer_store();
    }
    Break(())
}
