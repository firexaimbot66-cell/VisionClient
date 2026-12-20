//! Vision Client's own free cosmetics, served locally instead of Polyfrost's
//! paid store backend. The catalog (vision-cosmetics/catalog.json, copied to
//! assets/vision/catalog.json) is embedded; every item is owned and free.
//! Equipped cosmetics, outfits and skins persist per account under
//! `<config_dir>/vision-cosmetics/<uuid>.json`, with a mod-readable outfit
//! export next to it (`<uuid>.outfit.json`, slot -> catalog item id).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

use bytes::Bytes;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use oneclient_auth::MinecraftAccount;

use crate::PlusError;
use crate::api::{
    BodySlot, BundleInfo, Checkout, CosmeticGroup, CosmeticType, CosmeticVariant, EmoteInfo,
    Granted, OutfitInfo, OutfitList, OutfitUpdate, PlayerCosmetics, SkinInfo, SkinList, SkinModel,
    StoreItem, StoreSort, StoreSuggestion, StoreTags, StoreVariant,
};
use crate::vision_assets;

/// Vision cosmetic ids are `ID_BASE + catalog index`, clear of Polyfrost's ids.
pub const ID_BASE: i32 = 10_000;

const CATALOG_JSON: &str = include_str!("../assets/vision/catalog.json");

#[derive(Debug, Clone, Deserialize)]
struct Catalog {
    items: Vec<CatalogItem>,
}

#[derive(Debug, Clone, Deserialize)]
struct CatalogItem {
    id: String,
    name: String,
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    description: Option<String>,
    #[serde(default)]
    animated: bool,
}

static CATALOG: LazyLock<Vec<CatalogItem>> = LazyLock::new(|| {
    serde_json::from_str::<Catalog>(CATALOG_JSON)
        .map(|catalog| catalog.items)
        .unwrap_or_default()
});

pub fn is_vision_id(id: i32) -> bool {
    (ID_BASE..ID_BASE + CATALOG.len() as i32).contains(&id)
}

fn kind_of(item: &CatalogItem) -> CosmeticType {
    match item.kind.as_str() {
        "cape" => CosmeticType::Cape,
        "emote" => CosmeticType::Emote,
        "backpack" => CosmeticType::Backpack,
        "glasses" => CosmeticType::Glasses,
        "wings" => CosmeticType::Wings,
        "glove" => CosmeticType::Glove,
        "hat" => CosmeticType::Hat,
        "aura" => CosmeticType::Aura,
        "boots" => CosmeticType::Boots,
        "shoulder" => CosmeticType::Shoulder,
        "pet" => CosmeticType::Pet,
        "nameplate" => CosmeticType::Nameplate,
        _ => CosmeticType::Unknown,
    }
}

fn slots_of(item: &CatalogItem) -> Vec<BodySlot> {
    kind_of(item).default_slot().into_iter().collect()
}

/// URL the bundle/swatch/cape loaders resolve through `api::download`.
fn bundle_url(index: usize, item: &CatalogItem) -> String {
    if item.kind == "cape" {
        format!("vision://cape/{}", ID_BASE + index as i32)
    } else {
        format!("vision://asset/{}", ID_BASE + index as i32)
    }
}

pub fn download_local(url: &str) -> Option<Result<Bytes, PlusError>> {
    let (kind, id) = url.strip_prefix("vision://")?.split_once('/')?;
    let id: i32 = id.parse().ok()?;
    let bytes = match kind {
        "cape" => vision_assets::cape_texture(id),
        "asset" => vision_assets::card_art(id),
        _ => None,
    };
    Some(
        bytes
            .map(Bytes::from_static)
            .ok_or_else(|| PlusError::Asset(format!("unknown Vision cosmetic asset {url}"))),
    )
}

/// Card art goes through the launcher image cache, which reads `local:` files
/// from its local icons dir; materialize the embedded PNG there once.
pub fn cover_url(id: i32) -> Option<String> {
    let bytes = vision_assets::card_art(id)?;
    let name = format!("vision-cosmetic-v3-{id}.png");
    if let Ok(dir) = oneclient_common::paths::local_icons_dir() {
        let path = dir.join(&name);
        if !path.is_file() {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&path, bytes);
        }
    }
    Some(format!(
        "{}{name}",
        oneclient_common::paths::LOCAL_IMAGE_SCHEME
    ))
}

