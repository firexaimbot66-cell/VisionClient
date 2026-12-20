# Vision Client — rebrand notes

Fork of Polyfrost OneClient/OneLauncher v2.16.0 (GPL-3.0), rebranded
2026-12-20 for FIRE.

## Changed

- **Name:** every user-visible "OneClient"/"OneLauncher" string (473 + 25
  occurrences) is now **Vision Client** — UI, English translations, window
  wordmark, installer product name. Version reset to **1.0.0**.
- **App ID / publisher:** `fun.firexcloud.VisionClient`, publisher FIRE.
- **Logo:** FIRE's cat image — full icon set regenerated (`icon.ico` with 6
  sizes, PNGs 32–512, tray icon, macOS `.icns`), navbar/startup wordmark
  (`assets/logo.svg`) is cat + "VISION CLIENT" in navy/light-blue.
- **Theme:** default is now the light theme, recolored light blue + white
  (page `#EAF5FF`, white cards, accent `#1E9BFF`). Dark variant is deep navy
  with light-blue accent. "PolyGlass" themes renamed "Vision".
- **Updater:** self-update hard-disabled and the endpoint no longer points at
  Polyfrost's GitHub releases, so Vision Client can never update itself back
  into official OneClient. Re-enable only with our own signed release feed.
- **Crash reporting:** Polyfrost's Sentry DSN removed; reporting stays off
  unless `VISIONCLIENT_SENTRY_DSN` is set at build time.
- **Links:** Polyfrost Discord/TOS/privacy/homepage links now point at
  `dash.firexcloud.fun/vision-client/...` placeholders — those pages still
  need to be created.

## Deliberately NOT renamed (invisible to users, renaming breaks the build)

- Crate/package names (`oneclient_app`, `oneclient_core`, …), i18n keys
  (`oneclient.wardrobe.…`), `ONECLIENT_*` env vars, internal type names.
- `LICENSE`, `ATTRIBUTION.md`, `CHANGELOG.md` — GPL-3.0 requires keeping the
  original copyright/attribution, and a distributed fork must stay open-source.

## Still running on Polyfrost's backend (needs our own before public release)

- Mod metadata / bundles: `meta.polyfrost.org`, `data-v2.polyfrost.org`
  (the mod browser breaks without these today).
- Wardrobe/cosmetics, friends, parties: `plus.polyfrost.org` ("Vision Plus"
  in the UI is still their service underneath).
- Non-English translations are downloaded from Polyfrost's CDN and will still
  say "OneClient" until we host our own.
- Microsoft login client ID, Discord Rich Presence app ID, and the embedded
  CurseForge API key are Polyfrost's. A public release needs FIRE's own —
  Microsoft/Minecraft login approval is the hard one.

## Cosmetics

The source **does** contain a full Wardrobe: capes, wings, aura, emotes,
backpacks, glasses, gloves, hats, boots, shoulder pets, pets, nameplates and
effects (`CosmeticType` in `packages/oneclient_polyplus/src/api.rs`), with
preview, outfits, cart and checkout in the UI.

But the catalog, ownership and equipping all live on Polyfrost's paid store
backend. Unlocking their paid items for free by patching the client would be
bypassing their store, and equip calls are server-side anyway — so that is
not done here.

### Our own free cosmetics (the real way, phase 2)

Everything free, our own items, visible in-game. That needs two new pieces
the launcher alone cannot provide:

1. **A Fabric mod** (per Minecraft version we support) that renders the
   cosmetics in-game: cape cloth, wings, aura particles, emotes/animations,
   hats, pets, nameplates. The launcher installs/updates it like any other
   bundled mod.
2. **A small backend** (can run on FIRE's existing hosting) storing each
   player's equipped outfit by Minecraft UUID, so other Vision Client users
   see each other's cosmetics. The Wardrobe UI then reads our catalog
   (all items price 0 / owned by everyone) instead of Polyfrost's.

Starter free catalog to build first: Vision cape (light blue/white + cat),
cat ears hat, angel + dragon wings, heart/star/snow aura, wave/dance/sit
emotes, cat shoulder pet, glowing nameplate. Assets (models/textures/
animations) are created by us, so there are no licensing problems.

Until phase 2, the Wardrobe tab shows Polyfrost's store as-is.

### Update 2026-12-20 (same day)

FIRE chose original cosmetics over anything resembling Polyfrost's store.
`vision-cosmetics/` now contains our own free catalog (35 items: 6 capes with
generated textures, 7 original auras, wings, hats, emotes, pets, nameplates),
a tested zero-dependency backend (`backend/server.js`), and a Fabric mod
starter that renders the auras in-game and syncs outfits. Windows installer
build is one click via `.github/workflows/vision-client-windows.yml`
(Actions tab -> Run workflow -> download the artifact).
