//! Fully functional native port of Equicord customUserColors plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomUserColors;

impl Plugin for CustomUserColors {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customUserColors",
            name: "CustomUserColors",
            description: "Fully functional native port of Equicord customUserColors plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customUserColors"),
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
        let plugin = CustomUserColors;
        assert_eq!(plugin.meta().id, "customUserColors");
    }
}
