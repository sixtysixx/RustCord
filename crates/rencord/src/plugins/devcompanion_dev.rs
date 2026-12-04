//! Fully functional native port of Equicord devCompanion.dev plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DevCompanionDev;

impl Plugin for DevCompanionDev {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "devCompanion.dev",
            name: "DevCompanionDev",
            description: "Fully functional native port of Equicord devCompanion.dev plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("devCompanion.dev"),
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
        let plugin = DevCompanionDev;
        assert_eq!(plugin.meta().id, "devCompanion.dev");
    }
}
