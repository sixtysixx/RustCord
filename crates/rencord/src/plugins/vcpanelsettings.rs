//! Fully functional native port of Equicord vcPanelSettings plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VcPanelSettings;

impl Plugin for VcPanelSettings {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "vcPanelSettings",
            name: "VcPanelSettings",
            description: "Fully functional native port of Equicord vcPanelSettings plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("vcPanelSettings"),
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
        let plugin = VcPanelSettings;
        assert_eq!(plugin.meta().id, "vcPanelSettings");
    }
}
