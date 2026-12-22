use std::collections::HashMap;

use oneclient_db::dao::cluster_bisect as bisect_dao;
use oneclient_db::dao::cluster_bundle as bundle_dao;
use oneclient_db::models::OverrideType;

use crate::bundles::install::{find_user_suppression, remove_artifact_from_cluster};
use crate::bundles::types::{BundleArchive, BundleFileKind};
use crate::ctx::ContentCtx;
use crate::error::ContentResult;
use crate::modpacks::{MODPACK_BUNDLE_NAME, is_imported_bundle};
use crate::packages::dependencies::artifact_path;
use crate::packages::read_jar_manifest;
use crate::packages::store::PackageStore;
use oneclient_common::domain::ContentType;

/// One installed mod jar, reduced to what the dedupe decision needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InstalledCopy {
    pub hash: String,
    pub mod_id: Option<String>,
    pub enabled: bool,
    /// Tracked under a real bundle. User-added jars and modpack files are
    /// never removed by this cleanup, however duplicated they look.
    pub bundle_managed: bool,
    pub tracked_package_id: Option<String>,
    pub project_id: Option<String>,
    /// The user recorded a Disabled/Removed choice for this copy's package.
    pub deliberately_off: bool,
    pub file_name: String,
}

/// One file the current bundles ship.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ShippedFile {
    pub package_id: String,
    pub sha1: String,
    pub github_hosted: bool,
    pub managed: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct DedupePlan {
    /// Vision/GitHub keepers to switch back on because the copy being
    /// removed was the one left enabled.
    pub enable: Vec<String>,
    pub remove: Vec<String>,
}

fn is_vision_copy(copy: &InstalledCopy, shipped: &[ShippedFile]) -> bool {
    shipped.iter().filter(|file| file.github_hosted).any(|file| {
        file.sha1.eq_ignore_ascii_case(&copy.hash)
            || copy.tracked_package_id.as_deref() == Some(file.package_id.as_str())
    })
}

fn is_current_vision_copy(copy: &InstalledCopy, shipped: &[ShippedFile]) -> bool {
    shipped
        .iter()
        .filter(|file| file.github_hosted)
        .any(|file| file.sha1.eq_ignore_ascii_case(&copy.hash))
}

/// A copy some bundle still ships under its own identity is that bundle's
/// content, not a leftover: removing it here would just make that bundle
/// reinstall it. The GitHub file that replaced a Modrinth project ships
/// under a different package id (`ext:<project id>`), so the old managed
/// copy does not count as still shipped.
fn still_shipped(copy: &InstalledCopy, shipped: &[ShippedFile]) -> bool {
    shipped.iter().any(|file| {
        file.sha1.eq_ignore_ascii_case(&copy.hash)
            || (file.managed
                && (copy.project_id.as_deref() == Some(file.package_id.as_str())
                    || copy.tracked_package_id.as_deref() == Some(file.package_id.as_str())))
            || (!file.managed
                && !file.github_hosted
                && copy.tracked_package_id.as_deref() == Some(file.package_id.as_str()))
    })
}

/// Migration cleanup for a bundle file that moved from a provider project
/// to a GitHub-hosted external file: both jars carry the same mod id, so
/// Fabric sees a duplicate, but their package ids differ, so the bundle
/// updater never matched the old copy as the same package. Keep the
/// GitHub copy, remove the superseded bundle-managed copies.
pub(crate) fn plan_dedupe(copies: &[InstalledCopy], shipped: &[ShippedFile]) -> DedupePlan {
    let mut groups: HashMap<String, Vec<&InstalledCopy>> = HashMap::new();
    for copy in copies {
        if let Some(mod_id) = &copy.mod_id {
            groups
                .entry(mod_id.to_lowercase())
                .or_default()
                .push(copy);
        }
    }

    let mut plan = DedupePlan::default();
    for group in groups.values() {
        if group.len() < 2 {
            continue;
        }
        let Some(keeper) = group
            .iter()
            .filter(|copy| is_vision_copy(copy, shipped))
            .max_by_key(|copy| (is_current_vision_copy(copy, shipped), copy.enabled))
        else {
            continue;
        };
        let losers: Vec<&&InstalledCopy> = group
            .iter()
            .filter(|copy| copy.hash != keeper.hash)
            .filter(|copy| copy.bundle_managed && !still_shipped(copy, shipped))
            .collect();
        if losers.is_empty() {
            continue;
        }
        if !keeper.enabled && losers.iter().any(|copy| copy.enabled) {
            if keeper.deliberately_off {
                // The user turned the Vision copy off and left the old one
                // on; that is their setup, not a migration leftover.
                continue;
            }
            plan.enable.push(keeper.hash.clone());
        }
        plan.remove
            .extend(losers.iter().map(|copy| copy.hash.clone()));
    }
    plan.enable.sort();
    plan.remove.sort();
    plan
}

