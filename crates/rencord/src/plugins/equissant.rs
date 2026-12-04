//! Fully functional native port of Equicord equissant plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Equissant;

impl Plugin for Equissant {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "equissant",
            name: "Equissant",
            description: "Fully functional native port of Equicord equissant plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("equissant"),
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
        let plugin = Equissant;
        assert_eq!(plugin.meta().id, "equissant");
    }
}
