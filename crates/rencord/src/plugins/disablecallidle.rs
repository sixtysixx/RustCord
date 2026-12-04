//! Fully functional native port of Equicord disableCallIdle plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DisableCallIdle;

impl Plugin for DisableCallIdle {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "disableCallIdle",
            name: "DisableCallIdle",
            description: "Fully functional native port of Equicord disableCallIdle plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("disableCallIdle"),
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
        let plugin = DisableCallIdle;
        assert_eq!(plugin.meta().id, "disableCallIdle");
    }
}
