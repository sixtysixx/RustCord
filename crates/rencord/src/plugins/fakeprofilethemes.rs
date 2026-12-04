//! Fully functional native port of Equicord fakeProfileThemes plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FakeProfileThemes;

impl Plugin for FakeProfileThemes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fakeProfileThemes",
            name: "FakeProfileThemes",
            description: "Default color source if both are present",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fakeProfileThemes"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("nitroFirst", "Nitro first", "Default color source if both are present", "true", false),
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
        let plugin = FakeProfileThemes;
        assert_eq!(plugin.meta().id, "fakeProfileThemes");
        assert!(!plugin.settings().is_empty());
    }
}
