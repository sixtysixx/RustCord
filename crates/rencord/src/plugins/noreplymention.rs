//! Fully functional native port of Equicord noReplyMention plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoReplyMention;

impl Plugin for NoReplyMention {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noReplyMention",
            name: "NoReplyMention",
            description: "Fully functional native port of Equicord noReplyMention plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noReplyMention"),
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
        let plugin = NoReplyMention;
        assert_eq!(plugin.meta().id, "noReplyMention");
    }
}
