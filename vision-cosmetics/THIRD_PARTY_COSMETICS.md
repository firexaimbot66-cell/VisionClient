# Third-party cosmetics — staging (NOT integrated, NOT pushed)

Checked live 2026-12-22. Nothing here is in the Vision catalog yet.
Catalog format inspected: `VisionClient/vision-cosmetics/catalog.json`
(version 4; items have id/name/type/description/price/free, capes add
texture + texture_size [512,256] + smooth/animated; card art in
`packages/oneclient_polyplus/assets/vision/` is 256x256, cape card =
flat front artwork rectangle on solid bg, per make_wardrobe_art.py).
Current catalog types are only `cape` and `aura` — hat/wings/emote
entries below need renderer/Wardrobe type support before integration.
FIRE hates flat aura icon cards, so no aura-icon items are proposed.

## BLOCKER — asset conversion not done

The five GitHub repos were shallow-cloned to /tmp for inspection, and
the clone result failed an execution-risk security check. Per that
notice, files from those clones must not be copied/moved into the
workspace, extracted, loaded, or processed without FIRE's explicit
go-ahead. So: licenses and inventories below are verified live via
GitHub/Modrinth APIs and raw license/README text, but **no texture,
model, or emote file has been copied into this staging folder, and no
card art has been generated yet.** Quality/dimension checks on the
actual art are therefore still pending. Next step needs FIRE to say
go ahead with processing the downloaded data files (PNG/JSON/models
only, no code execution), or approve re-downloading individual asset
files directly from the raw URLs listed per source.

## 1. CreatoCapes — public domain statement — 9 capes

- Creator: Cre8to-Team (github.com/Creatomat/CreatoCapes, archived)
- Source: https://github.com/Creatomat/CreatoCapes/tree/main/Capes
- License proof (live 2026-12-22): repo `LICENSE` file contains only
  "Public Domain". README NOTICE: "all code and files under this
  project are now completely open source (ignore the LICENSE file in
  the relevant repos and files), feel free to modify, distribute or
  use this data as you see fit" and "This project is free to use,
  modify and distribute as you see fit, the LICENSE files in the
  relevant repos and files are invalid as of 25th May 2024".
  https://raw.githubusercontent.com/Creatomat/CreatoCapes/main/README.md
- Inventory (API tree): Capes/{alchemy,creeper,moon,nature,
  pickaxe_diamond,pickaxe_iron,spider,sun}_slim.png + crimson.png
  (9 designs) + template_slim.png.
- Proposed: 8 capes (alchemy, crimson, moon, nature, diamond pickaxe,
  iron pickaxe, spider, sun). Changes planned: convert slim-skin cape
  texture to Vision 512x256 cape UV (front at 8,8 sized 80x128 as in
  make_wardrobe_art.py), flat front-art 256x256 card from the actual
  texture, credit line "Source: CreatoCapes / Made by: Cre8to-Team
  (public domain)".
- Skipped: template_slim.png (blank template, not a design);
  creeper_slim.png (depicts Mojang's creeper — Mojang-copy risk,
  excluded per instructions). Spider/pickaxe designs depict generic
  Minecraft subjects; flag for FIRE's visual/IP call at quality check.

## 2. More Hats — CC-BY-4.0 — hats (Modrinth YQFHgeFv)

