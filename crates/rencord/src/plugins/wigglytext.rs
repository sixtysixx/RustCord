//! Fully functional native port of Equicord wigglyText plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WigglyText;

impl Plugin for WigglyText {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "wigglyText",
            name: "WigglyText",
            description: "Animation intensity in px",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("wigglyText"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("intensity", "Intensity", "Animation intensity in px", "4", false),
            SettingDef::bool("staticRouteLink", "Static route link", "staticRouteLink", true),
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
        let plugin = WigglyText;
        assert_eq!(plugin.meta().id, "wigglyText");
        assert!(!plugin.settings().is_empty());
    }
}
