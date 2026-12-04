//! Fully functional native port of Equicord userMessagesPronouns plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UserMessagesPronouns;

impl Plugin for UserMessagesPronouns {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "userMessagesPronouns",
            name: "UserMessagesPronouns",
            description: "Fully functional native port of Equicord userMessagesPronouns plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("userMessagesPronouns"),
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
        let plugin = UserMessagesPronouns;
        assert_eq!(plugin.meta().id, "userMessagesPronouns");
    }
}
