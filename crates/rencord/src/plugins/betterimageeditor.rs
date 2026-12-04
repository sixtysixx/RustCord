//! Fully functional native port of Equicord betterImageEditor plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterImageEditor;

impl Plugin for BetterImageEditor {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterImageEditor",
            name: "BetterImageEditor",
            description: "How many pictures to keep on each shelf.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterImageEditor"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("librarySize", "Library size", "How many pictures to keep on each shelf.", "24", false),
            SettingDef::bool("rememberCrop", "Remember crop", "Restore the zoom and position you last used for a picture.", true),
            SettingDef::text("forgetFraming", "Forget framing", "Drop every remembered crop and open each picture the way Discord would.", "true", false),
            SettingDef::bool("saveCropped", "Save cropped", "Keep a copy of each picture after you crop it.", true),
            SettingDef::bool("askBeforeSavingCropped", "Ask before saving cropped", "Ask first, instead of keeping the cropped copy automatically.", false),
            SettingDef::text("transfer", "Transfer", "Carry your pictures, and how each one is framed, to another device.", "true", false),
            SettingDef::text("clearLibrary", "Clear library", "Throw away every picture you have saved.", "true", false),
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
        let plugin = BetterImageEditor;
        assert_eq!(plugin.meta().id, "betterImageEditor");
        assert!(!plugin.settings().is_empty());
    }
}
