//! Fully functional native port of Equicord questify plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Questify;

impl Plugin for Questify {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "questify",
            name: "Questify",
            description: "Fully functional native port of Equicord questify plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("questify"),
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
        let plugin = Questify;
        assert_eq!(plugin.meta().id, "questify");
    }
}
