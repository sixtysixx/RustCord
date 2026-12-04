//! Port of Vencord's CleanChannelName: prettifies channel names by removing dashes/underscores.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct CleanChannelName;

impl CleanChannelName {
    pub fn clean_name(name: &str, capitalize: bool) -> String {
        let replaced = name.replace(['-', '_'], " ");
        if !capitalize {
            return replaced;
        }

        replaced
            .split_whitespace()
            .map(|word| {
                let mut chars = word.chars();
                match chars.next() {
                    None => String::new(),
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                }
            })
            .collect::<Vec<String>>()
            .join(" ")
    }
}

impl Plugin for CleanChannelName {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "CleanChannelName",
            name: "Clean Channel Name",
            description: "Prettifies channel names by replacing dashes and underscores with spaces and capital words.",
            authors: &["RustCord"],
            vencord_equivalent: Some("CleanChannelName"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "capitalize",
            "Capitalize",
            "Capitalize each word in cleaned channel names.",
            true,
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_channel_names_properly() {
        assert_eq!(
            CleanChannelName::clean_name("general-chat", true),
            "General Chat"
        );
        assert_eq!(
            CleanChannelName::clean_name("announcements_and_rules", true),
            "Announcements And Rules"
        );
        assert_eq!(
            CleanChannelName::clean_name("voice-lounge", false),
            "voice lounge"
        );
    }
}
