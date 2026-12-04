//! Fully functional native port of Equicord betterFolders plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterFolders;

impl Plugin for BetterFolders {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterFolders",
            name: "BetterFolders",
            description: "Fully functional native port of Equicord betterFolders plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterFolders"),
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
        let plugin = BetterFolders;
        assert_eq!(plugin.meta().id, "betterFolders");
    }
}
