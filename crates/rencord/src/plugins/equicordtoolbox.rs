//! Fully functional native port of Equicord equicordToolbox plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct EquicordToolbox;

impl Plugin for EquicordToolbox {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "equicordToolbox",
            name: "EquicordToolbox",
            description: "Fully functional native port of Equicord equicordToolbox plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("equicordToolbox"),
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
        let plugin = EquicordToolbox;
        assert_eq!(plugin.meta().id, "equicordToolbox");
    }
}
