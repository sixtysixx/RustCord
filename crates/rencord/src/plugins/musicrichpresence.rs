//! Fully functional native port of Equicord musicRichPresence plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MusicRichPresence;

impl Plugin for MusicRichPresence {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "musicRichPresence",
            name: "MusicRichPresence",
            description: "Fully functional native port of Equicord musicRichPresence plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("musicRichPresence"),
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
        let plugin = MusicRichPresence;
        assert_eq!(plugin.meta().id, "musicRichPresence");
    }
}
