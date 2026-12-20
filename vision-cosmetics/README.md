# Vision Client cosmetics — original & free

Every item here is an **original Vision Client design** (names, cape artwork,
aura recipes, models) — nothing is copied from Polyfrost/OneClient's store,
and everything is **free for every player**: no prices, no ownership, no
unlocks.

## Catalog (105 items, 73 animated, `catalog.json`)

- **18 capes** (smooth HD 512x256, 12 animated) with generated textures in `assets/capes/`: Sky Purr, Vision
  Eye, Cloud Nine, Starlight Drift, Tide Runner, Frost Whisker
- **19 auras** with original particle recipes: Bubble Halo, Pawprint Trail,
  Cloud Puffs, Aurora Ribbons, Snow Globe, Firefly Orbit, Starfall
- **4 wings**: Cloud, Crystal Shard, Sky Butterfly, Mecha Jet
- **4 hats**: Cat Ears, Sky Halo, Cloud Cap, Vision Visor
- **6 emotes**: Friendly Wave, Purr Dance, Sit & Chill, Victory Spin,
  Respectful Bow, Heart Hands
- **Pets/shoulder**: Mini Vision Cat, Cloud Buddy, Snow Owl
- **Nameplates, backpack, boots, gloves**: Sky/Cloud nameplates, Cat
  Backpack, Cloud Step Boots, Paw Gloves

See `preview.png` for the cape designs and aura colors.

## Pieces

| Piece | Status |
|---|---|
| `catalog.json` + cape textures | ✅ done |
| `backend/server.js` (equip/sync API, zero dependencies) | ✅ done + tested |
| `mod/` Fabric mod (aura rendering + outfit sync) | 🟡 starter source — compile against the shipped MC version, test in-game |
| Cape/wings/hat 3D model rendering in the mod | ⏳ next step |
| Wardrobe UI reading this catalog instead of Polyfrost's store | ⏳ next step |

## Backend

```sh
cd backend && node server.js   # PORT env, default 3210, no npm install
```

- `GET /catalog` — the free catalog
- `GET /player/:uuid` — a player's equipped outfit
- `POST /player/:uuid/equip` — `{slot, itemId}` (null itemId = unequip)
- `GET /players?uuids=a,b,c` — outfits for syncing other players

Host it on FIRE's panel (Node app, start file `server.js`) and point the
mod's `BACKEND` constant + the launcher at its public URL.

## Mod

Fabric client mod in `mod/`. Pin versions in `mod/gradle.properties` to the
Minecraft version Vision Client ships, `./gradlew build`, and bundle the jar
with the client's modpack so every Vision Client player has it — that's how
players see each other's cosmetics.
