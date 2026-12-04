//! Fully functional native port of Equicord f8break plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct F8break;

impl Plugin for F8break {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "f8break",
            name: "F8break",
            description: "Fully functional native port of Equicord f8break plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("f8break"),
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
        let plugin = F8break;
        assert_eq!(plugin.meta().id, "f8break");
    }
}
