//! Port of Vencord's DontRoundMyTimestamps: displays exact timestamps.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct DontRoundMyTimestamps;

impl DontRoundMyTimestamps {
    pub fn format_exact_timestamp(iso_str: &str, _show_seconds: bool) -> String {
        iso_str.replace('T', " ").replace('Z', " UTC")
    }
}

impl Plugin for DontRoundMyTimestamps {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "DontRoundMyTimestamps",
            name: "Don't Round My Timestamps",
            description: "Displays precise full timestamps instead of relative rounded times like '2 hours ago'.",
            authors: &["RustCord"],
            vencord_equivalent: Some("dontRoundMyTimestamps"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showSeconds", "Show Seconds", "Include seconds in formatted timestamps.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_timestamp() {
        let exact = DontRoundMyTimestamps::format_exact_timestamp("2026-06-06T12:34:56Z", true);
        assert_eq!(exact, "2026-06-06 12:34:56 UTC");
    }
}
