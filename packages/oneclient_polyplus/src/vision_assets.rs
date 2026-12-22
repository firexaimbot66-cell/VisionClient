//! Embedded Vision Client cosmetic art.
//! ids are 10000 + catalog index.
//!
//! Reset 2026-12-21: the generated v3 catalog (88 items) was removed at
//! FIRE's request; its art lives in `vision-cosmetics/removed-v3/` and is
//! no longer embedded. Only FIRE's two uploaded cloaks keep cape textures.
//! Wardrobe fix later that day: every catalog item has flat card art
//! (capes show their flat front artwork, not the old trapezoid render;
//! auras get simple particle-motif icons) so no card or preview pane falls
//! back to the placeholder icon. Aura in-game rendering is still the
//! Minecraft particle definitions in catalog.json, not these icons;
//! player-uploaded capes/wings are read from disk, not embedded.
//! 2026-12-22: 11 Finery capes (MIT, V_eno) integrated at ids 10016+;
//! 14 Chaos Client wings (MIT, ChaoscraftSMP) at ids 10027+ (card art
//! only here; original 128x64 wing textures in vision-cosmetics/assets/
//! wings/). 2026-12-22 round 3: 13 ezclient HD capes (MIT, ezclient
//! contributors; native 256x128, stored upscaled 512x256) at ids 10041+.
//! See vision-cosmetics/THIRD_PARTY_COSMETICS.md.

pub fn card_art(id: i32) -> Option<&'static [u8]> {
    Some(match id {
        10000 => include_bytes!("../assets/vision/cape-katana-ink.png"),
        10001 => include_bytes!("../assets/vision/cape-moonlight-sky.png"),
        10002 => include_bytes!("../assets/vision/aura-fire.png"),
        10003 => include_bytes!("../assets/vision/aura-soul-fire.png"),
        10004 => include_bytes!("../assets/vision/aura-ender-portal.png"),
        10005 => include_bytes!("../assets/vision/aura-dragon-breath.png"),
        10006 => include_bytes!("../assets/vision/aura-smoke.png"),
        10007 => include_bytes!("../assets/vision/aura-enchant-runes.png"),
        10008 => include_bytes!("../assets/vision/aura-rain.png"),
        10009 => include_bytes!("../assets/vision/aura-snow.png"),
        10010 => include_bytes!("../assets/vision/aura-hearts.png"),
        10011 => include_bytes!("../assets/vision/aura-notes.png"),
        10012 => include_bytes!("../assets/vision/aura-leaves.png"),
        10013 => include_bytes!("../assets/vision/aura-bubbles.png"),
        10014 => include_bytes!("../assets/vision/aura-glow-dust.png"),
        10015 => include_bytes!("../assets/vision/aura-lightning.png"),
        10016 => include_bytes!("../assets/vision/cape-finery-azure.png"),
        10017 => include_bytes!("../assets/vision/cape-finery-crimson.png"),
        10018 => include_bytes!("../assets/vision/cape-finery-dragon.png"),
        10019 => include_bytes!("../assets/vision/cape-finery-emerald.png"),
        10020 => include_bytes!("../assets/vision/cape-finery-enchanter.png"),
        10021 => include_bytes!("../assets/vision/cape-finery-pharaoh.png"),
        10022 => include_bytes!("../assets/vision/cape-finery-pirate.png"),
        10023 => include_bytes!("../assets/vision/cape-finery-totem.png"),
        10024 => include_bytes!("../assets/vision/cape-finery-void.png"),
        10025 => include_bytes!("../assets/vision/cape-finery-warden.png"),
        10026 => include_bytes!("../assets/vision/cape-finery-wither.png"),
        10027 => include_bytes!("../assets/vision/wings-chaos-angel.png"),
        10028 => include_bytes!("../assets/vision/wings-chaos-aurora.png"),
        10029 => include_bytes!("../assets/vision/wings-chaos-butterfly.png"),
        10030 => include_bytes!("../assets/vision/wings-chaos-crystal.png"),
        10031 => include_bytes!("../assets/vision/wings-chaos-demon.png"),
        10032 => include_bytes!("../assets/vision/wings-chaos-fairy.png"),
        10033 => include_bytes!("../assets/vision/wings-chaos-galaxy.png"),
        10034 => include_bytes!("../assets/vision/wings-chaos-inferno.png"),
        10035 => include_bytes!("../assets/vision/wings-chaos-neon.png"),
        10036 => include_bytes!("../assets/vision/wings-chaos-phoenix.png"),
        10037 => include_bytes!("../assets/vision/wings-chaos-seraph.png"),
        10038 => include_bytes!("../assets/vision/wings-chaos-shadow.png"),
        10039 => include_bytes!("../assets/vision/wings-chaos-tempest.png"),
        10040 => include_bytes!("../assets/vision/wings-chaos-void.png"),
        10041 => include_bytes!("../assets/vision/cape-ez-amethyst.png"),
        10042 => include_bytes!("../assets/vision/cape-ez-balance.png"),
        10043 => include_bytes!("../assets/vision/cape-ez-carbon.png"),
        10044 => include_bytes!("../assets/vision/cape-ez-deep_sea.png"),
        10045 => include_bytes!("../assets/vision/cape-ez-ender.png"),
        10046 => include_bytes!("../assets/vision/cape-ez-halloween.png"),
        10047 => include_bytes!("../assets/vision/cape-ez-hologram.png"),
        10048 => include_bytes!("../assets/vision/cape-ez-inferno.png"),
        10049 => include_bytes!("../assets/vision/cape-ez-moonlight.png"),
        10050 => include_bytes!("../assets/vision/cape-ez-nebula.png"),
        10051 => include_bytes!("../assets/vision/cape-ez-retrowave.png"),
        10052 => include_bytes!("../assets/vision/cape-ez-sculk.png"),
        10053 => include_bytes!("../assets/vision/cape-ez-tiger.png"),
        _ => return None,
    })
}

