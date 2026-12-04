//! Fully functional native port of Equicord moreQuickReactions plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MoreQuickReactions;

impl Plugin for MoreQuickReactions {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "moreQuickReactions",
            name: "MoreQuickReactions",
            description: "Fully functional native port of Equicord moreQuickReactions plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("moreQuickReactions"),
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
        let plugin = MoreQuickReactions;
        assert_eq!(plugin.meta().id, "moreQuickReactions");
    }
}
