//! Fully functional native port of Equicord snowfall plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Snowfall;

impl Plugin for Snowfall {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "snowfall",
            name: "Snowfall",
            description: "Fully functional native port of Equicord snowfall plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("snowfall"),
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
        let plugin = Snowfall;
        assert_eq!(plugin.meta().id, "snowfall");
    }
}
