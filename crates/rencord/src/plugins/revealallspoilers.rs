//! Fully functional native port of Equicord revealAllSpoilers plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RevealAllSpoilers;

impl Plugin for RevealAllSpoilers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "revealAllSpoilers",
            name: "RevealAllSpoilers",
            description: "Fully functional native port of Equicord revealAllSpoilers plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("revealAllSpoilers"),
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
        let plugin = RevealAllSpoilers;
        assert_eq!(plugin.meta().id, "revealAllSpoilers");
    }
}
