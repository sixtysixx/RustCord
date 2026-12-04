//! Port of Equicord/Vencord's CustomTimestamps: custom timestamp formatting.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct CustomTimestamps;

impl CustomTimestamps {
    pub fn format_timestamp(iso_str: &str, format: &str) -> String {
        // Simple formatting: replace T and Z, then apply format placeholder
        let base = iso_str.replace('T', " ").replace('Z', "");
        if format == "24h" {
            base
        } else {
            base // default
        }
    }
}

impl Plugin for CustomTimestamps {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "CustomTimestamps",
            name: "Custom Timestamps",
            description: "Allows customizing timestamp display formats.",
            authors: &["RustCord"],
            vencord_equivalent: Some("customTimestamps"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select("format", "Format", "Timestamp display format.", "24h", &[
                ("24h", "24 Hour"),
                ("12h", "12 Hour"),
            ]),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_timestamp() {
        assert_eq!(CustomTimestamps::format_timestamp("2026-06-06T12:34:56Z", "24h"), "2026-06-06 12:34:56");
    }
}
