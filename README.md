# Elytra Slot

This MCR adaptation of hakergeniusz/elytra_slot 0.4.1 targets Minecraft 26.4.1.
Place wings in the survival inventory slot beside the player model. The chestplate
stays equipped. The slot is stored with the local save and survives death.
The integrated server stores full stacks per player and world. Flight uses normal
durability and respects Unbreaking and Mending. Compatible servers advertise
`mcr:elytra_v1` and own the slot. Other servers keep vanilla inventory behavior.
The client requests a swap by revision and waits for server confirmation.
An older local bay.txt can be read by the world owner only.

Build with `./dev mods elytra_slot` from the MCR workspace.

## Credits

- [Elytra Slot](https://github.com/illusivesoulworks/elytraslot) by
  [Illusive Soul Works](https://github.com/illusivesoulworks) — the original
  mod for Forge/NeoForge (Curios) and Fabric (Trinkets), LGPL-3.0-or-later.
  This project is an independent clean-room reimplementation of its idea for
  [Horizon](https://github.com/horizon-rust/horizon); no original code.
- Licensed MIT, see [LICENSE](LICENSE).

Copyright (c) 2026 hakergeniusz
