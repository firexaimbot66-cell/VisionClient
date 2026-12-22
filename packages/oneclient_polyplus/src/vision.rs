//! Vision Client's own free cosmetics, served locally.
//!
//! Catalog v4 (reset 2026-12-21): the generated v3 items were removed at
//! FIRE's request (art archived in `vision-cosmetics/removed-v3/`). What
//! remains is FIRE's Katana Ink + Moonlight Sky capes and aura definitions
//! that only name Minecraft's own particle types plus spawn-pattern params
//! (no textures copied or generated). Auras equip/persist here, but their
//! in-game rendering needs the Vision cosmetics Fabric mod phase.
//! Free+paid store cosmetics are NOT served here: they come from Vision
//! Plus in-game, purchased from Polyfrost. Nothing of Polyfrost's catalog
//! is copied or unlocked by this module.
//!
//! Players can also upload their own cape/wings PNGs (local only, no
//! network): see `register_upload`. Equipped cosmetics, outfits, skins and
//! uploads persist per account under
//! `<config_dir>/vision-cosmetics/<uuid>.json`, uploaded textures under
//! `<config_dir>/vision-cosmetics/uploads/<uuid>/`, with a mod-readable
//! outfit export next to the state (`<uuid>.outfit.json`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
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

/// Player-uploaded cosmetics get `UPLOAD_ID_BASE + n` (per account), clear
/// of both Polyfrost's ids and the embedded catalog's.
pub const UPLOAD_ID_BASE: i32 = 20_000;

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
    /// Aura spawn recipe: Minecraft particle type name + pattern params.
    /// Read by the future in-game mod (via catalog.json); kept here so
    /// tests can pin the shape.
    #[serde(default)]
    #[allow(dead_code)] // read by tests + the in-game mod via catalog.json
    particles: Option<serde_json::Value>,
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
    kind_of_str(&item.kind)
}

