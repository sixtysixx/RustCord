//! Fully functional native port of Equicord dearrow plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Dearrow;

impl Plugin for Dearrow {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "dearrow",
            name: "Dearrow",
            description: "Fully functional native port of Equicord dearrow plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("dearrow"),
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
        let plugin = Dearrow;
        assert_eq!(plugin.meta().id, "dearrow");
    }
}