fn store_item(index: usize, item: &CatalogItem) -> StoreItem {
    let id = ID_BASE + index as i32;
    StoreItem {
        id,
        name: item.name.clone(),
        description: item.description.clone(),
        kind: kind_of(item),
        base_price: Some(0.0),
        sale: None,
        // No model bundle: cards/preview fall back to the cover art.
        asset_id: None,
        cover_asset_id: Some(id),
        preview_url: None,
        // Animated items sort first under "New" via a later stamp.
        created_at: if item.animated {
            "2026-12-20".to_string()
        } else {
            "2026-12-19".to_string()
        },
        tags: StoreTags {
            colors: Vec::new(),
            custom: vec!["vision".to_string()],
            category: vec![item.kind.clone()],
        },
        variants: Some(vec![StoreVariant {
            id,
            variant_name: Some(item.name.clone()),
            model_variant: None,
            variant_order: 0,
            asset_id: None,
            cover_asset_id: Some(id),
            preview_url: None,
        }]),
    }
}

pub fn search_store(
    sort: StoreSort,
    kind: Option<CosmeticType>,
    per_page: u32,
) -> Vec<StoreItem> {
    let mut items: Vec<StoreItem> = CATALOG
        .iter()
        .enumerate()
        .filter(|(_, item)| kind.is_none_or(|kind| kind_of(item) == kind))
        .map(|(index, item)| store_item(index, item))
        .collect();
    if sort == StoreSort::Newest {
        items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    }
    items.truncate(per_page.max(1) as usize);
    items
}

pub fn suggest_store(text: &str) -> Vec<StoreSuggestion> {
    let needle = text.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    CATALOG
        .iter()
        .enumerate()
        .filter(|(_, item)| item.name.to_lowercase().contains(&needle))
        .take(5)
        .map(|(index, item)| StoreSuggestion {
            id: ID_BASE + index as i32,
            name: item.name.clone(),
            kind: kind_of(item),
            cover_asset_id: Some(ID_BASE + index as i32),
        })
        .collect()
}

pub fn search_bundles() -> Vec<BundleInfo> {
    Vec::new()
}

// --- Local persistence -----------------------------------------------------

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct LocalState {
    #[serde(default)]
    equipped: HashMap<BodySlot, i32>,
    #[serde(default)]
    outfits: Vec<OutfitInfo>,
    #[serde(default)]
    active_outfit_id: Option<i32>,
    #[serde(default)]
    skins: Vec<SkinInfo>,
    #[serde(default)]
    next_outfit_id: i32,
    #[serde(default)]
    next_skin_id: i32,
}

static STATE_LOCK: Mutex<()> = Mutex::new(());

fn state_dir() -> Option<PathBuf> {
    oneclient_common::paths::config_dir()
        .ok()
        .map(|dir| dir.join("vision-cosmetics"))
}

fn state_path(account: Uuid) -> Option<PathBuf> {
    state_dir().map(|dir| dir.join(format!("{account}.json")))
}

