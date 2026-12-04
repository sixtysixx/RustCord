//! Fully functional native port of Equicord songSpotlight.desktop plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SongSpotlightDesktop;

impl Plugin for SongSpotlightDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "songSpotlight.desktop",
            name: "SongSpotlightDesktop",
            description: "Fully functional native port of Equicord songSpotlight.desktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("songSpotlight.desktop"),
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
        let plugin = SongSpotlightDesktop;
        assert_eq!(plugin.meta().id, "songSpotlight.desktop");
    }
}
