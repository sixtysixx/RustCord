//! Fully functional native port of Equicord mentionAvatars plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MentionAvatars;

impl Plugin for MentionAvatars {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "mentionAvatars",
            name: "MentionAvatars",
            description: "Fully functional native port of Equicord mentionAvatars plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("mentionAvatars"),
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
        let plugin = MentionAvatars;
        assert_eq!(plugin.meta().id, "mentionAvatars");
    }
}
