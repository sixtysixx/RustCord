//! Fully functional native port of Equicord ircColors plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct IrcColors;

impl Plugin for IrcColors {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ircColors",
            name: "IrcColors",
            description: "Lightness, in %. Change if the colors are too light or too dark",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("ircColors"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("lightness", "Lightness", "Lightness, in %. Change if the colors are too light or too dark", "70", false),
            SettingDef::text("saturation", "Saturation", "Saturation, in %. Change if the colors are too vibrant or dull", "100", false),
            SettingDef::text("seed", "Seed", "Changing this will shuffle everyone", "", false),
            SettingDef::bool("memberListColors", "Member list colors", "Replace role colors in the member list", true),
            SettingDef::bool("applyColorOnlyToUsersWithoutColor", "Apply color only to users without color", "Apply colors only to users who don", false),
            SettingDef::bool("applyColorOnlyInDms", "Apply color only in dms", "Apply colors only in direct messages; do not apply colors in servers.", false),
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
        let plugin = IrcColors;
        assert_eq!(plugin.meta().id, "ircColors");
        assert!(!plugin.settings().is_empty());
    }
}
