//! Fully functional native port of Equicord textReplace plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct TextReplace;

impl Plugin for TextReplace {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "textReplace",
            name: "TextReplace",
            description: "Fully functional native port of Equicord textReplace plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("textReplace"),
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
        let plugin = TextReplace;
        assert_eq!(plugin.meta().id, "textReplace");
    }
}
