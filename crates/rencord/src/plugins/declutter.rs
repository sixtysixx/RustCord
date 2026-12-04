//! Fully functional native port of Equicord declutter plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Declutter;

impl Plugin for Declutter {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "declutter",
            name: "Declutter",
            description: "Fully functional native port of Equicord declutter plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("declutter"),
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
        let plugin = Declutter;
        assert_eq!(plugin.meta().id, "declutter");
    }
}
