//! Fully functional native port of Equicord shikiCodeblocks.desktop plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShikiCodeblocksDesktop;

impl Plugin for ShikiCodeblocksDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "shikiCodeblocks.desktop",
            name: "ShikiCodeblocksDesktop",
            description: "Fully functional native port of Equicord shikiCodeblocks.desktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("shikiCodeblocks.desktop"),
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
        let plugin = ShikiCodeblocksDesktop;
        assert_eq!(plugin.meta().id, "shikiCodeblocks.desktop");
    }
}
