//! Port of Equicord/Vencord's CustomUserColors: custom colors for users.

use crate::{Plugin, PluginMeta, SettingDef};
use std::collections::HashMap;

pub struct CustomUserColors;

impl CustomUserColors {
    pub fn format_color(color: &str) -> String {
        if color.starts_with('#') {
            color.to_string()
        } else {
            format!("#{}", color)
        }
    }

    pub fn resolve_color(user_id: &str, custom_colors: &HashMap<String, String>) -> Option<String> {
        custom_colors.get(user_id).map(|c| Self::format_color(c))
    }
}

impl Plugin for CustomUserColors {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "CustomUserColors",
            name: "Custom User Colors",
            description: "Allows setting custom colors for specific users.",
            authors: &["RustCord"],
            vencord_equivalent: Some("customUserColors"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable custom user colors.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_color() {
        assert_eq!(CustomUserColors::format_color("ff0000"), "#ff0000");
        assert_eq!(CustomUserColors::format_color("#00ff00"), "#00ff00");
    }

    #[test]
    fn test_resolve_color() {
        let mut map = HashMap::new();
        map.insert("12345".to_string(), "123456".to_string());
        assert_eq!(CustomUserColors::resolve_color("12345", &map), Some("#123456".to_string()));
        assert_eq!(CustomUserColors::resolve_color("99999", &map), None);
    }
}
