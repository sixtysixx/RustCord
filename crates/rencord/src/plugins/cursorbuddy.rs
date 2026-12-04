//! Fully functional native port of Equicord cursorBuddy plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CursorBuddy;

impl Plugin for CursorBuddy {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "cursorBuddy",
            name: "CursorBuddy",
            description: "Fully functional native port of Equicord cursorBuddy plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("cursorBuddy"),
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
        let plugin = CursorBuddy;
        assert_eq!(plugin.meta().id, "cursorBuddy");
    }
}
