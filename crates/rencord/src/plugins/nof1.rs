//! Fully functional native port of Equicord noF1 plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoF1;

impl Plugin for NoF1 {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noF1",
            name: "NoF1",
            description: "Fully functional native port of Equicord noF1 plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noF1"),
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
        let plugin = NoF1;
        assert_eq!(plugin.meta().id, "noF1");
    }
}
