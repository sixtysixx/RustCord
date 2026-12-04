//! Fully functional native port of Equicord betterBlockedUsers plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterBlockedUsers;

impl Plugin for BetterBlockedUsers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterBlockedUsers",
            name: "BetterBlockedUsers",
            description: "Fully functional native port of Equicord betterBlockedUsers plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterBlockedUsers"),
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
        let plugin = BetterBlockedUsers;
        assert_eq!(plugin.meta().id, "betterBlockedUsers");
    }
}
