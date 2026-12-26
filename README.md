# Elytra Slot

This MCR adaptation of hakergeniusz/elytra_slot 0.4.1 targets Minecraft 26.4.1.
Place wings in the survival inventory slot beside the player model. The chestplate
stays equipped. The slot is stored with the local save and survives death.
Upstream stores damage, enchantments and repair cost. It does not apply flight wear.
Connections with server-owned inventories need separate server support. The client
keeps the slot read-only there.

Build with `./dev mods elytra_slot` from the MCR workspace.

## Credits

- [Elytra Slot](https://github.com/illusivesoulworks/elytraslot) by
  [Illusive Soul Works](https://github.com/illusivesoulworks) — the original
  mod for Forge/NeoForge (Curios) and Fabric (Trinkets), LGPL-3.0-or-later.
  This project is an independent clean-room reimplementation of its idea for
  [Horizon](https://github.com/horizon-rust/horizon); no original code.
- Licensed MIT, see [LICENSE](LICENSE).

Copyright (c) 2026 hakergeniusz
