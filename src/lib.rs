//! Extra elytra slot. Rust and Fabric servers own inventory and durability.
//! Upstream text decoding supports importing existing single-player wings.
//! Copyright (c) 2026 hakergeniusz. MIT.

use std::cell::RefCell;
use std::path::PathBuf;

use mod_api::Hooks;
pub mod protocol;

/// The mod's registry id: the settings folder and the Options > Mods row.
pub const ID: &str = "elytra_slot";

/// The elytra: the only item the mod's slot takes.
pub const ELYTRA: &str = "minecraft:elytra";

/// The mod slot's place in the plain survival inventory, in panel-relative
/// GUI pixels: right of the player model (`ox + 26 .. ox + 75`), above the
/// offhand slot at (77, 62), clear of the recipe book's button at (104, 61).
pub const SLOT_X: f32 = 77.0;
pub const SLOT_Y: f32 = 8.0;
/// An inventory slot is 18 GUI pixels wide (16 plus the frame).
pub const SLOT_SIZE: f32 = 18.0;

/// The mod's setting key for the Enabled toggle, which every gate re-reads.
pub const SETTING_ENABLED: &str = "enabled";

/// The stack the bay holds, as the plain text the config files keep. An
/// elytra carries a damage bar, enchantments and a repair cost; the custom
/// name (a styled component) is the one part the files do not keep.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlotStack {
    pub item: String,
    pub count: u32,
    pub damage: u32,
    /// Enchantment id and level, in the stack's own order.
    pub ench: Vec<(String, u32)>,
    pub repair: u32,
}

pub fn ench_of(text: &str) -> Vec<(String, u32)> {
    text.split(';')
        .filter(|part| !part.trim().is_empty())
        .filter_map(|part| {
            // From the right: ids carry colons of their own
            // ("minecraft:unbreaking"), so the level is the LAST colon.
            let (id, level) = part.trim().rsplit_once(':')?;
            let level = level.trim().parse::<u32>().ok()?;
            // Real entries are namespaced ids with a level; junk is dropped.
            let id = id.trim();
            if level == 0 || !id.contains(':') {
                return None;
            }
            Some((id.to_owned(), level))
        })
        .collect()
}

pub const BAY_FILE: &str = "bay.txt";

pub fn bay_of(text: &str) -> Option<SlotStack> {
    let mut lines = text.lines();
    let item = lines.next()?.trim().to_owned();
    if item != ELYTRA {
        return None;
    }
    let count = lines.next()?.trim().parse::<u32>().ok().unwrap_or(1).max(1);
    let damage = lines.next()?.trim().parse::<u32>().ok().unwrap_or(0);
    let ench = ench_of(lines.next().unwrap_or(""));
    let repair = lines.next()?.trim().parse::<u32>().ok().unwrap_or(0);
    Some(SlotStack {
        item,
        count,
        damage,
        ench,
        repair,
    })
}

/// The mod's data folder: `<the client's working directory>/horizon-mods/
/// .horizon-mod-data/elytra_slot/` — the same folder the settings store
/// keeps the mod's toggles in, wherever the game runs.
pub fn data_dir() -> PathBuf {
    std::env::current_dir()
        .unwrap_or_default()
        .join("horizon-mods")
        .join(".horizon-mod-data")
        .join(ID)
}

/// A setting file's text, as the settings store keeps it: one file per key,
/// "true"/"false" for toggles.
pub fn file_setting(key: &str) -> Option<String> {
    std::fs::read_to_string(data_dir().join(key)).ok()
}

pub fn load_bay_in(dir: &std::path::Path) -> Option<SlotStack> {
    let text = std::fs::read_to_string(dir.join(BAY_FILE)).ok()?;
    bay_of(&text)
}

// Local inventory belongs to the save. The enabled setting stays global.

pub fn setting_on(get: impl FnOnce(&str) -> Option<String>) -> bool {
    !matches!(get(SETTING_ENABLED).as_deref(), Some(v) if v.trim() == "false")
}

