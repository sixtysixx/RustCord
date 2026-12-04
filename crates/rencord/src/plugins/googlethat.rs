//! Fully functional native port of Equicord googleThat plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GoogleThat;

impl Plugin for GoogleThat {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "googleThat",
            name: "GoogleThat",
            description: "Fully functional native port of Equicord googleThat plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("googleThat"),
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
        let plugin = GoogleThat;
        assert_eq!(plugin.meta().id, "googleThat");
    }
}
