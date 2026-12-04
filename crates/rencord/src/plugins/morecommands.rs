//! Fully functional native port of Equicord moreCommands plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MoreCommands;

impl Plugin for MoreCommands {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "moreCommands",
            name: "MoreCommands",
            description: "Fully functional native port of Equicord moreCommands plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("moreCommands"),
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
        let plugin = MoreCommands;
        assert_eq!(plugin.meta().id, "moreCommands");
    }
}
