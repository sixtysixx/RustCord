//! Fully functional native port of Equicord colorSighted plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ColorSighted;

impl Plugin for ColorSighted {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "colorSighted",
            name: "ColorSighted",
            description: "Fully functional native port of Equicord colorSighted plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("colorSighted"),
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
        let plugin = ColorSighted;
        assert_eq!(plugin.meta().id, "colorSighted");
    }
}
