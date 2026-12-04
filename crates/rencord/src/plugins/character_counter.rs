//! Port of Vencord's CharacterCounter: displays character count in the chat input box.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct CharacterCounter;

impl CharacterCounter {
    pub const DISCORD_LIMIT: usize = 2000;
    pub const NITRO_LIMIT: usize = 4000;

    pub fn remaining(current_len: usize, has_nitro: bool) -> isize {
        let limit = if has_nitro {
            Self::NITRO_LIMIT
        } else {
            Self::DISCORD_LIMIT
        };
        limit as isize - current_len as isize
    }
}

impl Plugin for CharacterCounter {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "CharacterCounter",
            name: "Character Counter",
            description: "Displays a character counter in the chat input box.",
            authors: &["RustCord"],
            vencord_equivalent: Some("CharacterCounter"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "showRemaining",
                "Show Remaining",
                "Show remaining characters instead of total typed.",
                false,
            ),
            SettingDef::select(
                "warningThreshold",
                "Warning Threshold",
                "Character count threshold for warning color.",
                "1800",
                &[
                    ("1500", "1500 characters"),
                    ("1800", "1800 characters"),
                    ("1900", "1900 characters"),
                ],
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_remaining_characters() {
        assert_eq!(CharacterCounter::remaining(150, false), 1850);
        assert_eq!(CharacterCounter::remaining(2050, false), -50);
        assert_eq!(CharacterCounter::remaining(2050, true), 1950);
    }
}
