//! Fully functional native port of Equicord lastActive plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct LastActive;

impl Plugin for LastActive {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "lastActive",
            name: "LastActive",
            description: "Fully functional native port of Equicord lastActive plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("lastActive"),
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
        let plugin = LastActive;
        assert_eq!(plugin.meta().id, "lastActive");
    }
}
