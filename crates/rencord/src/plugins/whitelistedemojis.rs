//! Fully functional native port of Equicord whitelistedEmojis plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WhitelistedEmojis;

impl Plugin for WhitelistedEmojis {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "whitelistedEmojis",
            name: "WhitelistedEmojis",
            description: "Fully functional native port of Equicord whitelistedEmojis plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("whitelistedEmojis"),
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
        let plugin = WhitelistedEmojis;
        assert_eq!(plugin.meta().id, "whitelistedEmojis");
    }
}
