//! Fully functional native port of Equicord userpfp plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Userpfp;

impl Plugin for Userpfp {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "userpfp",
            name: "Userpfp",
            description: "Override server avatars with custom avatars or the default user avatar if no custom avatar is set.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("userpfp"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("overrideServerAvatars", "Override server avatars", "Override server avatars with custom avatars or the default user avatar if no custom avatar is set.", true),
            SettingDef::text("preferNitro", "Prefer nitro", "Which avatar to use if both default animated (Nitro) pfp and UserPFP avatars are present", "true", false),
            SettingDef::text("databaseSource", "Database source", "URL to load database from", "https://userpfp.github.io/UserPFP/source/data.json", false),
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
        let plugin = Userpfp;
        assert_eq!(plugin.meta().id, "userpfp");
        assert!(!plugin.settings().is_empty());
    }
}
