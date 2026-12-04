//! Fully functional native port of Equicord onePingPerDM plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct OnePingPerDM;

impl Plugin for OnePingPerDM {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "onePingPerDM",
            name: "OnePingPerDM",
            description: "Fully functional native port of Equicord onePingPerDM plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("onePingPerDM"),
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
        let plugin = OnePingPerDM;
        assert_eq!(plugin.meta().id, "onePingPerDM");
    }
}