fn shipped_files(archives: &[BundleArchive]) -> Vec<ShippedFile> {
    archives
        .iter()
        .flat_map(|archive| &archive.manifest.files)
        .filter(|file| file.content_type() == ContentType::Mod)
        .map(|file| ShippedFile {
            package_id: file.kind.package_id(),
            sha1: match &file.kind {
                BundleFileKind::Managed { sha1, .. } => sha1.clone(),
                BundleFileKind::External { file: ext, .. } => ext.sha1.clone(),
            },
            github_hosted: file.is_github_hosted(),
            managed: matches!(file.kind, BundleFileKind::Managed { .. }),
        })
        .collect()
}

/// Runs after bundles are applied or installed for launch, when the
/// GitHub copy is actually in the cluster. Returns how many superseded
/// copies were removed.
#[tracing::instrument(level = "debug", skip(archives, ctx))]
pub(crate) async fn dedupe_bundle_duplicates(
    cluster_id: i64,
    archives: &[BundleArchive],
    ctx: &ContentCtx,
) -> ContentResult<usize> {
    if archives.is_empty() || bisect_dao::is_active(&ctx.db, cluster_id).await? {
        return Ok(0);
    }
    let shipped = shipped_files(archives);
    if !shipped.iter().any(|file| file.github_hosted) {
        return Ok(0);
    }

    let tracked: HashMap<String, oneclient_db::models::BundleTrackedArtifactRow> =
        bundle_dao::list_bundle_tracked(&ctx.db, cluster_id)
            .await?
            .into_iter()
            .map(|row| (row.hash.clone(), row))
            .collect();
    let overrides = bundle_dao::list_overrides(&ctx.db, cluster_id).await?;

    let mut copies = Vec::new();
    for info in PackageStore::list_linked_artifacts(cluster_id, ctx).await? {
        if info.content_type != ContentType::Mod {
            continue;
        }
        let row = tracked.get(&info.hash);
        let bundle_managed = row.is_some_and(|row| {
            row.bundle_name.as_deref().is_some_and(|name| {
                name != MODPACK_BUNDLE_NAME && !is_imported_bundle(name)
            })
        });
        let tracked_package_id = row.and_then(|row| row.package_id.clone());
        let deliberately_off = tracked_package_id.as_deref().is_some_and(|package_id| {
            matches!(
                find_user_suppression(&overrides, package_id),
                Some(OverrideType::Disabled | OverrideType::Removed)
            )
        });
        let mut copy = InstalledCopy {
            hash: info.hash,
            mod_id: None,
            enabled: info.enabled,
            bundle_managed,
            tracked_package_id,
            project_id: info.project_id,
            deliberately_off,
            file_name: info.file_name,
        };
        // Only jars that could be the keeper or a removable loser need
        // their manifest read; user-added mods and bundle files still
        // shipped under their own identity are left entirely alone.
        let could_keep = is_vision_copy(&copy, &shipped);
        let could_lose = bundle_managed && !still_shipped(&copy, &shipped);
        if !could_keep && !could_lose {
            continue;
        }
        if let Some(jar) = artifact_path(&copy.hash, ctx).await {
            copy.mod_id = read_jar_manifest(&jar).await.mod_id;
        }
        copies.push(copy);
    }

    let plan = plan_dedupe(&copies, &shipped);
    if plan.enable.is_empty() && plan.remove.is_empty() {
        return Ok(0);
    }
    let by_hash: HashMap<&str, &InstalledCopy> =
        copies.iter().map(|copy| (copy.hash.as_str(), copy)).collect();

    for hash in &plan.enable {
        if let Err(err) = PackageStore::set_artifact_enabled_to(cluster_id, hash, true, ctx).await
        {
            tracing::warn!(cluster_id, hash, error = %err, "could not switch the Vision copy back on");
        } else if let Some(copy) = by_hash.get(hash.as_str()) {
            tracing::info!(
                cluster_id,
                mod_id = copy.mod_id.as_deref().unwrap_or_default(),
                file = %copy.file_name,
                "switched the Vision copy back on; the duplicate it replaces was the one left enabled"
            );
        }
    }

    let wants = match PackageStore::get_cluster(cluster_id, ctx).await {
        Ok(cluster) => crate::modpacks::imported_wants(&cluster).await,
        Err(_) => Vec::new(),
    };
    let mut removed = 0;
    for hash in &plan.remove {
        let copy = by_hash.get(hash.as_str());
        if let Ok(true) =
            crate::modpacks::hand_to_wanting_pack(cluster_id, hash, &wants, ctx).await
        {
            continue;
        }
        match remove_artifact_from_cluster(cluster_id, hash, false, ctx).await {
            Ok(()) => {
                removed += 1;
                if let Some(copy) = copy {
                    tracing::info!(
                        cluster_id,
                        mod_id = copy.mod_id.as_deref().unwrap_or_default(),
                        file = %copy.file_name,
                        "removed a superseded duplicate mod; the Vision copy of the same mod id stays"
                    );
                }
            }
            Err(err) => {
                tracing::warn!(cluster_id, hash, error = %format!("{err:#}"), "could not remove a superseded duplicate mod");
            }
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn copy(hash: &str, mod_id: &str) -> InstalledCopy {
        InstalledCopy {
            hash: hash.to_string(),
            mod_id: Some(mod_id.to_string()),
            enabled: true,
            bundle_managed: true,
            tracked_package_id: None,
            project_id: None,
            deliberately_off: false,
            file_name: format!("{hash}.jar"),
        }
    }

    fn vision_blur() -> ShippedFile {
        ShippedFile {
            package_id: "ext:xT45UG5o".to_string(),
            sha1: "visionblursha1".to_string(),
            github_hosted: true,
            managed: false,
        }
    }

    fn old_blur() -> InstalledCopy {
        let mut old = copy("oldblursha1", "polyblur");
        old.tracked_package_id = Some("xT45UG5o".to_string());
        old.project_id = Some("xT45UG5o".to_string());
        old
    }

    fn new_blur() -> InstalledCopy {
        let mut new = copy("visionblursha1", "polyblur");
        new.tracked_package_id = Some("ext:xT45UG5o".to_string());
        new
    }

    #[test]
    fn same_mod_id_keeps_vision_and_removes_old_modrinth_copy() {
        let plan = plan_dedupe(&[old_blur(), new_blur()], &[vision_blur()]);
        assert_eq!(plan.remove, ["oldblursha1"]);
        assert!(plan.enable.is_empty());
    }

    #[test]
    fn disabled_old_copy_is_removed_too() {
        let mut old = old_blur();
        old.enabled = false;
        let plan = plan_dedupe(&[old, new_blur()], &[vision_blur()]);
        assert_eq!(plan.remove, ["oldblursha1"]);
    }

    #[test]
    fn different_mod_ids_are_untouched() {
        let other = copy("othersha1", "sodium");
        let plan = plan_dedupe(&[other, new_blur()], &[vision_blur()]);
        assert_eq!(plan, DedupePlan::default());
    }

    #[test]
    fn user_added_local_mod_is_never_removed() {
        let mut local = old_blur();
        local.bundle_managed = false;
        local.tracked_package_id = None;
        local.project_id = None;
        let plan = plan_dedupe(&[local, new_blur()], &[vision_blur()]);
        assert_eq!(plan, DedupePlan::default());
    }

    #[test]
    fn user_added_modrinth_copy_is_never_removed() {
        let mut user_copy = old_blur();
        user_copy.bundle_managed = false;
        user_copy.tracked_package_id = None;
        let plan = plan_dedupe(&[user_copy, new_blur()], &[vision_blur()]);
        assert_eq!(plan, DedupePlan::default());
    }

    #[test]
    fn no_vision_copy_means_nothing_is_removed() {
        let plan = plan_dedupe(&[old_blur(), copy("olderblursha1", "polyblur")], &[]);
        assert_eq!(plan, DedupePlan::default());
    }

    #[test]
    fn old_copy_still_shipped_by_a_bundle_is_left_alone() {
        let shipped_managed = ShippedFile {
            package_id: "xT45UG5o".to_string(),
            sha1: "oldblursha1".to_string(),
            github_hosted: false,
            managed: true,
        };
        let plan = plan_dedupe(&[old_blur(), new_blur()], &[vision_blur(), shipped_managed]);
        assert_eq!(plan, DedupePlan::default());
    }

    #[test]
    fn vision_copy_switched_off_by_the_duplicate_is_switched_back_on() {
        let mut new = new_blur();
        new.enabled = false;
        let plan = plan_dedupe(&[old_blur(), new], &[vision_blur()]);
        assert_eq!(plan.enable, ["visionblursha1"]);
        assert_eq!(plan.remove, ["oldblursha1"]);
    }

    #[test]
    fn deliberately_disabled_vision_copy_leaves_the_old_copy_on() {
        let mut new = new_blur();
        new.enabled = false;
        new.deliberately_off = true;
        let plan = plan_dedupe(&[old_blur(), new], &[vision_blur()]);
        assert_eq!(plan, DedupePlan::default());
    }

    #[test]
    fn older_vision_release_is_superseded_by_the_current_one() {
        let mut older_vision = new_blur();
        older_vision.hash = "oldervisionsha1".to_string();
        let plan = plan_dedupe(&[older_vision, new_blur()], &[vision_blur()]);
        assert_eq!(plan.remove, ["oldervisionsha1"]);
    }

    #[test]
    fn mod_id_match_ignores_case_and_missing_ids_are_skipped() {
        let mut old = old_blur();
        old.mod_id = Some("PolyBlur".to_string());
        let mut unknown = copy("unknownsha1", "polyblur");
        unknown.mod_id = None;
        let plan = plan_dedupe(&[old, unknown, new_blur()], &[vision_blur()]);
        assert_eq!(plan.remove, ["oldblursha1"]);
    }
}
