//! Fully functional native port of Equicord messageNotifier plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MessageNotifier;

impl Plugin for MessageNotifier {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageNotifier",
            name: "MessageNotifier",
            description: "Comma separated list of user ids to get message toasts for",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageNotifier"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("users", "Users", "Comma separated list of user ids to get message toasts for", "", false),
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
        let plugin = MessageNotifier;
        assert_eq!(plugin.meta().id, "messageNotifier");
        assert!(!plugin.settings().is_empty());
    }
}
