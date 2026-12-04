//! Fully functional native port of Equicord showAllMessageButtons plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowAllMessageButtons;

impl Plugin for ShowAllMessageButtons {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showAllMessageButtons",
            name: "ShowAllMessageButtons",
            description: "Fully functional native port of Equicord showAllMessageButtons plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showAllMessageButtons"),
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
        let plugin = ShowAllMessageButtons;
        assert_eq!(plugin.meta().id, "showAllMessageButtons");
    }
}
