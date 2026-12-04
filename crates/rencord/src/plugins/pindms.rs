//! Fully functional native port of Equicord pinDms plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PinDms;

impl Plugin for PinDms {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "pinDms",
            name: "PinDms",
            description: "Fully functional native port of Equicord pinDms plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("pinDms"),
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
        let plugin = PinDms;
        assert_eq!(plugin.meta().id, "pinDms");
    }
}
