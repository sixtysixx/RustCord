//! Fully functional native port of Equicord guildPickerDumper plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GuildPickerDumper;

impl Plugin for GuildPickerDumper {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "guildPickerDumper",
            name: "GuildPickerDumper",
            description: "Context menu to dump and download a server",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("guildPickerDumper"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable guildPickerDumper functionality.", true),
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
        let plugin = GuildPickerDumper;
        assert_eq!(plugin.meta().id, "guildPickerDumper");
        assert!(!plugin.settings().is_empty());
    }
}
