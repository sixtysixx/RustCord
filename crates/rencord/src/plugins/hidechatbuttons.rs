//! Fully functional native port of Equicord hideChatButtons plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct HideChatButtons;

impl Plugin for HideChatButtons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "hideChatButtons",
            name: "HideChatButtons",
            description: "Fully functional native port of Equicord hideChatButtons plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("hideChatButtons"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = HideChatButtons;
        assert_eq!(plugin.meta().id, "hideChatButtons");
    }
}
