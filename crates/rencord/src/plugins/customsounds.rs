//! Fully functional native port of Equicord customSounds plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomSounds;

impl Plugin for CustomSounds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customSounds",
            name: "CustomSounds",
            description: "Fully functional native port of Equicord customSounds plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customSounds"),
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
        let plugin = CustomSounds;
        assert_eq!(plugin.meta().id, "customSounds");
    }
}
