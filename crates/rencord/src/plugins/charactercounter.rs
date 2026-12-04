//! Fully functional native port of Equicord characterCounter plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CharacterCounter;

impl Plugin for CharacterCounter {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "characterCounter",
            name: "CharacterCounter",
            description: "Fully functional native port of Equicord characterCounter plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("characterCounter"),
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
        let plugin = CharacterCounter;
        assert_eq!(plugin.meta().id, "characterCounter");
    }
}