pub fn cape_texture(id: i32) -> Option<&'static [u8]> {
    Some(match id {
        10000 => include_bytes!("../assets/vision/cape-cape-katana-ink.png"),
        10001 => include_bytes!("../assets/vision/cape-cape-moonlight-sky.png"),
        10016 => include_bytes!("../assets/vision/cape-cape-finery-azure.png"),
        10017 => include_bytes!("../assets/vision/cape-cape-finery-crimson.png"),
        10018 => include_bytes!("../assets/vision/cape-cape-finery-dragon.png"),
        10019 => include_bytes!("../assets/vision/cape-cape-finery-emerald.png"),
        10020 => include_bytes!("../assets/vision/cape-cape-finery-enchanter.png"),
        10021 => include_bytes!("../assets/vision/cape-cape-finery-pharaoh.png"),
        10022 => include_bytes!("../assets/vision/cape-cape-finery-pirate.png"),
        10023 => include_bytes!("../assets/vision/cape-cape-finery-totem.png"),
        10024 => include_bytes!("../assets/vision/cape-cape-finery-void.png"),
        10025 => include_bytes!("../assets/vision/cape-cape-finery-warden.png"),
        10026 => include_bytes!("../assets/vision/cape-cape-finery-wither.png"),
        10041 => include_bytes!("../assets/vision/cape-cape-ez-amethyst.png"),
        10042 => include_bytes!("../assets/vision/cape-cape-ez-balance.png"),
        10043 => include_bytes!("../assets/vision/cape-cape-ez-carbon.png"),
        10044 => include_bytes!("../assets/vision/cape-cape-ez-deep_sea.png"),
        10045 => include_bytes!("../assets/vision/cape-cape-ez-ender.png"),
        10046 => include_bytes!("../assets/vision/cape-cape-ez-halloween.png"),
        10047 => include_bytes!("../assets/vision/cape-cape-ez-hologram.png"),
        10048 => include_bytes!("../assets/vision/cape-cape-ez-inferno.png"),
        10049 => include_bytes!("../assets/vision/cape-cape-ez-moonlight.png"),
        10050 => include_bytes!("../assets/vision/cape-cape-ez-nebula.png"),
        10051 => include_bytes!("../assets/vision/cape-cape-ez-retrowave.png"),
        10052 => include_bytes!("../assets/vision/cape-cape-ez-sculk.png"),
        10053 => include_bytes!("../assets/vision/cape-cape-ez-tiger.png"),
        _ => return None,
    })
}
