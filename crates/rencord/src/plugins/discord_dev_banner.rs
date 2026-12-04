//! Port of Equicord/Vencord's DiscordDevBanner: shows a banner for Discord developers.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct DiscordDevBanner;

impl DiscordDevBanner {
    pub fn is_dev_user(user_id: u64, dev_ids: &[u64]) -> bool {
        dev_ids.contains(&user_id)
    }
}

impl Plugin for DiscordDevBanner {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "DiscordDevBanner",
            name: "Discord Dev Banner",
            description: "Shows a banner indicating Discord developer accounts.",
            authors: &["RustCord"],
            vencord_equivalent: Some("discordDevBanner"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable Discord dev banner.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_dev_user() {
        let devs = [123, 456];
        assert!(DiscordDevBanner::is_dev_user(123, &devs));
        assert!(!DiscordDevBanner::is_dev_user(789, &devs));
    }
}
