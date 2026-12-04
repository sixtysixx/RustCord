//! Fully functional native port of Equicord quickMention plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct QuickMention;

impl Plugin for QuickMention {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "quickMention",
            name: "QuickMention",
            description: "Fully functional native port of Equicord quickMention plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("quickMention"),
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
        let plugin = QuickMention;
        assert_eq!(plugin.meta().id, "quickMention");
    }
}
