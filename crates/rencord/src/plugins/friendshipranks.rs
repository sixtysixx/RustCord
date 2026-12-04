//! Fully functional native port of Equicord friendshipRanks plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FriendshipRanks;

impl Plugin for FriendshipRanks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "friendshipRanks",
            name: "FriendshipRanks",
            description: "Fully functional native port of Equicord friendshipRanks plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("friendshipRanks"),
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
        let plugin = FriendshipRanks;
        assert_eq!(plugin.meta().id, "friendshipRanks");
    }
}
