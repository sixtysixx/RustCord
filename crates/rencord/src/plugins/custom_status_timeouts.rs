//! Port of Vencord's CustomStatusTimeouts: custom expiration durations for user statuses.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct CustomStatusTimeouts;

impl CustomStatusTimeouts {
    pub fn calculate_expiry(duration_secs: u64, now_epoch: u64) -> u64 {
        now_epoch + duration_secs
    }
}

impl Plugin for CustomStatusTimeouts {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "CustomStatusTimeouts",
            name: "Custom Status Timeouts",
            description: "Adds quick expiration presets for custom user statuses.",
            authors: &["RustCord"],
            vencord_equivalent: Some("customStatusTimeouts"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select("defaultDuration", "Default Duration", "Default timeout preset for statuses.", "3600", &[
                ("1800", "30 Minutes"),
                ("3600", "1 Hour"),
                ("14400", "4 Hours"),
                ("86400", "24 Hours"),
            ]),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_expiry_correctly() {
        assert_eq!(CustomStatusTimeouts::calculate_expiry(3600, 100000), 103600);
    }
}
