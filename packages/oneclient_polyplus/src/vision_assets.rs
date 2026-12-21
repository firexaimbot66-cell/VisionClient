//! Embedded Vision Client cosmetic art.
//! ids are 10000 + catalog index.
//!
//! Reset 2026-12-21: the generated v3 catalog (88 items) was removed at
//! FIRE's request; its art lives in `vision-cosmetics/removed-v3/` and is
//! no longer embedded. Only FIRE's two uploaded cloaks keep card art and
//! cape textures. Aura catalog entries are particle definitions only
//! (Minecraft's own particle types, no textures), so they have no card
//! art; player-uploaded capes/wings are read from disk, not embedded.

pub fn card_art(id: i32) -> Option<&'static [u8]> {
    Some(match id {
        10000 => include_bytes!("../assets/vision/cape-katana-ink.png"),
        10001 => include_bytes!("../assets/vision/cape-moonlight-sky.png"),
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
