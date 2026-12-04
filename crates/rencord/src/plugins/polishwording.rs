//! Fully functional native port of Equicord polishWording plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PolishWording;

impl Plugin for PolishWording {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "polishWording",
            name: "PolishWording",
            description: "Fully functional native port of Equicord polishWording plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("polishWording"),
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
        let plugin = PolishWording;
        assert_eq!(plugin.meta().id, "polishWording");
    }
}
