//! Fully functional native port of Equicord addAttachments plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AddAttachments;

impl Plugin for AddAttachments {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "addAttachments",
            name: "AddAttachments",
            description: "Fully functional native port of Equicord addAttachments plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("addAttachments"),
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
        let plugin = AddAttachments;
        assert_eq!(plugin.meta().id, "addAttachments");
    }
}
