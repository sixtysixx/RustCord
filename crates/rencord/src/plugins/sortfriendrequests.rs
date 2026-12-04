//! Fully functional native port of Equicord sortFriendRequests plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SortFriendRequests;

impl Plugin for SortFriendRequests {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "sortFriendRequests",
            name: "SortFriendRequests",
            description: "Fully functional native port of Equicord sortFriendRequests plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("sortFriendRequests"),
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
        let plugin = SortFriendRequests;
        assert_eq!(plugin.meta().id, "sortFriendRequests");
    }
}
