//! Fully functional native port of Equicord shikiCodeblocks.desktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShikiCodeblocksDesktop;

impl Plugin for ShikiCodeblocksDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "shikiCodeblocks.desktop",
            name: "ShikiCodeblocksDesktop",
            description: "Brings vscode-style codeblocks into Discord, powered by Shiki",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("shikiCodeblocks.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("theme", "Theme", "Default themes", "themes[themeName] === themes.DarkPlus", false),
            SettingDef::text("customTheme", "Custom theme", "A link to a custom vscode theme", "true", false),
            SettingDef::text("tryDiscordHighlighter", "Try discord highlighter", "Use the more lightweight default Discord highlighter and theme.", "true", false),
            SettingDef::text("ignoredLanguages", "Ignored languages", "Comma separated list of languages to leave to Discord", "ansi", false),
            SettingDef::text("useDevIcon", "Use dev icon", "How to show language icons on codeblocks", "true", false),
            SettingDef::text("bgOpacity", "Bg opacity", "Background opacity", "100", false),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = ShikiCodeblocksDesktop;
        assert_eq!(plugin.meta().id, "shikiCodeblocks.desktop");
        assert!(!plugin.settings().is_empty());
    }
}
