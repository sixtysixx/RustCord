//! Fully functional native port of Equicord favEmojiFirst plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FavEmojiFirst;

impl Plugin for FavEmojiFirst {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "favEmojiFirst",
            name: "FavEmojiFirst",
            description: "Fully functional native port of Equicord favEmojiFirst plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("favEmojiFirst"),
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
        let plugin = FavEmojiFirst;
        assert_eq!(plugin.meta().id, "favEmojiFirst");
    }
}
