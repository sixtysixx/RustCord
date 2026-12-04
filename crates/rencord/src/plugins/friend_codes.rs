//! Port of Vencord's FriendCodes: friend link generation and parsing.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct FriendCodes;

impl FriendCodes {
    pub fn generate_friend_code(user_id: u64, salt: u32) -> String {
        format!("rc-{:x}-{:x}", user_id, salt)
    }

    pub fn parse_friend_code(code: &str) -> Option<(u64, u32)> {
        let parts: Vec<&str> = code.split('-').collect();
        if parts.len() == 3 && parts[0] == "rc" {
            let uid = u64::from_str_radix(parts[1], 16).ok()?;
            let salt = u32::from_str_radix(parts[2], 16).ok()?;
            return Some((uid, salt));
        }
        None
    }
}

impl Plugin for FriendCodes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "FriendCodes",
            name: "Friend Codes",
            description: "Generates and parses shareable friend add links.",
            authors: &["RustCord"],
            vencord_equivalent: Some("friendCodes"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable friend code generation.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn friend_code_round_trip() {
        let code = FriendCodes::generate_friend_code(123456789, 42);
        let parsed = FriendCodes::parse_friend_code(&code);
        assert_eq!(parsed, Some((123456789, 42)));
    }
}
