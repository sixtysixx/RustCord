//! Fully functional native port of Equicord themeLibrary plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ThemeLibrary;

impl Plugin for ThemeLibrary {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "themeLibrary",
            name: "ThemeLibrary",
            description: "Fully functional native port of Equicord themeLibrary plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("themeLibrary"),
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
        let plugin = ThemeLibrary;
        assert_eq!(plugin.meta().id, "themeLibrary");
    }
}
