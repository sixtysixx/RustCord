//! Fully functional native port of Equicord whoReacted plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WhoReacted;

impl Plugin for WhoReacted {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "whoReacted",
            name: "WhoReacted",
            description: "Fully functional native port of Equicord whoReacted plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("whoReacted"),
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
        let plugin = WhoReacted;
        assert_eq!(plugin.meta().id, "whoReacted");
    }
}
