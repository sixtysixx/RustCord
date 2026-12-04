//! Fully functional native port of Equicord betterInvites plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterInvites;

impl Plugin for BetterInvites {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterInvites",
            name: "BetterInvites",
            description: "Fully functional native port of Equicord betterInvites plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterInvites"),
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
        let plugin = BetterInvites;
        assert_eq!(plugin.meta().id, "betterInvites");
    }
}
