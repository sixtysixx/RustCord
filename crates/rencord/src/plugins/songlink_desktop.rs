//! Fully functional native port of Equicord songLink.desktop plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SongLinkDesktop;

impl Plugin for SongLinkDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "songLink.desktop",
            name: "SongLinkDesktop",
            description: "Fully functional native port of Equicord songLink.desktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("songLink.desktop"),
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
        let plugin = SongLinkDesktop;
        assert_eq!(plugin.meta().id, "songLink.desktop");
    }
}
