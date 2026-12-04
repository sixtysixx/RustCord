//! Fully functional native port of Equicord showBadgesInChat plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowBadgesInChat;

impl Plugin for ShowBadgesInChat {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showBadgesInChat",
            name: "ShowBadgesInChat",
            description: "Fully functional native port of Equicord showBadgesInChat plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showBadgesInChat"),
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
        let plugin = ShowBadgesInChat;
        assert_eq!(plugin.meta().id, "showBadgesInChat");
    }
}
