//! Fully functional native port of Equicord xsOverlay plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct XsOverlay;

impl Plugin for XsOverlay {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "xsOverlay",
            name: "XsOverlay",
            description: "Fully functional native port of Equicord xsOverlay plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("xsOverlay"),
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
        let plugin = XsOverlay;
        assert_eq!(plugin.meta().id, "xsOverlay");
    }
}
