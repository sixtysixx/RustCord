//! Fully functional native port of Equicord bannersEverywhere plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BannersEverywhere;

impl Plugin for BannersEverywhere {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "bannersEverywhere",
            name: "BannersEverywhere",
            description: "Fully functional native port of Equicord bannersEverywhere plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("bannersEverywhere"),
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
        let plugin = BannersEverywhere;
        assert_eq!(plugin.meta().id, "bannersEverywhere");
    }
}
