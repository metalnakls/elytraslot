use super::{Game, Screen};
use elytra_slot::{
    ELYTRA, ID,
    protocol::{self, CHANNEL, HELLO, State},
};
use horizon_client::items::ItemStack;
use horizon_protocol::packets::{
    custom_payload::CustomPayload,
    play::{Clientbound as C, Serverbound as S},
};
use std::cell::RefCell;
use std::time::{Duration, Instant};

#[derive(Default)]
struct Peer {
    hello: bool,
    state: Option<State>,
    pending: Option<Instant>,
}
thread_local! {static PEER:RefCell<Peer>=RefCell::new(Peer::default());}

pub fn reset() {
    PEER.replace(Peer::default());
}
fn send(game: &Game<'_>, channel: &str, data: Vec<u8>) {
    game.send(S::CustomPayload(CustomPayload {
        channel: channel.to_owned(),
        data,
    }));
}
fn hello(game: &Game<'_>) {
    if PEER.with_borrow_mut(|peer| !std::mem::replace(&mut peer.hello, true)) {
        send(game, CHANNEL, vec![HELLO]);
    }
}
pub fn joined(game: &Game<'_>) {
    reset();
    if game.on(ID) && game.remote.is_some() {
        send(game, "minecraft:register", CHANNEL.as_bytes().to_vec());
        if game.integrated.is_some() {
            hello(game);
        }
    }
}
pub fn packet(game: &Game<'_>, packet: &C) {
    let C::CustomPayload(p) = packet else { return };
    if !game.on(ID) {
        return;
    }
    match p.channel.as_str() {
        "minecraft:register" if protocol::advertised(&p.data) => hello(game),
        "minecraft:unregister" if protocol::advertised(&p.data) => reset(),
        CHANNEL => {
            if let Some(state) = State::parse(&p.data) {
                PEER.with_borrow_mut(|peer| {
                    let first = peer.state.is_none();
                    peer.pending = None;
                    peer.state = Some(state);
                    if first && std::env::var_os("MCR_VERIFY_GAMEPLAY").is_some() {
                        eprintln!("Elytra Slot: received authoritative server state");
                    }
                });
            }
        }
        _ => {}
    }
}
pub fn enabled(game: &Game<'_>) -> bool {
    game.on(ID) && elytra_slot::setting_on(elytra_slot::file_setting)
}
fn owner(game: &Game<'_>) -> Option<u128> {
    game.lan_acting_uuid.or_else(|| {
        game.level
            .player_uuid
            .map(horizon_client::lan::playerdata::ints_uuid)
    })
}
pub fn state(game: &Game<'_>) -> Option<State> {
    if game.remote.is_some() {
        return PEER.with_borrow(|p| p.state);
    }
    Some(stored(game, owner(game)?)?.view(game))
}
pub fn plain(game: &Game<'_>) -> bool {
    game.screen == Screen::Inventory
        && game.on(ID)
        && elytra_slot::plain_inventory(
            game.container.is_none(),
            game.station.is_none(),
            game.craft_size == 2,
            game.mount_active(),
            game.creative_tab_open(),
        )
        && enabled(game)
        && state(game).is_some()
}
fn hovered(game: &Game<'_>) -> bool {
    if !plain(game) {
        return false;
    }
    let Some(r) = game.renderer.as_ref() else {
        return false;
    };
    let b = horizon_client::hud::HudBatch::new(
        [r.config.width, r.config.height],
        game.settings.gui_scale_inputs(),
    );
    let origin = game.inventory_origin(&b);
    if std::env::var_os("MCR_VERIFY_GAMEPLAY").is_some() {
        let (x, y) = game.cursor.input();
        eprintln!(
            "Elytra Slot: panel press {:.1} {:.1}",
            x - origin.0,
            y - origin.1
        );
    }
    elytra_slot::over_slot(game.cursor.input(), origin)
}
pub fn press(game: &mut Game<'_>) -> bool {
    if !hovered(game) {
        return false;
    }
    if game.remote.is_some() {
        click(game)
    } else {
        host_click(game)
    }
    true
}
fn click(game: &Game<'_>) {
    if game
        .carried
        .as_ref()
        .is_some_and(|s| s.item.as_ref() != ELYTRA || s.count != 1)
    {
        return;
    }
    let request = PEER.with_borrow_mut(|p| {
        let state = p.state?;
        if !state.equipped && game.carried.is_none() {
            return None;
        }
        if let Some(time) = p.pending {
            // A timeout asks for current state only. Never replay a swap.
            if time.elapsed() < Duration::from_secs(2) {
                return None;
            }
            p.pending = Some(Instant::now());
            return Some(vec![HELLO]);
        }
        p.pending = Some(Instant::now());
        Some(state.click())
    });
    if let Some(data) = request {
        send(game, CHANNEL, data);
    }
}
pub fn preview(game: &Game<'_>) -> Option<ItemStack> {
    if game.remote.is_none() {
        return stored(game, owner(game)?)?.stack;
    }
    let s = state(game)?;
    if !s.equipped {
        return None;
    }
    let mut stack = ItemStack::new(ELYTRA, 1);
    stack.damage = s.damage;
    Some(stack)
}
pub fn can_glide(game: &Game<'_>) -> bool {
    if !game.on(ID) {
        return false;
    }
    if game.remote.is_some() {
        return state(game).is_some_and(State::ready);
    }
    actor_stack(game)
        .is_some_and(|s| horizon_client::item_sync::can_glide_using(&s, "chest", game.res.items()))
}
pub fn actor_stack(game: &Game<'_>) -> Option<ItemStack> {
    if game.remote.is_some() || !game.on(ID) {
        return None;
    }
    stored(game, owner(game)?)?.stack
}
use horizon_core::nbt::Tag;
use horizon_items::item_nbt::{item_from_persistent_nbt, item_to_nbt};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
};