fn load_state(account: Uuid) -> LocalState {
    state_path(account)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_state(account: Uuid, state: &LocalState) {
    let Some(path) = state_path(account) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(raw) = serde_json::to_string_pretty(state) {
        let _ = std::fs::write(&path, raw);
    }
    write_outfit_export(account, state);
}

/// Slot -> catalog item id, for the Vision cosmetics Fabric mod to read.
fn write_outfit_export(account: Uuid, state: &LocalState) {
    let Some(dir) = state_dir() else {
        return;
    };
    let mut outfit = serde_json::Map::new();
    for (slot, id) in &state.equipped {
        let Some(item) = CATALOG.get((id - ID_BASE) as usize) else {
            continue;
        };
        if let Ok(serde_json::Value::String(slot)) = serde_json::to_value(slot) {
            outfit.insert(slot, serde_json::Value::String(item.id.clone()));
        }
    }
    let export = serde_json::json!({
        "uuid": account.hyphenated().to_string(),
        "equipped": outfit,
    });
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(
        dir.join(format!("{account}.outfit.json")),
        export.to_string(),
    );
}

fn with_state<T>(account: Uuid, edit: impl FnOnce(&mut LocalState) -> T) -> T {
    let _guard = STATE_LOCK.lock().unwrap_or_else(|err| err.into_inner());
    let mut state = load_state(account);
    let out = edit(&mut state);
    save_state(account, &state);
    out
}

fn ensure_default_outfit(state: &mut LocalState) {
    if state.outfits.is_empty() {
        state.next_outfit_id = state.next_outfit_id.max(1);
        let id = state.next_outfit_id;
        state.next_outfit_id += 1;
        state.outfits.push(OutfitInfo {
            id,
            name: "Outfit #1".to_string(),
            favorite: false,
            skin_id: None,
            mojang_cape_id: None,
            particle_color: None,
            blank: false,
            equipped: state.equipped.clone(),
            created_at: String::new(),
            updated_at: String::new(),
        });
        state.active_outfit_id = Some(id);
    }
    if state.active_outfit_id.is_none() {
        state.active_outfit_id = state.outfits.first().map(|outfit| outfit.id);
    }
}

fn valid_equipped(equipped: &HashMap<BodySlot, i32>) -> HashMap<BodySlot, i32> {
    equipped
        .iter()
        .filter(|(_, id)| is_vision_id(**id))
        .map(|(slot, id)| (*slot, *id))
        .collect()
}

// --- Wardrobe API ----------------------------------------------------------

pub fn fetch_player(account: &MinecraftAccount) -> PlayerCosmetics {
    let state = with_state(account.id, |state| {
        ensure_default_outfit(state);
        state.clone()
    });
    let mut cosmetics = Vec::new();
    let mut emotes = Vec::new();
    for (index, item) in CATALOG.iter().enumerate() {
        let id = ID_BASE + index as i32;
        if item.kind == "emote" {
            emotes.push(EmoteInfo {
                id,
                name: item.name.clone(),
                url: None,
            });
            continue;
        }
        cosmetics.push(CosmeticGroup {
            id,
            grouped: false,
            kind: kind_of(item),
            name: item.name.clone(),
            allowed_slots: slots_of(item),
            variants: vec![CosmeticVariant {
                id,
                name: item.name.clone(),
                model: None,
                allowed_slots: slots_of(item),
                url: Some(bundle_url(index, item)),
                cover_url: cover_url(id),
                variant_key: None,
                hash: item.id.clone(),
            }],
        });
    }
    let particle_color = state
        .active_outfit_id
        .and_then(|id| state.outfits.iter().find(|outfit| outfit.id == id))
        .and_then(|outfit| outfit.particle_color);
    PlayerCosmetics {
        cosmetics,
        emotes,
        equipped: valid_equipped(&state.equipped),
        particle_color,
        expiring: HashMap::new(),
    }
}

pub fn set_equipped(account: &MinecraftAccount, changes: &HashMap<BodySlot, Option<i32>>) {
    with_state(account.id, |state| {
        ensure_default_outfit(state);
        for (slot, cosmetic) in changes {
            match cosmetic {
                Some(id) if is_vision_id(*id) => {
                    state.equipped.insert(*slot, *id);
                }
                _ => {
                    state.equipped.remove(slot);
                }
            }
        }
        if let Some(active) = state.active_outfit_id
            && let Some(outfit) = state.outfits.iter_mut().find(|o| o.id == active)
        {
            outfit.equipped = state.equipped.clone();
        }
    });
}

pub fn list_outfits(account: &MinecraftAccount) -> OutfitList {
    with_state(account.id, |state| {
        ensure_default_outfit(state);
        OutfitList {
            outfits: state.outfits.clone(),
            active_outfit_id: state.active_outfit_id,
            limit: 128,
        }
    })
}

pub fn create_outfit(
    account: &MinecraftAccount,
    skin_id: Option<i32>,
    mojang_cape_id: Option<&str>,
    particle_color: Option<i32>,
) -> OutfitInfo {
    with_state(account.id, |state| {
        ensure_default_outfit(state);
        state.next_outfit_id = state.next_outfit_id.max(1);
        let id = state.next_outfit_id;
        state.next_outfit_id += 1;
        let outfit = OutfitInfo {
            id,
            name: format!("Outfit #{}", state.outfits.len() + 1),
            favorite: false,
            skin_id,
            mojang_cape_id: mojang_cape_id.map(str::to_string),
            particle_color,
            blank: false,
            equipped: state.equipped.clone(),
            created_at: String::new(),
            updated_at: String::new(),
        };
        state.outfits.push(outfit.clone());
        outfit
    })
}

pub fn update_outfit(
    account: &MinecraftAccount,
    id: i32,
    changes: &OutfitUpdate,
) -> Result<OutfitInfo, PlusError> {
    with_state(account.id, |state| {
        ensure_default_outfit(state);
        let outfit = state
            .outfits
            .iter_mut()
            .find(|outfit| outfit.id == id)
            .ok_or_else(|| PlusError::Asset(format!("outfit {id} not found")))?;
        if let Some(name) = &changes.name {
            outfit.name = name.clone();
        }
        if let Some(favorite) = changes.favorite {
            outfit.favorite = favorite;
        }
        if let Some(skin_id) = changes.skin_id {
            outfit.skin_id = skin_id;
        }
        if let Some(cape) = &changes.mojang_cape_id {
            outfit.mojang_cape_id = cape.clone();
        }
        if let Some(color) = changes.particle_color {
            outfit.particle_color = color;
        }
        if let Some(blank) = changes.blank {
            outfit.blank = blank;
        }
        Ok(outfit.clone())
    })
}

pub fn delete_outfit(account: &MinecraftAccount, id: i32) {
    with_state(account.id, |state| {
        state.outfits.retain(|outfit| outfit.id != id);
        if state.active_outfit_id == Some(id) {
            state.active_outfit_id = state.outfits.first().map(|outfit| outfit.id);
        }
        ensure_default_outfit(state);
    });
}

pub fn apply_outfit(
    account: &MinecraftAccount,
    id: i32,
) -> Result<crate::api::AppliedOutfit, PlusError> {
    with_state(account.id, |state| {
        ensure_default_outfit(state);
        let outfit = state
            .outfits
            .iter()
            .find(|outfit| outfit.id == id)
            .cloned()
            .ok_or_else(|| PlusError::Asset(format!("outfit {id} not found")))?;
        state.active_outfit_id = Some(id);
        state.equipped = valid_equipped(&outfit.equipped);
        let skin = outfit
            .skin_id
            .and_then(|skin_id| state.skins.iter().find(|skin| skin.id == skin_id).cloned());
        Ok(crate::api::AppliedOutfit {
            outfit,
            skin,
            adopted: false,
        })
    })
}

pub fn list_skins(account: &MinecraftAccount) -> SkinList {
    with_state(account.id, |state| SkinList {
        skins: state.skins.clone(),
        limit: 128,
    })
}

pub fn add_skin(
    account: &MinecraftAccount,
    texture_hash: &str,
    model: SkinModel,
    name: Option<&str>,
) -> SkinInfo {
    with_state(account.id, |state| {
        if let Some(existing) = state
            .skins
            .iter()
            .find(|skin| skin.hash == texture_hash && skin.model == model)
        {
            return existing.clone();
        }
        state.next_skin_id = state.next_skin_id.max(1);
        let id = state.next_skin_id;
        state.next_skin_id += 1;
        let skin = SkinInfo {
            id,
            name: name.unwrap_or("Skin").to_string(),
            model,
            url: format!("https://textures.minecraft.net/texture/{texture_hash}"),
            hash: texture_hash.to_string(),
            favorite: false,
            created_at: String::new(),
        };
        state.skins.push(skin.clone());
        skin
    })
}

pub fn update_skin(
    account: &MinecraftAccount,
    id: i32,
    changes: &serde_json::Value,
) -> Result<SkinInfo, PlusError> {
    with_state(account.id, |state| {
        let skin = state
            .skins
            .iter_mut()
            .find(|skin| skin.id == id)
            .ok_or_else(|| PlusError::Asset(format!("skin {id} not found")))?;
        if let Some(name) = changes.get("name").and_then(|v| v.as_str()) {
            skin.name = name.to_string();
        }
        if let Some(favorite) = changes.get("favorite").and_then(|v| v.as_bool()) {
            skin.favorite = favorite;
        }
        if let Some(model) = changes.get("model").and_then(|v| v.as_str()) {
            skin.model = if model == "slim" {
                SkinModel::Slim
            } else {
                SkinModel::Classic
            };
        }
        Ok(skin.clone())
    })
}

pub fn delete_skin(account: &MinecraftAccount, id: i32) {
    with_state(account.id, |state| {
        state.skins.retain(|skin| skin.id != id);
    });
}

pub fn checkout() -> Checkout {
    Checkout {
        url: String::new(),
        completed: true,
    }
}

pub fn redeem() -> Vec<Granted> {
    vec![Granted::External {
        name: "Vision Client".to_string(),
        message: "All Vision cosmetics are free and already owned.".to_string(),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads_all_vision_cosmetics() {
        assert_eq!(CATALOG.len(), 88);
        let all = search_store(StoreSort::Popularity, None, 200);
        assert_eq!(all.len(), 88);
        assert!(all.iter().all(|item| item.final_price() == Some(0.0)));
        assert!(all.iter().all(|item| item.cover_asset_id.is_some()));
        let capes = search_store(StoreSort::Popularity, Some(CosmeticType::Cape), 100);
        assert_eq!(capes.len(), 20);
        let featured = search_store(StoreSort::Newest, None, 6);
        assert_eq!(featured.len(), 6);
    }

    #[test]
    fn suggest_matches_names() {
        let hits = suggest_store("katana");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].name, "Katana Ink Cape");
        assert!(suggest_store("").is_empty());
    }

    #[test]
    fn embedded_art_resolves() {
        for (index, item) in CATALOG.iter().enumerate() {
            let id = ID_BASE + index as i32;
            let art = vision_assets::card_art(id).expect("card art");
            assert!(art.starts_with(b"\x89PNG"), "{}", item.id);
            if item.kind == "cape" {
                assert!(vision_assets::cape_texture(id).is_some());
            }
        }
        assert!(download_local("vision://asset/10000").is_some());
        assert!(download_local("https://example.com/x.png").is_none());
    }
}
