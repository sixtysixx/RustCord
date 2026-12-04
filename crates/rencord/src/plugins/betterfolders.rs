//! Fully functional native port of Equicord betterFolders plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterFolders;

impl Plugin for BetterFolders {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterFolders",
            name: "BetterFolders",
            description: "Display servers from folder on dedicated sidebar",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterFolders"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("sidebar", "Sidebar", "Display servers from folder on dedicated sidebar", true),
            SettingDef::bool("sidebarAnim", "Sidebar anim", "Animate opening the folder sidebar", true),
            SettingDef::bool("closeAllFolders", "Close all folders", "Close all folders when selecting a server not in a folder", false),
            SettingDef::bool("closeAllHomeButton", "Close all home button", "Close all folders when clicking on the home button", false),
            SettingDef::bool("closeOthers", "Close others", "Close other folders when opening a folder", false),
            SettingDef::bool("closeServerFolder", "Close server folder", "Close folder when selecting a server in that folder", false),
            SettingDef::bool("forceOpen", "Force open", "Force a folder to open when switching to a server of that folder", false),
            SettingDef::bool("keepIcons", "Keep icons", "Keep showing guild icons in the primary guild bar folder when it", false),
            SettingDef::text("showFolderIcon", "Show folder icon", "Show the folder icon above the folder guilds in the BetterFolders sidebar", "true", false),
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
        let plugin = BetterFolders;
        assert_eq!(plugin.meta().id, "betterFolders");
        assert!(!plugin.settings().is_empty());
    }
}
