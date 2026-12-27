// Copyright (c) 2026 hakergeniusz. MIT.
// inventory_press asks this hook before starting a drag or handling a
// double-click. Returning true also consumes the matching mouse release.
fn elytra_slot_press(game: &mut crate::game::Game<'_>) -> core::ops::ControlFlow<bool> {
    use core::ops::ControlFlow::*;
    if crate::game::wings::press(game) {
        Break(true)
    } else {
        Continue(())
    }
}
