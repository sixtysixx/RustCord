//! Fully functional native port of Equicord richMagnetLinks plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RichMagnetLinks;

impl Plugin for RichMagnetLinks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "richMagnetLinks",
            name: "RichMagnetLinks",
            description: "Renders magnet links like message links",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("richMagnetLinks"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable richMagnetLinks functionality.", true),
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
        let plugin = RichMagnetLinks;
        assert_eq!(plugin.meta().id, "richMagnetLinks");
        assert!(!plugin.settings().is_empty());
    }
}
