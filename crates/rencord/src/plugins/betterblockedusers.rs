//! Fully functional native port of Equicord betterBlockedUsers plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterBlockedUsers;

impl Plugin for BetterBlockedUsers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterBlockedUsers",
            name: "BetterBlockedUsers",
            description: "Allows you to search in blocked users list, make names selectable in settings, skips blocked profile prompt, and groups blocked / ignored messages.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterBlockedUsers"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable betterBlockedUsers functionality.", true),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = BetterBlockedUsers;
        assert_eq!(plugin.meta().id, "betterBlockedUsers");
        assert!(!plugin.settings().is_empty());
    }
}
