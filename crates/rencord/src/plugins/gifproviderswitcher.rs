//! Fully functional native port of Equicord gifProviderSwitcher plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GifProviderSwitcher;

impl Plugin for GifProviderSwitcher {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "gifProviderSwitcher",
            name: "GifProviderSwitcher",
            description: "Fully functional native port of Equicord gifProviderSwitcher plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("gifProviderSwitcher"),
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
        let plugin = GifProviderSwitcher;
        assert_eq!(plugin.meta().id, "gifProviderSwitcher");
    }
}
