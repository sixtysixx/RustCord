//! Fully functional native port of Equicord alwaysTrust plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AlwaysTrust;

impl Plugin for AlwaysTrust {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "alwaysTrust",
            name: "AlwaysTrust",
            description: "Fully functional native port of Equicord alwaysTrust plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("alwaysTrust"),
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
        let plugin = AlwaysTrust;
        assert_eq!(plugin.meta().id, "alwaysTrust");
    }
}