- Creator: Modrinth project owner `oiioooiiiooi`
  (https://modrinth.com/resourcepack/more-hats). Note: a third-party
  licenses page found in search credits different names; Modrinth's
  own member list is the source used here — confirm credit name with
  the project page before shipping.
- License proof (live): Modrinth API `license: {id: "CC-BY-4.0",
  name: "Creative Commons Attribution 4.0 International"}` for project
  YQFHgeFv. License: https://creativecommons.org/licenses/by/4.0/
  (share/redistribute allowed with credit + license link + changes note).
- Inventory (project body, live): 76 named variants — 15 regular
  (arched crown, banana, bunny mask, deer antlers, ghost, halo of the
  sun, hotdog, imp horns, jester hat, knight helmet, maniac mask,
  nutcracker hat, traffic cone, trash lid, TV), 46 colored variants
  (cap, christmas hat, chef hat, cowboy hat, crown, wolf ears, beanie,
  miner hat, sombrero, scarf, straw hat, ushanka, witch hat, top hat),
  15 height variants (cigarette, groucho glasses, dwarf face,
  sunglasses, diving mask, each [1]-[3]). Latest file:
  MoreHats-v2.0-OldVersions.zip, 1,090,971 bytes, 2026-12-17.
  Resource-pack carved-pumpkin rename models — conversion to Vision
  hat format is real work; models not yet inspected (blocker above,
  and the zip was not downloaded/extracted).
- Proposed shortlist pending visual quality check: regular + colored
  hats only. Skipped outright: Cigarette [1-3] (smoking item),
  Groucho glasses (named-person likeness). Height-variant duplicates
  ([1]/[2]/[3] of same item) should collapse to one entry each.
  Novelty items (hotdog, trash lid, TV, banana) are quality risks —
  FIRE to eyeball before including. Changes planned: model/texture
  conversion, 256x256 card rendered from the actual model texture,
  per-item credit + CC-BY-4.0 link.

## 3. Emotecraft community emotes — CC0-1.0 — 45 emotes

- Creator: community contributors via KosmX/Emotecraft-emotes
  (archived). Per-emote author fields inside each JSON still need
  extraction for credit lines (CC0 does not legally require credit;
  give it anyway).
- License proof (live): GitHub API license `cc0-1.0` /
  "Creative Commons Zero v1.0 Universal"; repo LICENSE is the full
  CC0 1.0 legal code. https://github.com/KosmX/Emotecraft-emotes
  README: "This is the pulic respository to find, download, ~~and
  add~~ community made emotes". Discord-shared emotes are NOT covered.
- Inventory (API tree): 45 JSON emotes in emotes/ (sit, sitting,
  cool_sit, bend_sit, campfire_sit1, bow1, bow2, dab, the_dab, floss,
  floss_dance3, orange justice, take the l, tpose, hug, heart,
  hearthands, headspin, headball, headyeet, jumping jacks, jump,
  lean, lay_down5, lookaround, make_gestures, meditation_fly,
  meeting, nervous, penguin, club_penguin_dance, selfie, shake,
  grace, cross, F, Inspect, into_pieces, hunchback, item, lejat,
  narutonew, do_eternal_rest_and_respawn, BPS_bloop, Twerk).
- Skipped: NSFW/fap.json + NSFW/fap2.json (excluded as instructed).
  Flagged for FIRE/IP review: Twerk; Fortnite-origin dances
  (floss, orange justice, take the l, dab) and narutonew /
  club_penguin_dance (franchise references) — CC0 covers the file,
  not the underlying dance/franchise. Emote playback needs an
  Emotecraft-compatible animation system in Vision (the Emotecraft
  mod itself is GPL — only these emote files are CC0); staging only.

## 4. pau101 Wings — MIT — 10 wing textures

- Creator: Paul Fulham (pau101). https://github.com/pau101/Wings
- License proof (live): LICENSE.md read in full — standard MIT,
  "Copyright (c) 2018 Paul Fulham", "Permission is hereby granted,
  free of charge, to any person obtaining a copy of this software and
  associated documentation files (the "Software"), to deal in the
  Software without restriction, including without limitation the
  rights to use, copy, modify, merge, publish, distribute,
  sublicense, and/or sell copies of the Software", condition: include
  copyright + permission notice. **No asset exclusion in LICENSE.md.**
  Scope caveat: MIT text says "software and associated documentation
  files"; it is the repo's only license and covers the repo as
  distributed, but it does not name textures explicitly — ship the
  notice verbatim with the assets.
- Inventory (API tree): 10 entity wing textures (angel, bat, blue
  butterfly, dragon, evil, fairy, fire, monarch butterfly, parrot,
  slime) under assets/wings/textures/entity/, plus 10 bottle item
  icons (not cosmetics — skip) and Java model code (not copied).
  Wing geometry is in Java code, so Vision needs its own wing model;
  textures alone are not a drop-in cosmetic.
- Proposed: all 10 textures staged with MIT notice, card art from
  actual texture. Changes: texture copied as-is, card generated,
  credit "Source: Wings / Made by: Paul Fulham (pau101), MIT".

## 5. NEW FIND: Finery — MIT — capes/wings/hats (search 2026-12-22)

- Creator: V_eno (ismaildzf). https://github.com/ismaildzf/finery
  (also Modrinth/CurseForge "Finery - 3D Capes & Wings").
- License proof (live): root LICENSE = MIT, "Copyright (c) 2026
  Finery contributors", standard grant incl. use/copy/modify/
  distribute/sell with notice included. README: "## License & Author
  — MIT — Developed by **V_eno** (`ismaildzf`)." No asset exclusion
  found in README. Same MIT "software" wording caveat as Wings.
- Inventory (API tree): 11 cape textures (azure, crimson, dragon,
  emerald, enchanter, pharaoh, pirate, totem, void, warden, wither),
  9 head models + textures (crown, demon horn, dragon horns,
  eye patch, eye wrap x16 colors, headband, imp horns, ram horns,
  wizard hat), wing/cape/hat item textures, charm textures (celestial
  halo, devil tail, floating grimoire, kitsune mask, sage orbs,
  soul lantern), scarf/necklace items. 436 files total.
- Proposed pending quality check: capes + headwear + wings first.
  Flagged: warden/wither/totem/enchanter capes are Mojang-mob themed
  (visual/IP call for FIRE). This is the strongest new source —
  modern, 3D-model based, MIT — but conversion from its item/head
  model JSON to Vision format is unscoped until files can be read.

## 6. NEW FIND: ButterflyWings — MIT — 1 wing set (Figura avatar)

- Creator: Gakuto1112. https://github.com/Gakuto1112/ButterflyWings
  (archived). LICENSE = MIT, "Copyright (c) 2023 Gakuto1112", no
  asset exclusion seen.
- Inventory: models/{butterfly,main,palette}.bbmodel + textures
  (base, edge, feeler, palette, pattern, tatter_hard, tatter_soft).
- Skipped: textures/for_modeling/steve.png (Mojang skin). Figura
  avatar format — heavy conversion for a single wing set; lowest
  priority, listed for completeness.

## Searched and rejected (one web search, 2026-12-22)

- CosmeticsPlus (sqware-gg, Apache-2.0): particle/aura config plugin,
  no cape/hat/wings art; also outside CC0/CC-BY/MIT scope and FIRE
  hates flat aura cards. Not taken.
- CobblemonMoreCosmetics (MIT): Pokemon IP designs. Not taken.
- Pi's Cosmetics / 3790's Fashion (MIT): cosmetic engines, no asset
  catalog to take. Not taken.
- Awerial's Pack Editor: All Rights Reserved. Not taken.
- Alpha Visuals licenses page: a third party's attribution list, not
  a license grant; used only as a lead, verified each source directly.

## Counts

- License-verified sources: 6 (CreatoCapes, More Hats, Emotecraft
  emotes, pau101 Wings, Finery, ButterflyWings).
- Proposed items pending asset processing + quality check:
  8 capes (Creato) + up to ~61 hat variants (More Hats, before
  shortlist/quality cuts) + 45 emotes (before IP cuts) + 10 wing
  textures (Wings) + 11 capes / 9 headwear / wings (Finery) +
  1 butterfly wing set.
- Skipped: creeper cape, cape template, 2 NSFW emotes, cigarette and
  groucho-glasses hats, Wings bottle icons, ButterflyWings steve.png,
  plus rejected sources above.
- Assets actually copied into staging: **0** (blocker above).
  `catalog-staging.json` lists proposed entries with planned paths;
  it is not integrated into the live catalog and nothing was pushed.

## INTEGRATED 2026-12-22 (FIRE approved data processing)
- Finery 11 capes integrated into Wardrobe catalog (ids cape-finery-*),
  card art from actual cape front artwork, cape UV textures as-is
  (512x256). Credit in each item description + MIT notice above.
- CreatoCapes DROPPED at quality check: 64x64 slim textures, tiny
  pixel-icon designs — below FIRE's quality bar (pixelated).
- More Hats / Emotecraft / pau101 Wings / ButterflyWings: staged
  only — Wardrobe renderer types are cape/aura only; hats/wings/emotes
  need renderer support before integration. No assets copied for these.

## INTEGRATED 2026-12-22 (round 2): Chaos Client wings — MIT — 14 wings

- Creator: ChaoscraftSMP. Source: https://github.com/Schuhfinn55/chaos-client
- License proof (read in repo 2026-12-22): root `LICENSE` = MIT,
  "Copyright (c) 2025-2026 ChaoscraftSMP", standard grant incl.
  use/copy/modify/merge/publish/distribute/sublicense/sell, condition:
  include copyright + permission notice. README states the client is an
  independent implementation with no foreign designs/logos/texts.
  No asset exclusion found.
- Integrated 14 of 26 wing sprites (128x64 PNG, detailed feathered /
  dragon / butterfly designs; quality-checked on a contact sheet —
  not 64x32 pixel-icon capes): Angel, Aurora, Butterfly, Crystal,
  Demon, Fairy, Galaxy, Inferno, Neon, Phoenix, Seraph, Shadow,
  Tempest, Void (ids wings-chaos-*, catalog ids 10027-10040).
  Original textures as-is in `vision-cosmetics/assets/wings/chaos-*.png`;
  Wardrobe card art (256x256, dark bg) generated from the actual sprite
  in `packages/oneclient_polyplus/assets/vision/wings-chaos-*.png`.
  Credit in each item description: "Source: Chaos Client / Made by:
  ChaoscraftSMP, MIT license." In-game wings rendering is the cosmetics
  mod phase (same status as auras); Wardrobe card/equip works now.
- MIT notice: Copyright (c) 2025-2026 ChaoscraftSMP. Permission is
  hereby granted, free of charge, to any person obtaining a copy of
  this software and associated documentation files (the "Software"), to
  deal in the Software without restriction, including without
  limitation the rights to use, copy, modify, merge, publish,
  distribute, sublicense, and/or sell copies of the Software, subject
  to including the copyright and permission notices in all copies or
  substantial portions. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT
  WARRANTY OF ANY KIND.

## Round 2 search — checked and NOT taken (2026-12-22)

- No additional HD cape pack found beyond Finery. GitHub license-filtered
  search (cape/capes/cosmetics/cloak/wings/hats x MIT/CC0/CC-BY) +
  Modrinth resourcepack/mod search (cape/cosmetics/elytra/wings/hats).
- Koi Atelier (hamnnnyy, MIT): 5 capes but 64x32, front art 10x16 px —
  pixelated, same quality fail as CreatoCapes. Not taken.
- CosmeticsLite (PunJedi, MIT): 27 capes 64x32 pixel art, several
  Mojang/creeper/official-cape copies a MIT badge cannot license.
  Not taken.
- VoidCapes (pixo2000, CC0): code only, no cape PNGs in repo.
- Hex (SaaranshDx, MIT): one test/legacy cape only.
- Luna's Cosmetics (AttackStudios, MIT), Quark's Cosmetics (QuarkOS,
  MIT), Neoloxal's Cosmetics (MIT): 16-64px pixel hat/wing model
  textures, no capes, below quality bar / renderer conversion.
- BuildMC Cosmetics (coding-jona, MIT): single crystal-wings mesh
  texture, geometry-dependent. Not taken.
- Skanda-P-R Cape Resource Pack (MIT badge): copies of official
  Mojang/MINECON capes — not licensable by the repo. Not taken.
- Quark's Capes (MIT): LabyMod gallery is try-on only, nothing bundled
  (their README says so). Not taken.
- Modrinth cape/elytra packs under MIT/CC-BY (Vanilla Collective
  elytra, Red Hero, Snowy Elytras, Elytra to Crow Wings, emissive
  Mojang-cape packs): 64x32 elytra recolors or Mojang-cape derivatives.
  Not taken. Better/Holiday Cosmetics (Modrinth MIT, no source repo /
  LICENSE file to verify). Tailor (ManufacturingSaw) repo unreachable.

## INTEGRATED 2026-12-22 (round 3): ezclient HD capes — MIT — 13 capes

- Creator: ezclient contributors. Source:
  https://github.com/ezclient/ezclient (backend/textures/capes/)
- License proof (read in repo 2026-12-22): root `LICENSE` = MIT,
  "Copyright (c) 2026 ezclient contributors", standard grant incl.
  use/copy/modify/merge/publish/distribute/sublicense/sell, condition:
  include copyright + permission notice. README License section:
  "The source code is released under the MIT License: you may use,
  change and share it, also in your own projects, as long as the
  license text stays included." Exclusion: "The ezclient name and
  logos (branding/, the logo images in docs/, launcher/assets/ and
  the mod's textures/gui/) are not part of that license." Cape
  textures under backend/ are not in the exclusion; the three
  ez-branded capes (ezclient, ezclient_gold, ez_neon) were skipped
  anyway to stay clear of the name/logo carve-out.
- Inventory: 43 capes, 19 HD at 256x128, rest 64x32 pixel (dropped).
  Quality-checked all 19 HD fronts on a contact sheet. Integrated 13
  (ids cape-ez-*, catalog ids 10041-10053): Amethyst, Balance, Carbon,
  Deep Sea, Ender, Halloween, Hologram, Inferno, Moonlight, Nebula,
  Retrowave, Sculk, Tiger. Dropped at quality check: circuit + glitch
  (pixel/noise patterns), dragon + hexcore + lovestruck (flat
  repeating patterns), ez_neon (branding exclusion above). Native
  256x128 textures upscaled 2x Lanczos to the catalog's 512x256 in
  `vision-cosmetics/assets/capes/ez-*.png`; card art (256x256, dark
  bg, flat front artwork) generated from the actual texture front
  (4,4,40x64) in `packages/oneclient_polyplus/assets/vision/cape-ez-*.png`.
  Credit in each item description: "Source: ezclient / Made by:
  ezclient contributors, MIT license."
- MIT notice: Copyright (c) 2026 ezclient contributors. Permission is
  hereby granted, free of charge, to any person obtaining a copy of
  this software and associated documentation files (the "Software"), to
  deal in the Software without restriction, including without
  limitation the rights to use, copy, modify, merge, publish,
  distribute, sublicense, and/or sell copies of the Software, subject
  to including the copyright and permission notices in all copies or
  substantial portions. THE SOFTWARE IS PROVIDED "AS IS", WITHOUT
  WARRANTY OF ANY KIND.
- Catalog after round 3: 54 items (26 capes, 14 auras, 14 wings).

## Round 3 search — checked and NOT taken (2026-12-22)

- Web search (HD cape/cosmetics packs) + GitHub license-filtered repo
  search (cape/cosmetics/wings/elytra x MIT/CC0/CC-BY) + Modrinth API
  license-faceted resourcepack search (MIT/CC-BY-4.0/CC0-1.0 x
  cape/wings/cosmetics/hats/elytra).
- Finery remainder (MIT, already credited): head/neck/wings textures
  are 256-1024px UV material swatches (leather/gold/fabric), not
  standalone artwork — cards would show flat material. Item icons are
  32x32 pixel. A 12th "breeze" cape appears in a CDN listing and
  CurseForge's count but 404s on raw main/neoforge-versions — not
  available as a raw data file. Not taken.
- Chaos Client remainder (MIT, already credited): 12 unintegrated
  wings are recolors/outline variants of the 14 integrated (bat,
  cyber, dragon = flat outlines); 30 hat previews are 96x96 tiny
  pixel heads. Below quality bar. Not taken.
- pau101 Wings (MIT, Paul Fulham): entity textures are 64x64 UV
  pixel art. Below quality bar. Not taken.
- Velo Client (velo345, MIT, "Copyright (c) 2026 Velo Client
  Contributors"; NOTICE.md excludes only fonts/icons/codec, no
  cosmetic exclusion): store cape textures not located in the repo
  tree (textures/cosmetics holds only aura/emote/shine) — possibly
  server-side only. Not taken; revisit if paths surface.
- Torio-Client (CC BY-NC 4.0, 12 capes): NonCommercial — outside the
  CC0/MIT/CC-BY scope. PolySW packs (CC BY-SA 4.0): ShareAlike —
  outside scope. Cake's Cosmetic Pack: All Rights Reserved.
  Cloak of Peace: CC-BY-NC. CobblemonMoreCosmetics/CobbleHats:
  Pokemon IP. ManePear/Aurora/movie/Twitch cape packs: Mojang/
  creator-cape derivatives a MIT/CC-BY badge cannot license.
- Modrinth MIT/CC0 packs with no source repo (Mythic Wings, Animated
  Cosmetic Wings, Pengu's Pack, Wearable Villager Hats, Animal Hats,
  Mushroom Hats CC0, Stylized Items): zip-only downloads, no raw
  PNG/JSON source to verify/fetch per FIRE's data-only rule; elytra
  retextures among them are also 64x32 pixel. Not taken.
- Tools/engines with no bundled art (SpriteSkin, Texel, CapePlugin,
  ReCape, CustomSkinLoader GPL, skinview3d, CustomWings — 0 PNGs in
  repo, Outfit Atelier garment icons only). Not taken.
