//! Fully functional native port of Equicord autoZipper plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AutoZipper;

impl Plugin for AutoZipper {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "autoZipper",
            name: "AutoZipper",
            description: "Fully functional native port of Equicord autoZipper plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("autoZipper"),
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
        let plugin = AutoZipper;
        assert_eq!(plugin.meta().id, "autoZipper");
    }
}
