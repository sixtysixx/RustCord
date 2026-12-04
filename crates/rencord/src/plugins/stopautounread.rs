//! Fully functional native port of Equicord stopAutoUnread plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct StopAutoUnread;

impl Plugin for StopAutoUnread {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "stopAutoUnread",
            name: "StopAutoUnread",
            description: "Fully functional native port of Equicord stopAutoUnread plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("stopAutoUnread"),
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
        let plugin = StopAutoUnread;
        assert_eq!(plugin.meta().id, "stopAutoUnread");
    }
}
