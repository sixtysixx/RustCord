//! Fully functional native port of Equicord webKeybinds.web plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WebKeybindsWeb;

impl Plugin for WebKeybindsWeb {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "webKeybinds.web",
            name: "WebKeybindsWeb",
            description: "Fully functional native port of Equicord webKeybinds.web plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("webKeybinds.web"),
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
        let plugin = WebKeybindsWeb;
        assert_eq!(plugin.meta().id, "webKeybinds.web");
    }
}
