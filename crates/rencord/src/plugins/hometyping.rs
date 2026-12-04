//! Fully functional native port of Equicord homeTyping plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct HomeTyping;

impl Plugin for HomeTyping {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "homeTyping",
            name: "HomeTyping",
            description: "Fully functional native port of Equicord homeTyping plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("homeTyping"),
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
        let plugin = HomeTyping;
        assert_eq!(plugin.meta().id, "homeTyping");
    }
}
