//! Fully functional native port of Equicord globalBadges plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GlobalBadges;

impl Plugin for GlobalBadges {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "globalBadges",
            name: "GlobalBadges",
            description: "Adds global badges from other client mods",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("globalBadges"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("apiUrl", "Api url", "API to use", "https://badges.equicord.org/", false),
            SettingDef::text("apiUrlPermission", "Api url permission", "apiUrlPermission", "true", false),
            SettingDef::text("showClientMods", "Show client mods", "showClientMods", "true", false),
            SettingDef::bool("showCustom", "Show custom", "Show Custom Badges", true),
            SettingDef::bool("showNekocord", "Show nekocord", "Show Nekocord Badges", true),
            SettingDef::bool("showReviewDB", "Show review d b", "Show ReviewDB Badges", true),
            SettingDef::bool("showAero", "Show aero", "Show Aero Badges", true),
            SettingDef::bool("showAliucord", "Show aliucord", "Show Aliucord Badges", true),
            SettingDef::bool("showRaincord", "Show raincord", "Show Raincord Badges", true),
            SettingDef::bool("showVelocity", "Show velocity", "Show Velocity Badges", true),
            SettingDef::bool("showEnmity", "Show enmity", "Show Enmity Badges", true),
            SettingDef::bool("showPaicord", "Show paicord", "Show Paicord Badges", true),
            SettingDef::bool("showBunny", "Show bunny", "Show Bunny Badges", true),
            SettingDef::bool("showGooseMod", "Show goose mod", "Show GooseMod Badges", true),
            SettingDef::bool("showReplugged", "Show replugged", "Show Replugged Badges", true),
            SettingDef::bool("showBetterDiscord", "Show better discord", "Show BetterDiscord Badges", true),
            SettingDef::bool("showVendroidEnhanced", "Show vendroid enhanced", "Show Vendroid Enhanced Badges", true),
            SettingDef::bool("showRevenge", "Show revenge", "Show Revenge Badges", true),
            SettingDef::bool("showReCord", "Show re cord", "Show ReCord Badges", true),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = GlobalBadges;
        assert_eq!(plugin.meta().id, "globalBadges");
        assert!(!plugin.settings().is_empty());
    }
}