/// Whether the open screen is the plain survival inventory — the only one the
/// mod's slot draws on and answers in. The inventory screen also hosts every
/// container, station and mount window; those have a menu, a container, a
/// station, a mount menu or the creative screen's own tab.
pub fn plain_inventory(
    container_none: bool,
    station_none: bool,
    craft_two: bool,
    mount: bool,
    creative_tab: bool,
) -> bool {
    container_none && station_none && craft_two && !mount && !creative_tab
}

/// Whether the cursor is over the mod's slot, drawn at `origin` (the panel's
/// top left in GUI pixels).
pub fn over_slot(cursor: (f32, f32), origin: (f32, f32)) -> bool {
    let (x, y) = (origin.0 + SLOT_X, origin.1 + SLOT_Y);
    cursor.0 >= x && cursor.0 < x + SLOT_SIZE && cursor.1 >= y && cursor.1 < y + SLOT_SIZE
}

thread_local! {
    /// Whether the last press on the bay asked the tick to store the
    /// cursor's elytra. The helpers and the tick share one game thread.
    static DEFERRED_STORE: RefCell<bool> = const { RefCell::new(false) };
}

/// Queue the deferred store for the next tick.
pub fn defer_store() {
    DEFERRED_STORE.with(|plan| *plan.borrow_mut() = true);
}

/// Take the queued store, if the last press left one; a second press
/// overwrites, it does not queue up.
pub fn take_deferred_store() -> bool {
    DEFERRED_STORE.with(|plan| core::mem::take(&mut *plan.borrow_mut()))
}

#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// The Enabled toggle on the mod's page; the bay's state shows in the
    /// slot's own tooltip in game.
    fn register(&self, registrar: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        let _ = registrar.register_setting(mod_api::SettingSpec::toggle(
            SETTING_ENABLED,
            "elytra_slot.setting.enabled",
            true,
        ));
    }

    /// Implemented as a no-op so the game always calls the
    /// `native_client_tick_pre` dispatch the tick mixin lives in: the game
    /// skips dispatches no mod listens to, and the mixin must run.
    fn client_tick_pre(
        &self,
        _: &mut dyn mod_api::ClientHost,
        _: &mut mod_api::ClientTickPreEvent,
    ) {
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_wings_keep_wear_and_enchantments() {
        let old = bay_of("minecraft:elytra\n1\n45\nminecraft:unbreaking:3;minecraft:mending:1\n7")
            .unwrap();
        assert_eq!((old.count, old.damage, old.repair), (1, 45, 7));
        assert_eq!(
            old.ench,
            vec![
                ("minecraft:unbreaking".to_owned(), 3),
                ("minecraft:mending".to_owned(), 1)
            ]
        );
        assert!(bay_of("minecraft:diamond_chestplate").is_none());
    }
    #[test]
    fn the_slot_answers_only_over_itself() {
        assert!(over_slot((77.0, 8.0), (0.0, 0.0)));
        assert!(over_slot((94.9, 25.9), (0.0, 0.0)));
        assert!(!over_slot((95.1, 8.0), (0.0, 0.0)));
        assert!(!over_slot((77.0, 26.1), (0.0, 0.0)));
        assert!(over_slot((87.0, 18.0), (10.0, 10.0)), "the origin moves it");
    }
    #[test]
    fn the_deferred_store_is_taken_once() {
        assert!(!take_deferred_store(), "no plan until a press defers one");
        defer_store();
        assert!(take_deferred_store());
        assert!(!take_deferred_store(), "the tick consumes the plan");
        defer_store();
        defer_store();
        assert!(
            take_deferred_store(),
            "a second press overwrites, not queues"
        );
        assert!(!take_deferred_store());
    }
    #[test]
    fn installed_means_on_until_declined() {
        assert!(setting_on(|_| None), "the default must be on");
        assert!(setting_on(
            |k| (k == SETTING_ENABLED).then(|| " true \n".to_owned())
        ));
        assert!(!setting_on(
            |k| (k == SETTING_ENABLED).then(|| "false".to_owned())
        ));
        assert_eq!(SLOT_X, 77.0, "the slot sits right of the player model");
    }
}
