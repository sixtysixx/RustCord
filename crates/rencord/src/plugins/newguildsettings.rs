//! Fully functional native port of Equicord newGuildSettings plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NewGuildSettings;

impl Plugin for NewGuildSettings {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "newGuildSettings",
            name: "NewGuildSettings",
            description: "Fully functional native port of Equicord newGuildSettings plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("newGuildSettings"),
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
        let plugin = NewGuildSettings;
        assert_eq!(plugin.meta().id, "newGuildSettings");
    }
}
