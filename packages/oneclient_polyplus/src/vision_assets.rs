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
        _ => return None,
    })
}

pub fn cape_texture(id: i32) -> Option<&'static [u8]> {
    Some(match id {
        10000 => include_bytes!("../assets/vision/cape-cape-katana-ink.png"),
        10001 => include_bytes!("../assets/vision/cape-cape-moonlight-sky.png"),
        _ => return None,
    })
}
