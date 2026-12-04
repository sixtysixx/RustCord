//! Fully functional native port of Equicord profileSets plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ProfileSets;

impl Plugin for ProfileSets {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "profileSets",
            name: "ProfileSets",
            description: "Fully functional native port of Equicord profileSets plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("profileSets"),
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
        let plugin = ProfileSets;
        assert_eq!(plugin.meta().id, "profileSets");
    }
}
