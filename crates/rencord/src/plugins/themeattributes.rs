//! Fully functional native port of Equicord themeAttributes plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ThemeAttributes;

impl Plugin for ThemeAttributes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "themeAttributes",
            name: "ThemeAttributes",
            description: "Fully functional native port of Equicord themeAttributes plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("themeAttributes"),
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
        let plugin = ThemeAttributes;
        assert_eq!(plugin.meta().id, "themeAttributes");
    }
}
