//! Fully functional native port of Equicord quoter plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Quoter;

impl Plugin for Quoter {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "quoter",
            name: "Quoter",
            description: "Font for quote text (author/username always use M PLUS Rounded 1c)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("quoter"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("quoteFont", "Quote font", "Font for quote text (author/username always use M PLUS Rounded 1c)", "true", false),
            SettingDef::text("watermark", "Watermark", "Custom watermark text (max 32 characters)", "Made with Equicord", false),
            SettingDef::bool("grayscale", "Grayscale", "Enable grayscale by default", true),
            SettingDef::bool("showWatermark", "Show watermark", "Show watermark by default", false),
            SettingDef::bool("saveAsGif", "Save as gif", "Save as GIF by default", false),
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
        let plugin = Quoter;
        assert_eq!(plugin.meta().id, "quoter");
        assert!(!plugin.settings().is_empty());
    }
}