#[derive(Clone)]
struct Slot {
    revision: u32,
    stack: Option<ItemStack>,
}
impl Slot {
    fn view(&self, game: &Game<'_>) -> State {
        let (damage, maximum) = self
            .stack
            .as_ref()
            .map(|s| (s.damage, game.items().stack_max_damage(s)))
            .unwrap_or_default();
        State {
            revision: self.revision,
            equipped: self.stack.is_some(),
            damage,
            maximum,
        }
    }
}
// Reads for flight run every tick. Only access storage on first use and on changes.
// Each world and player has its own file. The old single-owner text slot can be
// read only by the integrated owner, and only before the first NBT commit.
static SLOTS: LazyLock<Mutex<BTreeMap<PathBuf, Slot>>> =
    LazyLock::new(|| Mutex::new(BTreeMap::new()));
pub fn clear() {
    if let Ok(mut all) = SLOTS.lock() {
        all.clear();
    }
}
fn path(game: &Game<'_>, id: u128) -> Option<PathBuf> {
    if game.remote.is_some() || id == 0 || game.world_root.as_os_str().is_empty() {
        return None;
    }
    Some(game.world_root.join(ID).join(format!("{id:032x}.nbt")))
}
fn legacy(game: &Game<'_>, id: u128) -> Option<ItemStack> {
    let primary = game
        .lan
        .as_ref()
        .and_then(|l| l.hub.singleplayer_owner)
        .or_else(|| {
            game.level
                .player_uuid
                .map(horizon_client::lan::playerdata::ints_uuid)
        });
    if primary != Some(id) {
        return None;
    }
    let text = elytra_slot::load_bay_in(&game.world_root.join(ID))?;
    if text.count != 1 {
        return None;
    }
    let mut stack = ItemStack::new(ELYTRA, 1);
    stack.damage = text.damage;
    let mut extra = horizon_items::item_data::StackData::default();
    extra.enchantments = text
        .ench
        .into_iter()
        .map(|(id, lvl)| (id.into(), lvl))
        .collect();
    extra.repair_cost = text.repair;
    stack.extra = Some(std::sync::Arc::new(extra));
    Some(stack)
}
fn decode(bytes: &[u8]) -> Option<Option<ItemStack>> {
    if bytes == [0] {
        return Some(None);
    }
    let (tag, n) = Tag::from_network_bytes(bytes, Some(2 * 1024 * 1024)).ok()?;
    if n != bytes.len() {
        return None;
    }
    let stack = horizon_core::provenance::with_disk_codec(|| item_from_persistent_nbt(&tag))?;
    (stack.item.as_ref() == ELYTRA && stack.count == 1).then_some(Some(stack))
}
fn stored(game: &Game<'_>, id: u128) -> Option<Slot> {
    let key = path(game, id)?;
    let mut entries = SLOTS.lock().ok()?;
    if let Some(value) = entries.get(&key) {
        return Some(value.clone());
    }
    let stack = match fs::read(&key) {
        Ok(bytes) => decode(&bytes)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => legacy(game, id),
        Err(_) => return None,
    };
    let slot = Slot {
        revision: (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .subsec_nanos())
            & protocol::MASK,
        stack,
    };
    entries.insert(key, slot.clone());
    Some(slot)
}
fn write_slot(file: &Path, stack: Option<&ItemStack>) -> io::Result<()> {
    let bytes = if let Some(s) = stack {
        let tag = horizon_core::provenance::with_disk_codec(|| item_to_nbt(s));
        let body = tag
            .to_network_bytes()
            .map_err(|_| io::ErrorKind::InvalidData)?;
        let check = decode(&body).flatten().ok_or(io::ErrorKind::InvalidData)?;
        if horizon_core::provenance::with_disk_codec(|| item_to_nbt(&check)) != tag {
            return Err(io::ErrorKind::InvalidData.into());
        }
        body
    } else {
        vec![0]
    };
    let parent = file.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(parent)?;
    let temp = file.with_extension(format!("{}.new", std::process::id()));
    let mut out = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temp)?;
    let result = (|| {
        out.write_all(&bytes)?;
        out.sync_all()?;
        drop(out);
        if fs::read(&temp)? != bytes {
            return Err(io::ErrorKind::InvalidData.into());
        }
        fs::rename(&temp, file)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}
fn commit(game: &Game<'_>, id: u128, expected: u32, next: Option<ItemStack>) -> Option<Slot> {
    let key = path(game, id)?;
    let mut entries = SLOTS.lock().ok()?;
    let slot = entries.get_mut(&key)?;
    if slot.revision != expected {
        return None;
    }
    if let Err(e) = write_slot(&key, next.as_ref()) {
        eprintln!("Elytra Slot: slot save refused ({:?})", e.kind());
        return None;
    }
    slot.revision = expected.wrapping_add(1) & protocol::MASK;
    slot.stack = next;
    Some(slot.clone())
}
fn publish(game: &Game<'_>, id: u128, slot: &Slot) {
    if let Some(guest) = game
        .lan
        .as_ref()
        .and_then(|l| l.hub.guests.iter().find(|g| g.placed && g.uuid == id))
    {
        guest.send(&C::CustomPayload(CustomPayload {
            channel: CHANNEL.into(),
            data: slot.view(game).encode(),
        }));
    }
}
fn valid(game: &Game<'_>, s: Option<&ItemStack>) -> bool {
    s.is_none_or(|s| {
        s.item.as_ref() == ELYTRA
            && s.count == 1
            && !game.quarantine_holds(s)
            && !game.item_enchantments().prevents_armor_change(s)
    })
}
pub fn receive(game: &mut Game<'_>, conn: u32, packet: &S) -> bool {
    let S::CustomPayload(p) = packet else {
        return false;
    };
    let register = p.channel == "minecraft:register" && protocol::advertised(&p.data);
    if !game.on(ID) || (!register && p.channel != CHANNEL) || game.remote.is_some() {
        return false;
    }
    let consume = !register;
    let Some(host) = game.lan.as_ref() else {
        return consume;
    };
    let Some(index) = host
        .hub
        .guests
        .iter()
        .position(|g| g.conn == conn && g.placed)
    else {
        return consume;
    };
    let guest = &host.hub.guests[index];
    let id = guest.uuid;
    let Some(before) = stored(game, id) else {
        return consume;
    };
    if register || p.data.as_slice() == [HELLO] {
        publish(game, id, &before);
        return consume;
    }
    let Some(rev) = protocol::clicked(&p.data) else {
        return consume;
    };
    if rev == before.revision
        && !guest.dead
        && guest.health > 0.0
        && !guest.spectator()
        && guest.client_loaded()
        && guest.menu.is_none()
        && host.menus.get(&conn).is_none_or(|m| m.station.is_none())
        && (guest.carried.is_some() || before.stack.is_some())
        && valid(game, guest.carried.as_ref())
        && valid(game, before.stack.as_ref())
        && guest
            .carried
            .as_ref()
            .is_none_or(|s| horizon_client::item_sync::can_glide_using(s, "chest", game.items()))
        && let Some(after) = commit(game, id, rev, guest.carried.clone())
    {
        let hub = &mut game.lan.as_mut().unwrap().hub;
        hub.guests.update(index, |g| {
            g.carried = before.stack;
            g.sent_carried = None;
        });
        hub.sync_carried(index);
        publish(game, id, &after);
    } else {
        let hub = &mut game.lan.as_mut().unwrap().hub;
        hub.guests.update(index, |g| g.sent_carried = None);
        hub.sync_carried(index);
        publish(game, id, &before);
    }
    consume
}
fn host_click(game: &mut Game<'_>) {
    let Some(id) = owner(game) else { return };
    let Some(before) = stored(game, id) else {
        return;
    };
    if valid(game, game.carried.as_ref())
        && valid(game, before.stack.as_ref())
        && (game.carried.is_some() || before.stack.is_some())
        && game
            .carried
            .as_ref()
            .is_none_or(|s| horizon_client::item_sync::can_glide_using(s, "chest", game.items()))
        && commit(game, id, before.revision, game.carried.clone()).is_some()
    {
        game.carried = before.stack;
    }
}
pub fn replace_actor_stack(game: &Game<'_>, previous: &ItemStack, stack: ItemStack) -> bool {
    if let Some(id) = owner(game)
        && let Some(slot) = stored(game, id)
        && slot.stack.as_ref() == Some(previous)
        && let Some(next) = commit(game, id, slot.revision, Some(stack))
    {
        publish(game, id, &next);
        return true;
    }
    false
}
