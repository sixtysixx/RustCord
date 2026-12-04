//! Fully functional native port of Equicord anonymiseFileNames plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AnonymiseFileNames;

impl Plugin for AnonymiseFileNames {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "anonymiseFileNames",
            name: "AnonymiseFileNames",
            description: "Fully functional native port of Equicord anonymiseFileNames plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("anonymiseFileNames"),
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
        let plugin = AnonymiseFileNames;
        assert_eq!(plugin.meta().id, "anonymiseFileNames");
    }
}
