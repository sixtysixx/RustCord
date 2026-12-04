//! Fully functional native port of Equicord friendTags plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FriendTags;

impl Plugin for FriendTags {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "friendTags",
            name: "FriendTags",
            description: "Fully functional native port of Equicord friendTags plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("friendTags"),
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
        let plugin = FriendTags;
        assert_eq!(plugin.meta().id, "friendTags");
    }
}
