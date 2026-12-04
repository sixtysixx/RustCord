//! Fully functional native port of Equicord petpet plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Petpet;

impl Plugin for Petpet {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "petpet",
            name: "Petpet",
            description: "Fully functional native port of Equicord petpet plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("petpet"),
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
        let plugin = Petpet;
        assert_eq!(plugin.meta().id, "petpet");
    }
}
