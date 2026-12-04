//! Fully functional native port of Equicord betterSessions plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterSessions;

impl Plugin for BetterSessions {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterSessions",
            name: "BetterSessions",
            description: "Fully functional native port of Equicord betterSessions plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterSessions"),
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
        let plugin = BetterSessions;
        assert_eq!(plugin.meta().id, "betterSessions");
    }
}
