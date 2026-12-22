pub const DUMMY_REPLACE_NEWLINE: &str = "\n";

pub const MICROSOFT_CLIENT_ID: &str = "9419b7ee-1448-4d1b-b52a-550d8f36ab56";
pub const MINECRAFT_SCOPES: &str = "XboxLive.SignIn XboxLive.offline_access";
pub const CURSEFORGE_API_KEY: &str = "$2a$10$6utA1UNSmFPrE/Lh7b7ndeeGmiOkjKNY8kpFB0fsmE/d42ZAfFgCe";
pub const DISCORD_CLIENT_ID: &str = "1426999264633946334";

pub const MODRINTH_API_URL: &str = "https://api.modrinth.com";
pub const MODRINTH_CDN_PREFIX: &str = "https://cdn.modrinth.com/data/";
pub const CURSEFORGE_API_URL: &str = "https://api.curseforge.com/v1";
pub const CURSEFORGE_GAME_ID: u32 = 432;
pub const METADATA_API_URL: &str = "https://meta.polyfrost.org";
pub const MCLOGS_API_URL: &str = "https://api.mclo.gs/1";
pub const SKYCLIENT_BASE_URL: &str =
    "https://raw.githubusercontent.com/SkyblockClient/SkyblockClient-REPO/refs/heads/main/v1";
pub const META_URL_BASE: &str = "https://firexaimbot66-cell.github.io/VisionMods";
/// Version-art images only. The VisionMods Pages site serves the metadata
/// JSON but not the art binaries (they live in the base64 asset bundle,
/// which the Pages workflow does not restore yet), so art paths — identical
/// on both hosts — are loaded from Polyfrost's data host until Pages hosts
/// them itself. Bundles and metadata stay on [`META_URL_BASE`].
pub const ART_FALLBACK_BASE: &str = "https://data-v2.polyfrost.org";

/// Base URL for version-art image paths (`/oneclient/versions/art/...`).
/// Only the built-in VisionMods meta base is redirected to
/// [`ART_FALLBACK_BASE`]; a custom meta base is assumed to host its own art
/// and is returned unchanged.
#[must_use]
pub fn art_url_base(meta_url_base: &str) -> &str {
    if meta_url_base.trim_end_matches('/') == META_URL_BASE {
        ART_FALLBACK_BASE
    } else {
        meta_url_base
    }
}
pub const TOS_URL: &str = "https://dash.firexcloud.fun/vision-client/terms";
pub const PRIVACY_URL: &str = "https://dash.firexcloud.fun/vision-client/privacy";
pub const PLUS_BACKEND_URL: &str = "https://plus.polyfrost.org";
/// Polyfrost's public site, linked (not embedded) from the Wardrobe: their
/// free+paid cosmetics are browsed/bought/equipped in-game via Vision Plus,
/// and their catalog is not redistributed by Vision Client.
pub const POLYFROST_SITE_URL: &str = "https://polyfrost.org";
pub const CRASH_DATA_URL: &str =
    "https://raw.githubusercontent.com/Polyfrost/CrashData/refs/heads/main/crashes.json";

pub const DISCORD_URL: &str = "https://dash.firexcloud.fun/vision-client/discord";

pub const SENTRY_DSN: &str = match option_env!("VISIONCLIENT_SENTRY_DSN") {
    Some(dsn) => dsn,
    None => "",
};

pub const LAUNCHER_LABEL: &str = concat!(
    "Vision Client v",
    env!("CARGO_PKG_VERSION"),
    cfg_select! {
        debug_assertions => " (debug)",
        _ => " (release)"
    }
);

pub const TARGET_OS: &str = cfg_select! {
    target_os = "windows" => "windows",
    target_os = "macos" => "osx",
    target_os = "linux" => "linux"
};

pub const NATIVE_ARCH: &str = cfg_select! {
    target_arch = "x86" => "32",
    target_arch = "x86_64" => "64",
    _ => "64"
};

pub const JAVA_BIN: &str = if cfg!(windows) { "javaw.exe" } else { "java" };

pub const ARCH_WIDTH: &str = if cfg!(target_pointer_width = "64") {
    "64"
} else {
    "32"
};

pub const LINE_ENDING: &str = if cfg!(windows) { "\r\n" } else { "\n" };
pub const CLASSPATH_SEPARATOR: &str = if cfg!(windows) { ";" } else { ":" };

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vision_meta_base_loads_art_from_the_fallback_host() {
        assert_eq!(art_url_base(META_URL_BASE), ART_FALLBACK_BASE);
        assert_eq!(
            art_url_base("https://firexaimbot66-cell.github.io/VisionMods/"),
            ART_FALLBACK_BASE
        );
    }

    #[test]
    fn a_custom_meta_base_keeps_its_own_art() {
        assert_eq!(
            art_url_base("https://example.invalid"),
            "https://example.invalid"
        );
        assert_eq!(art_url_base(ART_FALLBACK_BASE), ART_FALLBACK_BASE);
    }
}
