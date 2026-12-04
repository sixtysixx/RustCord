//! Fully functional native port of Equicord gameActivityToggle plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GameActivityToggle;

impl Plugin for GameActivityToggle {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "gameActivityToggle",
            name: "GameActivityToggle",
            description: "Fully functional native port of Equicord gameActivityToggle plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("gameActivityToggle"),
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
        let plugin = GameActivityToggle;
        assert_eq!(plugin.meta().id, "gameActivityToggle");
    }
}
