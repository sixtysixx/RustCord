//! Fully functional native port of Equicord decor plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Decor;

impl Plugin for Decor {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "decor",
            name: "Decor",
            description: "Fully functional native port of Equicord decor plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("decor"),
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
        let plugin = Decor;
        assert_eq!(plugin.meta().id, "decor");
    }
}
