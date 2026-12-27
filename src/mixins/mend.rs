// Add the extra slot to vanilla's random choice without displacing chest armor.
fn wings_mend(game: &mut crate::game::Game<'_>, amount: u32) -> core::ops::ControlFlow<u32> {
    use crate::game::wings;
    use core::ops::ControlFlow::*;
    use horizon_core::random::RandomSource;
    let Some(stack) = wings::actor_stack(game) else {
        return Continue(());
    };
    if amount == 0 || stack.damage == 0 {
        return Continue(());
    }
    let ench = std::sync::Arc::clone(game.item_enchantments());
    let hits = mending_entries(game.items(), &stack, PlayerSlot::Armor(1), &ench);
    if hits == 0 {
        return Continue(());
    }
    let others: usize = PLAYER_SLOTS
        .into_iter()
        .map(|slot| {
            game.player_slot(slot)
                .as_ref()
                .map_or(0, |s| mending_entries(game.items(), s, slot, &ench))
        })
        .sum();
    if horizon_client::random_source::entity()
        .next_int_bound((others + hits) as i32)
        .unwrap_or(0)
        >= hits as i32
    {
        return Continue(());
    }
    let repair = repair_from_xp(
        &ench,
        Some(game.res.items()),
        &stack,
        amount,
        &mut game.world.random,
    );
    let (fixed, left) = repaired_and_left(amount, stack.damage, repair);
    if fixed == 0 {
        return Continue(());
    }
    let mut repaired = stack.clone();
    repaired.damage -= fixed;
    if !wings::replace_actor_stack(game, &stack, repaired) {
        return Continue(());
    }
    // Remaining XP can repair a different equipped item. The wings are now
    // full if any XP remains, so this cannot select the same item twice.
    Break(if left == 0 { 0 } else { game.mending(left) })
}
