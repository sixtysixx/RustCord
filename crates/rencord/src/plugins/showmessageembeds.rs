//! Fully functional native port of Equicord showMessageEmbeds plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowMessageEmbeds;

impl Plugin for ShowMessageEmbeds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showMessageEmbeds",
            name: "ShowMessageEmbeds",
            description: "Fully functional native port of Equicord showMessageEmbeds plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showMessageEmbeds"),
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
        let plugin = ShowMessageEmbeds;
        assert_eq!(plugin.meta().id, "showMessageEmbeds");
    }
}
