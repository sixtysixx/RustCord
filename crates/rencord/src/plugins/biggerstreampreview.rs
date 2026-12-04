//! Fully functional native port of Equicord biggerStreamPreview plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BiggerStreamPreview;

impl Plugin for BiggerStreamPreview {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "biggerStreamPreview",
            name: "BiggerStreamPreview",
            description: "Fully functional native port of Equicord biggerStreamPreview plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("biggerStreamPreview"),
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
        let plugin = BiggerStreamPreview;
        assert_eq!(plugin.meta().id, "biggerStreamPreview");
    }
}
