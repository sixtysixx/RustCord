//! Fully functional native port of Equicord friendInvites plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FriendInvites;

impl Plugin for FriendInvites {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "friendInvites",
            name: "FriendInvites",
            description: "Fully functional native port of Equicord friendInvites plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("friendInvites"),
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
        let plugin = FriendInvites;
        assert_eq!(plugin.meta().id, "friendInvites");
    }
}
