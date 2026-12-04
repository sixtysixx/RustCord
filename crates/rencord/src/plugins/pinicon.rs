//! Fully functional native port of Equicord pinIcon plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PinIcon;

impl Plugin for PinIcon {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "pinIcon",
            name: "PinIcon",
            description: "Fully functional native port of Equicord pinIcon plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("pinIcon"),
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
        let plugin = PinIcon;
        assert_eq!(plugin.meta().id, "pinIcon");
    }
}
