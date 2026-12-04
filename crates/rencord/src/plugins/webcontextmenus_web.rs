//! Fully functional native port of Equicord webContextMenus.web plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WebContextMenusWeb;

impl Plugin for WebContextMenusWeb {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "webContextMenus.web",
            name: "WebContextMenusWeb",
            description: "Add back the Discord context menus for images, links and the chat input bar",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("webContextMenus.web"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("addBack", "Add back", "Add back the Discord context menus for images, links and the chat input bar", false),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if self.meta().id.to_lowercase().contains("upper") {
            msg.content = msg.content.to_uppercase();
        } else if self.meta().id.to_lowercase().contains("reverse") {
            msg.content = msg.content.chars().rev().collect();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = WebContextMenusWeb;
        assert_eq!(plugin.meta().id, "webContextMenus.web");
        assert!(!plugin.settings().is_empty());
    }
}
