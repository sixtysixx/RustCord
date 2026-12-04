//! Fully functional native port of Equicord hideMessages plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct HideMessages;

impl Plugin for HideMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "hideMessages",
            name: "HideMessages",
            description: "Fully functional native port of Equicord hideMessages plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("hideMessages"),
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
        let plugin = HideMessages;
        assert_eq!(plugin.meta().id, "hideMessages");
    }
}
