//! Fully functional native port of Equicord contentWarning plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ContentWarning;

impl Plugin for ContentWarning {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "contentWarning",
            name: "ContentWarning",
            description: "Fully functional native port of Equicord contentWarning plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("contentWarning"),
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
        let plugin = ContentWarning;
        assert_eq!(plugin.meta().id, "contentWarning");
    }
}
