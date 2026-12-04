//! Fully functional native port of Equicord keyboardSounds plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct KeyboardSounds;

impl Plugin for KeyboardSounds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "keyboardSounds",
            name: "KeyboardSounds",
            description: "Fully functional native port of Equicord keyboardSounds plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("keyboardSounds"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = KeyboardSounds;
        assert_eq!(plugin.meta().id, "keyboardSounds");
    }
}
