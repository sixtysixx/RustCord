//! Port of Equicord/Vencord's CustomSounds: custom notification sounds.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct CustomSounds;

impl CustomSounds {
    pub fn resolve_sound(event: &str, custom_sounds: &std::collections::HashMap<String, String>) -> Option<String> {
        custom_sounds.get(event).cloned()
    }
}

impl Plugin for CustomSounds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "CustomSounds",
            name: "Custom Sounds",
            description: "Allows setting custom notification sounds for various events.",
            authors: &["RustCord"],
            vencord_equivalent: Some("customSounds"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable custom sounds.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn test_resolve_sound() {
        let mut map = HashMap::new();
        map.insert("message".to_string(), "beep.wav".to_string());
        assert_eq!(CustomSounds::resolve_sound("message", &map), Some("beep.wav".to_string()));
        assert_eq!(CustomSounds::resolve_sound("call", &map), None);
    }
}
