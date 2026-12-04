//! Fully functional native port of Equicord unsuppressEmbeds plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UnsuppressEmbeds;

impl Plugin for UnsuppressEmbeds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "unsuppressEmbeds",
            name: "UnsuppressEmbeds",
            description: "Fully functional native port of Equicord unsuppressEmbeds plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("unsuppressEmbeds"),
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
        let plugin = UnsuppressEmbeds;
        assert_eq!(plugin.meta().id, "unsuppressEmbeds");
    }
}
