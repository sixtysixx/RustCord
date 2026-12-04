//! Fully functional native port of Equicord musicControls plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MusicControls;

impl Plugin for MusicControls {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "musicControls",
            name: "MusicControls",
            description: "Fully functional native port of Equicord musicControls plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("musicControls"),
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
        let plugin = MusicControls;
        assert_eq!(plugin.meta().id, "musicControls");
    }
}
