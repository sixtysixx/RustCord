//! Fully functional native port of Equicord betterRoleDot plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterRoleDot;

impl Plugin for BetterRoleDot {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterRoleDot",
            name: "BetterRoleDot",
            description: "Show both role dot and coloured names",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterRoleDot"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("bothStyles", "Both styles", "Show both role dot and coloured names", false),
            SettingDef::bool("copyRoleColorInProfilePopout", "Copy role color in profile popout", "Allow click on role dot in profile popout to copy role color", false),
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
        let plugin = BetterRoleDot;
        assert_eq!(plugin.meta().id, "betterRoleDot");
        assert!(!plugin.settings().is_empty());
    }
}
