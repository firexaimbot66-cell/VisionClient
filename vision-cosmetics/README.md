# Vision Client cosmetics — free, local, no generated catalog

Reset 2026-12-21 at FIRE's request: the generated v3 catalog (88 items) was
removed — capes were glitched, nothing rendered in-game, no real previews.
Its art and generator are archived in `removed-v3/` (not shipped, not
embedded in the launcher).

## Catalog v4 (16 items, `catalog.json`)

- **2 capes** — Katana Ink + Moonlight Sky, FIRE's own uploaded cloaks
  (512x256 textures in `assets/capes/`, card art embedded in the launcher).
- **14 auras** — definitions only: Minecraft's own particle type names
  (`minecraft:flame`, `minecraft:soul_fire_flame`, `minecraft:portal`,
  `minecraft:dragon_breath`, `minecraft:smoke`, `minecraft:enchant`,
  `minecraft:rain`, `minecraft:snowflake`, `minecraft:heart`,
  `minecraft:note`, `minecraft:cherry_leaves`, `minecraft:bubble`,
  `minecraft:glow`, `minecraft:electric_spark`) plus spawn-pattern params
  (`pattern`: ring/orbit/rise, `radius`, `rate`, `rise`, `speed`). No
  textures copied or generated — the game renders its own particles.
  **In-game aura rendering still needs the Vision cosmetics Fabric mod
  phase**; the launcher equips/persists them today.

Store cosmetics (free + paid) are **not** in this catalog and are never
copied or unlocked here: they live in Vision Plus in-game, purchased from
Polyfrost. The Wardrobe says so at the top of the cosmetics list.

## Player uploads

Players upload their own cape (512x256 / 1024x512 PNG, classic 64x32 /
128x64 also accepted) or wings (square power-of-two PNG, 64–1024) from the
Wardrobe ("Upload cape" / "Upload wings"). Local only, no network:
textures land in `<config_dir>/vision-cosmetics/uploads/<uuid>/`, entries
persist in `<config_dir>/vision-cosmetics/<uuid>.json` (ids 20000+), equip
like catalog items, preview on the 3D player model, and appear in
`<uuid>.outfit.json` as `upload:<kind>:<file>` plus an `uploads` map for
the future in-game mod. Other players seeing uploads needs that mod phase.

## Pieces

| Piece | Status |
|---|---|
| `catalog.json` (v4) + 2 cape textures | done |
| Wardrobe UI: catalog, uploads, Vision Plus note, 3D preview | done (launcher) |
| `backend/server.js` (equip/sync API, zero dependencies) | from v3 era — catalog it serves is now v4; not wired to uploads |
| `mod/` Fabric mod (aura rendering + outfit sync) | starter source — cape textures trimmed to the 2 kept cloaks; needs the in-game phase to render auras/uploads for real |
| Removed v3 art/generator | `removed-v3/` |
