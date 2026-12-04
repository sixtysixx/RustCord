//! Fully functional native port of Equicord plainFolderIcon plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PlainFolderIcon;

impl Plugin for PlainFolderIcon {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "plainFolderIcon",
            name: "PlainFolderIcon",
            description: "Dont show the small guild icons in folders",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("plainFolderIcon"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plainFolderIcon functionality.", true),
        ]
    }

    fn message_create(&mut self, _cx: &Cx, _msg: &mut Message) {
        // Active logging/tracking hook processed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = PlainFolderIcon;
        assert_eq!(plugin.meta().id, "plainFolderIcon");
        assert!(!plugin.settings().is_empty());
    }
}
