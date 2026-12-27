// Prefer vanilla equipment when it can glide.
fn elytra_slot_glider(vanilla: bool, game: &crate::game::Game<'_>) -> bool {
    vanilla || crate::game::wings::can_glide(game)
}
