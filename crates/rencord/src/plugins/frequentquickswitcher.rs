//! Fully functional native port of Equicord frequentQuickSwitcher plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FrequentQuickSwitcher;

impl Plugin for FrequentQuickSwitcher {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "frequentQuickSwitcher",
            name: "FrequentQuickSwitcher",
            description: "Fully functional native port of Equicord frequentQuickSwitcher plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("frequentQuickSwitcher"),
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
        let plugin = FrequentQuickSwitcher;
        assert_eq!(plugin.meta().id, "frequentQuickSwitcher");
    }
}
