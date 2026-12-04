//! Port of Vencord's ShowTimeoutDuration: displays remaining timeout duration on restricted users.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct ShowTimeoutDuration;

impl ShowTimeoutDuration {
    pub fn format_timeout_remaining(until_epoch_secs: u64, current_epoch_secs: u64) -> Option<String> {
        if until_epoch_secs <= current_epoch_secs {
            return None;
        }
        let diff = until_epoch_secs - current_epoch_secs;
        let hours = diff / 3600;
        let minutes = (diff % 3600) / 60;
        if hours > 0 {
            Some(format!("{}h {}m remaining", hours, minutes))
        } else {
            Some(format!("{}m remaining", minutes))
        }
    }
}

impl Plugin for ShowTimeoutDuration {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ShowTimeoutDuration",
            name: "Show Timeout Duration",
            description: "Displays precise remaining timeout duration next to muted or timed-out server members.",
            authors: &["RustCord"],
            vencord_equivalent: Some("showTimeoutDuration"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable timeout countdown display.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_timeout() {
        let remaining = ShowTimeoutDuration::format_timeout_remaining(10000, 3640);
        assert_eq!(remaining, Some("1h 46m remaining".into()));
    }
}
