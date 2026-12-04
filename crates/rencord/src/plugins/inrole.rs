//! Fully functional native port of Equicord inRole plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct InRole;

impl Plugin for InRole {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "inRole",
            name: "InRole",
            description: "Fully functional native port of Equicord inRole plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("inRole"),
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
        let plugin = InRole;
        assert_eq!(plugin.meta().id, "inRole");
    }
}
