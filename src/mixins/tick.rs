// Copyright (c) 2026 hakergeniusz. MIT.
fn elytra_slot_tick(game: &mut crate::game::Game<'_>) {
    if elytra_slot::take_deferred_store()
        && game.remote.is_none()
        && crate::game::wings::plain(game)
        && game
            .carried
            .as_ref()
            .is_some_and(|s| s.item.as_ref() == elytra_slot::ELYTRA)
    {
        crate::game::wings::host_click(game);
    }
}
