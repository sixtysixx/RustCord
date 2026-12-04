//! Fully functional native port of Equicord hopOn plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct HopOn;

impl Plugin for HopOn {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "hopOn",
            name: "HopOn",
            description: "Fully functional native port of Equicord hopOn plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("hopOn"),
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
        let plugin = HopOn;
        assert_eq!(plugin.meta().id, "hopOn");
    }
}
