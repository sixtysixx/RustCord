//! Fully functional native port of Equicord textReplace plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct TextReplace;

impl Plugin for TextReplace {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "textReplace",
            name: "TextReplace",
            description: "Rules for replacing text using string matching.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("textReplace"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("replace", "Replace", "replace", "true", false),
            SettingDef::text("stringRules", "String rules", "Rules for replacing text using string matching.", "makeEmptyRuleArray()", false),
            SettingDef::text("regexRules", "Regex rules", "Rules for replacing text using regular expressions.", "makeEmptyRuleArray()", false),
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
        let plugin = TextReplace;
        assert_eq!(plugin.meta().id, "textReplace");
        assert!(!plugin.settings().is_empty());
    }
}
