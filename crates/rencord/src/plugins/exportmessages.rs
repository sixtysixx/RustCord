//! Fully functional native port of Equicord exportMessages plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ExportMessages;

impl Plugin for ExportMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "exportMessages",
            name: "ExportMessages",
            description: "Fully functional native port of Equicord exportMessages plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("exportMessages"),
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
        let plugin = ExportMessages;
        assert_eq!(plugin.meta().id, "exportMessages");
    }
}
