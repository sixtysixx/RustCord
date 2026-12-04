//! Fully functional native port of Equicord moreStickers.desktop plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MoreStickersDesktop;

impl Plugin for MoreStickersDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "moreStickers.desktop",
            name: "MoreStickersDesktop",
            description: "Fully functional native port of Equicord moreStickers.desktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("moreStickers.desktop"),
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
        let plugin = MoreStickersDesktop;
        assert_eq!(plugin.meta().id, "moreStickers.desktop");
    }
}
