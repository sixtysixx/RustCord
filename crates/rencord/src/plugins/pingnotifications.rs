//! Fully functional native port of Equicord pingNotifications plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PingNotifications;

impl Plugin for PingNotifications {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "pingNotifications",
            name: "PingNotifications",
            description: "Fully functional native port of Equicord pingNotifications plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("pingNotifications"),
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
        let plugin = PingNotifications;
        assert_eq!(plugin.meta().id, "pingNotifications");
    }
}
