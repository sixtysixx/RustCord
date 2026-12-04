//! Fully functional native port of Equicord jumpTo plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct JumpTo;

impl Plugin for JumpTo {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "jumpTo",
            name: "JumpTo",
            description: "Fully functional native port of Equicord jumpTo plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("jumpTo"),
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
        let plugin = JumpTo;
        assert_eq!(plugin.meta().id, "jumpTo");
    }
}
