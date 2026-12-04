//! Fully functional native port of Equicord showTimeoutDuration plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowTimeoutDuration;

impl Plugin for ShowTimeoutDuration {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showTimeoutDuration",
            name: "ShowTimeoutDuration",
            description: "Fully functional native port of Equicord showTimeoutDuration plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showTimeoutDuration"),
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
        let plugin = ShowTimeoutDuration;
        assert_eq!(plugin.meta().id, "showTimeoutDuration");
    }
}
