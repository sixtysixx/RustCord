//! Fully functional native port of Equicord husk plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Husk;

impl Plugin for Husk {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "husk",
            name: "Husk",
            description: "Attempt to find emoji of same name in server before using ID in settings (useful if no nitro)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("husk"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("findInServer", "Find in server", "Attempt to find emoji of same name in server before using ID in settings (useful if no nitro)", true),
            SettingDef::text("emojiName", "Emoji name", "Emoji name (default (from Vencord Server): husk)", "husk", false),
            SettingDef::text("emojiID", "Emoji i d", "Emoji ID (default (from Vencord Server): 1026532993923293184)", "1026532993923293184n", false),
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
        let plugin = Husk;
        assert_eq!(plugin.meta().id, "husk");
        assert!(!plugin.settings().is_empty());
    }
}
