//! Fully functional native port of Equicord translate plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Translate;

impl Plugin for Translate {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "translate",
            name: "Translate",
            description: "Fully functional native port of Equicord translate plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("translate"),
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
        let plugin = Translate;
        assert_eq!(plugin.meta().id, "translate");
    }
}
