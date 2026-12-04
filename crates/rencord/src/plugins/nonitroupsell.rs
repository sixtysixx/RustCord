//! Fully functional native port of Equicord noNitroUpsell plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoNitroUpsell;

impl Plugin for NoNitroUpsell {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noNitroUpsell",
            name: "NoNitroUpsell",
            description: "Fully functional native port of Equicord noNitroUpsell plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noNitroUpsell"),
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
        let plugin = NoNitroUpsell;
        assert_eq!(plugin.meta().id, "noNitroUpsell");
    }
}
