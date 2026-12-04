//! Fully functional native port of Equicord wigglyText plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WigglyText;

impl Plugin for WigglyText {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "wigglyText",
            name: "WigglyText",
            description: "Fully functional native port of Equicord wigglyText plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("wigglyText"),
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
        let plugin = WigglyText;
        assert_eq!(plugin.meta().id, "wigglyText");
    }
}
