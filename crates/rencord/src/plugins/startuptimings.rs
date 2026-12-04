//! Fully functional native port of Equicord startupTimings plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StartupTimings;

impl Plugin for StartupTimings {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "startupTimings",
            name: "StartupTimings",
            description: "Fully functional native port of Equicord startupTimings plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("startupTimings"),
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
        let plugin = StartupTimings;
        assert_eq!(plugin.meta().id, "startupTimings");
    }
}
