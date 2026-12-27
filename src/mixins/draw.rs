// The elytra slot, drawn over the plain survival inventory after the screen
// has drawn its own slots: the slot frame right of the player model, the
// bay's elytra in it — or the dimmed ghost when the bay is empty, the way
// the armor ghosts draw — the vanilla hover highlight and a tooltip naming
// the elytra and the bay's rules. Read-only: the click answers in its own
// helpers. The hook is the screen draw's own frame post, which fires while
// any screen but Playing is up, so the screen here is read off the game.
// Copyright (c) 2026 hakergeniusz. MIT.
fn elytra_slot_draw(game: &crate::game::Game<'_>, batch: &mut HudBatch) {
    if !crate::game::wings::plain(game) {
        return;
    }
    let held = crate::game::wings::preview(game);
    let origin = game.inventory_origin(batch);
    let (x, y) = (
        origin.0 + elytra_slot::SLOT_X,
        origin.1 + elytra_slot::SLOT_Y,
    );
    let hovered = horizon_client::ui::hovered(
        game.cursor.input(),
        x,
        y,
        elytra_slot::SLOT_SIZE,
        elytra_slot::SLOT_SIZE,
    );
    batch.sprite(&game.gui.atlas, "gui/sprites/container/slot", x, y);
    // While the cursor carries a stack over the slot, the carried stack is
    // already drawn there: the slot's own content stays hidden under it.
    let show_content = !(hovered && game.carried.is_some());

    if show_content {
        if let Some(stack) = held.as_ref() {
            game.draw_item(batch, stack, x, y);
        } else {
            let ghost = horizon_client::items::ItemStack::new(elytra_slot::ELYTRA, 1);
            game.draw_item(batch, &ghost, x, y);
            batch.fill(&game.gui.atlas, x + 1.0, y + 1.0, 16.0, 16.0, 0x9000_0000);
        }
    }
    if hovered {
        horizon_client::ui::blit_sprite(
            batch,
            &game.gui.atlas,
            "gui/sprites/container/slot_highlight_front",
            x - 4.0,
            y - 4.0,
            24.0,
            24.0,
            u32::MAX,
        );
        if game.carried.is_none() {
            let held_stack = held;
            let name = held_stack.as_ref().map_or_else(
                || "Elytra Slot".to_owned(),
                |stack| horizon_client::stations::hover_name(&game.pack.names, stack),
            );
            let hint = crate::game::wings::state(game)
                .filter(|s| s.equipped)
                .map(|s| format!("{} / {}", s.maximum.saturating_sub(s.damage), s.maximum))
                .unwrap_or_else(|| "Your chestplate stays worn beside it".to_owned());
            game.native_text(
                batch,
                &name,
                [game.cursor.pixel().0, game.cursor.pixel().1],
                0xFF_FFFF,
                true,
            );
            game.native_text(
                batch,
                &hint,
                [game.cursor.pixel().0, game.cursor.pixel().1 + 10.0],
                0xA0_A0A0,
                true,
            );
        }
    }
}
