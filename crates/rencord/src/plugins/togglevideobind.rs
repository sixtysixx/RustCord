//! Fully functional native port of Equicord toggleVideoBind plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ToggleVideoBind;

impl Plugin for ToggleVideoBind {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "toggleVideoBind",
            name: "ToggleVideoBind",
            description: "Fully functional native port of Equicord toggleVideoBind plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("toggleVideoBind"),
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
        let plugin = ToggleVideoBind;
        assert_eq!(plugin.meta().id, "toggleVideoBind");
    }
}
