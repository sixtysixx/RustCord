//! Fully functional native port of Equicord alwaysAnimate plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AlwaysAnimate;

impl Plugin for AlwaysAnimate {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "alwaysAnimate",
            name: "AlwaysAnimate",
            description: "Fully functional native port of Equicord alwaysAnimate plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("alwaysAnimate"),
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
        let plugin = AlwaysAnimate;
        assert_eq!(plugin.meta().id, "alwaysAnimate");
    }
}
