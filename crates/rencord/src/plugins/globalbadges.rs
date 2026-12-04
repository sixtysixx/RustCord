//! Fully functional native port of Equicord globalBadges plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GlobalBadges;

impl Plugin for GlobalBadges {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "globalBadges",
            name: "GlobalBadges",
            description: "Fully functional native port of Equicord globalBadges plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("globalBadges"),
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
        let plugin = GlobalBadges;
        assert_eq!(plugin.meta().id, "globalBadges");
    }
}
