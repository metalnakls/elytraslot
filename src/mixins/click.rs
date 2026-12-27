// Copyright (c) 2026 hakergeniusz. MIT.
// Direct inventory actions use the same button as a physical mouse press.
fn elytra_slot_click(game: &mut crate::game::Game<'_>, right: bool) -> core::ops::ControlFlow<()> {
    use core::ops::ControlFlow::*;
    if crate::game::wings::press(game) {
        Break(())
    } else {
        Continue(())
    }
}