fn kind_of_str(kind: &str) -> CosmeticType {
    match kind {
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
/// Only capes have a model bundle (their texture); auras are particle
/// definitions with card art only, so they get no bundle URL — otherwise
/// the preview would try to render the card icon as a 3D cosmetic.
fn bundle_url(index: usize, item: &CatalogItem) -> Option<String> {
    (item.kind == "cape").then(|| format!("vision://cape/{}", ID_BASE + index as i32))
}

pub fn download_local(url: &str) -> Option<Result<Bytes, PlusError>> {
    let (kind, rest) = url.strip_prefix("vision://")?.split_once('/')?;
    if kind == "upload" {
        // vision://upload/<uuid>/<file.png> — a player-uploaded texture on
        // disk. This is what lets the Wardrobe 3D preview render uploads
        // exactly like catalog capes.
        return Some(read_upload(rest).ok_or_else(|| {
            PlusError::Asset(format!("unknown Vision cosmetic asset {url}"))
        }));
    }
    let id: i32 = rest.parse().ok()?;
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

fn read_upload(rest: &str) -> Option<Bytes> {
    let (account, file) = rest.split_once('/')?;
    let account: Uuid = account.parse().ok()?;
    if file.is_empty()
        || file.contains(['/', '\\'])
        || file.contains("..")
        || !file.to_ascii_lowercase().ends_with(".png")
    {
        return None;
    }
    let path = state_dir()?
        .join("uploads")
        .join(account.hyphenated().to_string())
        .join(file);
    std::fs::read(path).ok().map(Bytes::from)
}

/// Card art goes through the launcher image cache, which reads `local:` files
/// from its local icons dir; materialize the embedded PNG there once.
pub fn cover_url(id: i32) -> Option<String> {
    let bytes = vision_assets::card_art(id)?;
    // v5: flat cape/aura card art replaced the trapezoid/placeholder covers;
    // a new cache name stops stale v4 covers lingering in the image cache.
    let name = format!("vision-cosmetic-v7-{id}.png");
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
    // Every item has flat card art (cape front / aura motif icon), so
    // cards and the preview pane never show the placeholder icon.
    let cover = vision_assets::card_art(id).map(|_| id);
    StoreItem {
        id,
        name: item.name.clone(),
        description: item.description.clone(),
        kind: kind_of(item),
        base_price: Some(0.0),
        sale: None,
        // No model bundle: cards/preview fall back to the cover art.
        asset_id: None,
        cover_asset_id: cover,
        preview_url: None,
        // Animated items sort first under "New" via a later stamp.
        created_at: if item.animated {
            "2026-12-21".to_string()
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
            cover_asset_id: cover,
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
            cover_asset_id: vision_assets::card_art(ID_BASE + index as i32)
                .map(|_| ID_BASE + index as i32),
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
    #[serde(default)]
    uploads: Vec<UploadedCosmetic>,
    #[serde(default)]
    next_upload_id: i32,
}

/// A player-uploaded cape/wings texture, stored locally under
/// `<config_dir>/vision-cosmetics/uploads/<uuid>/<file>`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadedCosmetic {
    pub id: i32,
    pub name: String,
    /// "cape" or "wings"
    pub kind: String,
    pub file: String,
    pub width: u32,
    pub height: u32,
}

static STATE_LOCK: Mutex<()> = Mutex::new(());

fn state_dir() -> Option<PathBuf> {
    oneclient_common::paths::config_dir()
        .ok()
        .map(|dir| dir.join("vision-cosmetics"))
}

fn load_state(account: Uuid) -> LocalState {
    state_dir()
        .map(|dir| load_state_in(&dir, account))
        .unwrap_or_default()
}

fn load_state_in(dir: &Path, account: Uuid) -> LocalState {
    std::fs::read_to_string(dir.join(format!("{account}.json")))
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_state(account: Uuid, state: &LocalState) {
    if let Some(dir) = state_dir() {
        save_state_in(&dir, account, state);
    }
}

fn save_state_in(dir: &Path, account: Uuid, state: &LocalState) {
    let path = dir.join(format!("{account}.json"));
    let _ = std::fs::create_dir_all(dir);
    if let Ok(raw) = serde_json::to_string_pretty(state) {
        let _ = std::fs::write(&path, raw);
    }
    write_outfit_export_in(dir, account, state);
}

/// Slot -> catalog item id, for the Vision cosmetics Fabric mod to read.
/// Slot -> catalog item id (or `upload:<kind>:<file>`), plus an `uploads`
/// map so the in-game mod can find uploaded textures at
/// `uploads/<uuid>/<file>` next to this export.
fn write_outfit_export_in(dir: &Path, account: Uuid, state: &LocalState) {
    let mut outfit = serde_json::Map::new();
    for (slot, id) in &state.equipped {
        let value = if is_vision_id(*id) {
            CATALOG.get((id - ID_BASE) as usize).map(|item| item.id.clone())
        } else {
            state
                .uploads
                .iter()
                .find(|upload| upload.id == *id)
                .map(|upload| format!("upload:{}:{}", upload.kind, upload.file))
        };
        if let (Some(value), Ok(serde_json::Value::String(slot))) =
            (value, serde_json::to_value(slot))
        {
            outfit.insert(slot, serde_json::Value::String(value));
        }
    }
    let uploads: serde_json::Map<String, serde_json::Value> = state
        .uploads
        .iter()
        .map(|upload| {
            (
                upload.id.to_string(),
                serde_json::json!({
                    "name": upload.name,
                    "kind": upload.kind,
                    "file": upload.file,
                    "width": upload.width,
                    "height": upload.height,
                }),
            )
        })
        .collect();
    let export = serde_json::json!({
        "uuid": account.hyphenated().to_string(),
        "equipped": outfit,
        "uploads": uploads,
    });
    let _ = std::fs::create_dir_all(dir);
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

fn is_known_id(state: &LocalState, id: i32) -> bool {
    is_vision_id(id) || state.uploads.iter().any(|upload| upload.id == id)
}

fn valid_equipped(
    state: &LocalState,
    equipped: &HashMap<BodySlot, i32>,
) -> HashMap<BodySlot, i32> {
    equipped
        .iter()
        .filter(|(_, id)| is_known_id(state, **id))
        .map(|(slot, id)| (*slot, *id))
        .collect()
}

/// Card art for an upload is the texture itself, materialized into the
/// launcher image cache's local icons dir like catalog covers.
fn upload_cover_url(account: Uuid, upload: &UploadedCosmetic) -> Option<String> {
    let source = state_dir()?
        .join("uploads")
        .join(account.hyphenated().to_string())
        .join(&upload.file);
    let bytes = std::fs::read(source).ok()?;
    let name = format!("vision-upload-{account}-{}.png", upload.id);
    if let Ok(dir) = oneclient_common::paths::local_icons_dir() {
        let path = dir.join(&name);
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(&path, bytes);
    }
    Some(format!(
        "{}{name}",
        oneclient_common::paths::LOCAL_IMAGE_SCHEME
    ))
}

// --- Player uploads --------------------------------------------------------

const MAX_UPLOAD_BYTES: usize = 4 * 1024 * 1024;
/// Cape texture sizes: HD (what FIRE's cloaks use) and the classic sizes.
const CAPE_SIZES: [(u32, u32); 4] = [(512, 256), (1024, 512), (64, 32), (128, 64)];

/// Validate PNG signature + IHDR dimensions without an image decoder.
fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return None;
    }
    if &bytes[12..16] != b"IHDR" {
        return None;
    }
    let width = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let height = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    Some((width, height))
}

fn validate_upload(kind: &str, bytes: &[u8]) -> Result<(u32, u32), PlusError> {
    if bytes.len() > MAX_UPLOAD_BYTES {
        return Err(PlusError::Asset(
            "cosmetic texture is larger than 4 MB".to_string(),
        ));
    }
    let (width, height) = png_dimensions(bytes)
        .ok_or_else(|| PlusError::Asset("cosmetic texture is not a PNG".to_string()))?;
    let ok = match kind {
        "cape" => CAPE_SIZES.contains(&(width, height)),
        // Elytra-style wings texture: square, power of two.
        "wings" => width == height && (64..=1024).contains(&width) && width.is_power_of_two(),
        _ => {
            return Err(PlusError::Asset(format!(
                "unsupported upload kind {kind:?} (cape or wings)"
            )));
        }
    };
    if !ok {
        return Err(PlusError::Asset(format!(
            "{kind} texture must be {} (got {width}x{height})",
            if kind == "cape" {
                "512x256 or 1024x512 (classic 64x32 / 128x64 also work)"
            } else {
                "a square power of two, 64x64 to 1024x1024"
            }
        )));
    }
    Ok((width, height))
}

fn upload_slug(name: &str) -> String {
    let slug: String = name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        "cosmetic".to_string()
    } else {
        slug.chars().take(40).collect()
    }
}

/// Register a player-uploaded cape/wings PNG: validate it, copy it into
/// `<config_dir>/vision-cosmetics/uploads/<uuid>/`, and persist it in the
/// per-account state so it shows in the Wardrobe and can be equipped like
/// a catalog item. Local only — nothing is sent over the network, and
/// other players only see it once the in-game mod sync phase exists.
pub fn register_upload(
    account: &MinecraftAccount,
    source: &Path,
    kind: &str,
    name: Option<&str>,
) -> Result<UploadedCosmetic, PlusError> {
    let dir = state_dir()
        .ok_or_else(|| PlusError::Asset("no config directory for uploads".to_string()))?;
    let _guard = STATE_LOCK.lock().unwrap_or_else(|err| err.into_inner());
    register_upload_in(&dir, account.id, source, kind, name)
}

fn register_upload_in(
    dir: &Path,
    account: Uuid,
    source: &Path,
    kind: &str,
    name: Option<&str>,
) -> Result<UploadedCosmetic, PlusError> {
    let bytes = std::fs::read(source)
        .map_err(|err| PlusError::Asset(format!("could not read {}: {err}", source.display())))?;
    let (width, height) = validate_upload(kind, &bytes)?;
    let name = name
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .or_else(|| {
            source
                .file_stem()
                .map(|stem| stem.to_string_lossy().to_string())
        })
        .unwrap_or_else(|| format!("My {kind}"));
    let name: String = name.chars().take(64).collect();

    let mut state = load_state_in(dir, account);
    state.next_upload_id = state.next_upload_id.max(UPLOAD_ID_BASE);
    let id = state.next_upload_id;
    state.next_upload_id += 1;
    let file = format!("{id}-{}.png", upload_slug(&name));
    let upload_dir = dir
        .join("uploads")
        .join(account.hyphenated().to_string());
    std::fs::create_dir_all(&upload_dir)
        .map_err(|err| PlusError::Asset(format!("could not create upload dir: {err}")))?;
    std::fs::write(upload_dir.join(&file), &bytes)
        .map_err(|err| PlusError::Asset(format!("could not store upload: {err}")))?;

    let upload = UploadedCosmetic {
        id,
        name,
        kind: kind.to_string(),
        file,
        width,
        height,
    };
    state.uploads.push(upload.clone());
    save_state_in(dir, account, &state);
    Ok(upload)
}

pub fn list_uploads(account: &MinecraftAccount) -> Vec<UploadedCosmetic> {
    load_state(account.id).uploads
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
                url: bundle_url(index, item),
                cover_url: cover_url(id),
                variant_key: None,
                hash: item.id.clone(),
            }],
        });
    }
    for upload in &state.uploads {
        let kind = kind_of_str(&upload.kind);
        let slots: Vec<BodySlot> = kind.default_slot().into_iter().collect();
        cosmetics.push(CosmeticGroup {
            id: upload.id,
            grouped: false,
            kind,
            name: upload.name.clone(),
            allowed_slots: slots.clone(),
            variants: vec![CosmeticVariant {
                id: upload.id,
                name: upload.name.clone(),
                model: None,
                allowed_slots: slots,
                url: Some(format!(
                    "vision://upload/{}/{}",
                    account.id.hyphenated(),
                    upload.file
                )),
                cover_url: upload_cover_url(account.id, upload),
                variant_key: None,
                hash: format!("upload-{}", upload.id),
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
        equipped: valid_equipped(&state, &state.equipped),
        particle_color,
        expiring: HashMap::new(),
    }
}

pub fn set_equipped(account: &MinecraftAccount, changes: &HashMap<BodySlot, Option<i32>>) {
    with_state(account.id, |state| {
        ensure_default_outfit(state);
        for (slot, cosmetic) in changes {
            match cosmetic {
                Some(id) if is_known_id(state, *id) => {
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
        state.equipped = valid_equipped(state, &outfit.equipped);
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
        message: "Vision capes and auras are free and already owned. Store cosmetics live in Vision Plus in-game.".to_string(),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_loads_all_vision_cosmetics() {
        // v4 reset + Finery + Chaos + ezclient: FIRE's 2 capes + 11 Finery
        // MIT capes + 14 auras + 14 Chaos Client MIT wings + 13 ezclient
        // MIT HD capes.
        assert_eq!(CATALOG.len(), 54);
        let all = search_store(StoreSort::Popularity, None, 200);
        assert_eq!(all.len(), 54);
        assert!(all.iter().all(|item| item.final_price() == Some(0.0)));
        // Every item has flat card art, so no placeholder-icon cards.
        assert_eq!(
            all.iter().filter(|item| item.cover_asset_id.is_some()).count(),
            54
        );
        let capes = search_store(StoreSort::Popularity, Some(CosmeticType::Cape), 100);
        assert_eq!(capes.len(), 26);
        let auras = search_store(StoreSort::Popularity, Some(CosmeticType::Aura), 100);
        assert_eq!(auras.len(), 14);
        let wings = search_store(StoreSort::Popularity, Some(CosmeticType::Wings), 100);
        assert_eq!(wings.len(), 14);
        let featured = search_store(StoreSort::Newest, None, 6);
        assert_eq!(featured.len(), 6);
    }

    #[test]
    fn auras_are_minecraft_particle_definitions_only() {
        for item in CATALOG.iter().filter(|item| item.kind == "aura") {
            let particles = item.particles.as_ref().expect("aura particles");
            let particle = particles["particle"].as_str().expect("particle name");
            assert!(particle.starts_with("minecraft:"), "{}: {particle}", item.id);
            let pattern = particles["pattern"].as_str().expect("pattern");
            assert!(matches!(pattern, "ring" | "orbit" | "rise"), "{}", item.id);
            assert!(particles["radius"].as_f64().is_some_and(|r| r > 0.0));
            assert!(particles["rate"].as_u64().is_some_and(|r| r > 0));
            // No texture/art fields: the game's own particle textures render.
            assert!(particles.get("texture").is_none());
            assert!(particles.get("colors").is_none());
        }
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
            assert_eq!(png_dimensions(art), Some((256, 256)), "{}", item.id);
            if item.kind == "cape" {
                let texture = vision_assets::cape_texture(id).expect("cape texture");
                assert_eq!(png_dimensions(texture), Some((512, 256)), "{}", item.id);
            } else {
                assert!(vision_assets::cape_texture(id).is_none(), "{}", item.id);
            }
        }
        assert!(download_local("vision://asset/10000").is_some());
        assert!(download_local("vision://cape/10001").is_some());
        assert!(download_local("https://example.com/x.png").is_none());
        // Path traversal through an upload URL never resolves.
        assert!(matches!(
            download_local(&format!("vision://upload/{}/../secret.png", Uuid::nil())),
            Some(Err(_))
        ));
    }

    fn fake_png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
        bytes.extend_from_slice(&13u32.to_be_bytes());
        bytes.extend_from_slice(b"IHDR");
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&[8, 6, 0, 0, 0]);
        bytes
    }

    #[test]
    fn upload_registers_persists_and_equips() {
        let dir = std::env::temp_dir().join(format!(
            "vision-upload-test-{}",
            Uuid::new_v4()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let account = Uuid::new_v4();
        let source = dir.join("my cape.png");
        std::fs::write(&source, fake_png(512, 256)).unwrap();

        let upload = register_upload_in(&dir, account, &source, "cape", None).unwrap();
        assert_eq!(upload.id, UPLOAD_ID_BASE);
        assert_eq!(upload.name, "my cape");
        let stored = dir
            .join("uploads")
            .join(account.hyphenated().to_string())
            .join(&upload.file);
        assert!(stored.is_file());

        // Persisted in per-account state and equip-able.
        let mut state = load_state_in(&dir, account);
        assert_eq!(state.uploads.len(), 1);
        assert!(is_known_id(&state, upload.id));
        state.equipped.insert(BodySlot::Cape, upload.id);
        save_state_in(&dir, account, &state);
        let export: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(dir.join(format!("{account}.outfit.json"))).unwrap(),
        )
        .unwrap();
        assert_eq!(
            export["equipped"]["cape"],
            format!("upload:cape:{}", upload.file)
        );
        assert_eq!(export["uploads"][upload.id.to_string()]["kind"], "cape");

        // Wings need a square power-of-two texture.
        let wings = dir.join("wings.png");
        std::fs::write(&wings, fake_png(128, 128)).unwrap();
        assert!(register_upload_in(&dir, account, &wings, "wings", Some("My Wings")).is_ok());

        // Wrong sizes / non-PNG / unknown kinds are rejected, nothing stored.
        let bad = dir.join("bad.png");
        std::fs::write(&bad, fake_png(300, 300)).unwrap();
        assert!(register_upload_in(&dir, account, &bad, "cape", None).is_err());
        std::fs::write(&bad, b"not a png").unwrap();
        assert!(register_upload_in(&dir, account, &bad, "cape", None).is_err());
        assert!(register_upload_in(&dir, account, &source, "hat", None).is_err());
        assert_eq!(load_state_in(&dir, account).uploads.len(), 2);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
