// Vanilla schedules survival wear every twenty ticks of flight.
fn wings_wear(game: &mut crate::game::Game<'_>, points: u32) -> core::ops::ControlFlow<()> {
    use crate::game::wings;
    use core::ops::ControlFlow::*;
    if game.remote.is_some()
        || game.creative
        || !wings::can_glide(game)
        || crate::game::glide_wear::gliding_slots(
            game.items(),
            &game.armor,
            game.inventory[game.selected].as_ref(),
            game.offhand.as_ref(),
        )
        .next()
        .is_some()
    {
        return Continue(());
    }
    if let Some(stack) = wings::actor_stack(game) {
        let loss = game.wear(&stack, points);
        if loss != 0 {
            let mut damaged = stack.clone();
            damaged.damage = stack
                .damage
                .saturating_add(loss)
                .min(game.items().stack_max_damage(&stack).saturating_sub(1));
            wings::replace_actor_stack(game, &stack, damaged);
        }
    }
    Break(())
}
