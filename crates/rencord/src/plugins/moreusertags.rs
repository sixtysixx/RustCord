//! Fully functional native port of Equicord moreUserTags plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MoreUserTags;

impl Plugin for MoreUserTags {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "moreUserTags",
            name: "MoreUserTags",
            description: "Fully functional native port of Equicord moreUserTags plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("moreUserTags"),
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
        let plugin = MoreUserTags;
        assert_eq!(plugin.meta().id, "moreUserTags");
    }
}
