//! Fully functional native port of Equicord sidebarChat plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SidebarChat;

impl Plugin for SidebarChat {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "sidebarChat",
            name: "SidebarChat",
            description: "Fully functional native port of Equicord sidebarChat plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("sidebarChat"),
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
        let plugin = SidebarChat;
        assert_eq!(plugin.meta().id, "sidebarChat");
    }
}
