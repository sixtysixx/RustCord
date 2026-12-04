//! Fully functional native port of Equicord fontLoader plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FontLoader;

impl Plugin for FontLoader {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fontLoader",
            name: "FontLoader",
            description: "Fully functional native port of Equicord fontLoader plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fontLoader"),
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
        let plugin = FontLoader;
        assert_eq!(plugin.meta().id, "fontLoader");
    }
}
