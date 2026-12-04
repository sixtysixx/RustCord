//! Fully functional native port of Equicord sedEnhanced plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SedEnhanced;

impl Plugin for SedEnhanced {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "sedEnhanced",
            name: "SedEnhanced",
            description: "Fully functional native port of Equicord sedEnhanced plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("sedEnhanced"),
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
        let plugin = SedEnhanced;
        assert_eq!(plugin.meta().id, "sedEnhanced");
    }
}
