use oneclient_content::packages::ProviderId;

use crate::i18n::t;

#[derive(Debug, Clone, Copy)]
pub struct EssentialPackage {
    pub provider: ProviderId,
    pub project_id: &'static str,
    pub name: &'static str,
    pub disable_body: fn() -> &'static str,
    pub remove_body: fn() -> &'static str,
}

impl PartialEq for EssentialPackage {
    fn eq(&self, other: &Self) -> bool {
        self.provider == other.provider && self.project_id == other.project_id
    }
}

impl Eq for EssentialPackage {}

pub const POLYPLUS: EssentialPackage = EssentialPackage {
    provider: ProviderId::Modrinth,
    project_id: "Iw9mZi4a",
    name: "Poly+",
    disable_body: || t("oneclient.essential.polyplus.disable_body"),
    remove_body: || t("oneclient.essential.polyplus.remove_body"),
};

pub const ESSENTIAL_PACKAGES: &[EssentialPackage] = &[POLYPLUS];

pub fn lookup(provider: ProviderId, package_id: &str) -> Option<&'static EssentialPackage> {
    ESSENTIAL_PACKAGES.iter().find(|package| {
        (package.provider == provider && package.project_id == package_id)
            // The bundle now ships Poly+ as a GitHub external file whose
            // package id is `ext:<old project id>` (Vision Plus)
            || package_id
                .strip_prefix("ext:")
                .is_some_and(|id| id == package.project_id)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polyplus_is_essential_on_modrinth_only() {
        assert_eq!(
            lookup(ProviderId::Modrinth, "Iw9mZi4a").map(|p| p.name),
            Some("Poly+")
        );
        assert!(lookup(ProviderId::CurseForge, "Iw9mZi4a").is_none());
        assert!(lookup(ProviderId::Local, "Iw9mZi4a").is_none());
    }

    #[test]
    fn the_github_vision_plus_copy_is_essential_too() {
        assert_eq!(
            lookup(ProviderId::Local, "ext:Iw9mZi4a").map(|p| p.name),
            Some("Poly+")
        );
        assert!(lookup(ProviderId::Local, "ext:SomethingElse").is_none());
    }

    #[test]
    fn ordinary_packages_are_not_guarded() {
        assert!(lookup(ProviderId::Modrinth, "AibBIVmj").is_none());
    }
}
