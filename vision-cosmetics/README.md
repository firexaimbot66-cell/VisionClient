# Vision Client cosmetics — original & free

Every item here is an **original Vision Client design** (names, cape artwork,
aura recipes, models) — nothing is copied from Polyfrost/OneClient's store,
and everything is **free for every player**: no prices, no ownership, no
unlocks.

## Catalog v3 (88 items, `catalog.json`)

Quality rebuild — original painted designs (regenerate with
`generate_v3.py`), nothing copied from other cosmetic stores.

- **20 capes** (smooth HD 512x256, **8 animated** 8-frame sheets): Katana
  Ink + Moonlight Sky (FIRE's uploaded cloaks), Aurora Veil, Galaxy Spiral,
  Sakura Storm, Storm Lightning, Great Wave, Ember Phoenix, Soul Wisps,
  Starfall, Dragon Moon, Wolf Moon, Royal Crown, Ocean Abyss, Sunset
  Peaks, Frost Crystal, Void Ender, Golden Sun, Forest Spirit, Crimson Torii
- **16 auras** with particle recipes: Fire Ring, Soul Flames, Ender Drift,
  Heart Orbit, Snow Globe, Sakura Drift, Music Notes, Lightning, Bubble
  Halo, Starfall, Smoke Veil, Magic Runes, Rain Cloud, Leaf Swirl, Glow
  Dust, Dragon Breath
- **8 wings, 8 hats, 10 emotes, 6 pets, 4 glasses, 4 nameplates,
  3 shoulder, 3 backpack, 3 boots, 3 gloves**

See `preview.png` for the cape designs.

## Pieces

| Piece | Status |
|---|---|
| `catalog.json` + cape textures | ✅ done |
| `backend/server.js` (equip/sync API, zero dependencies) | ✅ done + tested |
| `mod/` Fabric mod (aura rendering + outfit sync) | 🟡 starter source — compile against the shipped MC version, test in-game |
| Cape/wings/hat 3D model rendering in the mod | ⏳ next step |
| Wardrobe UI reading this catalog instead of Polyfrost's store | ✅ done (polyplus vision.rs) |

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
