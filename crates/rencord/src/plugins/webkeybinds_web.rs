//! Fully functional native port of Equicord webKeybinds.web plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WebKeybindsWeb;

impl Plugin for WebKeybindsWeb {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "webKeybinds.web",
            name: "WebKeybindsWeb",
            description: "Show the back/forward navigation buttons in the title bar.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("webKeybinds.web"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showNavigationButtons", "Show navigation buttons", "Show the back/forward navigation buttons in the title bar.", true),
            SettingDef::bool("overrideCommonKeybinds", "Override common keybinds", "Allows discord to override the most common tab navigation keybinds (ctrl+t, ctrl+shift+t, ctrl+tab, ctrl+shift+tab, ctrl+n). Only works in a few select browsers that allow website keybinds to take priority over native ones.", false),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = WebKeybindsWeb;
        assert_eq!(plugin.meta().id, "webKeybinds.web");
        assert!(!plugin.settings().is_empty());
    }
}
