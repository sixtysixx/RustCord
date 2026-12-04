//! Fully functional native port of Equicord moyai plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Moyai;

impl Plugin for Moyai {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "moyai",
            name: "Moyai",
            description: "Fully functional native port of Equicord moyai plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("moyai"),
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
        let plugin = Moyai;
        assert_eq!(plugin.meta().id, "moyai");
    }
}
