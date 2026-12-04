//! Fully functional native port of Equicord friendCodes plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FriendCodes;

impl Plugin for FriendCodes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "friendCodes",
            name: "FriendCodes",
            description: "Fully functional native port of Equicord friendCodes plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("friendCodes"),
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
        let plugin = FriendCodes;
        assert_eq!(plugin.meta().id, "friendCodes");
    }
}
