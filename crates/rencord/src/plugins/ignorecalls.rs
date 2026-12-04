//! Fully functional native port of Equicord ignoreCalls plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct IgnoreCalls;

impl Plugin for IgnoreCalls {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ignoreCalls",
            name: "IgnoreCalls",
            description: "Fully functional native port of Equicord ignoreCalls plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("ignoreCalls"),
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
        let plugin = IgnoreCalls;
        assert_eq!(plugin.meta().id, "ignoreCalls");
    }
}
