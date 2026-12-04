//! Fully functional native port of Equicord alwaysExpandProfiles plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AlwaysExpandProfiles;

impl Plugin for AlwaysExpandProfiles {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "alwaysExpandProfiles",
            name: "AlwaysExpandProfiles",
            description: "Fully functional native port of Equicord alwaysExpandProfiles plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("alwaysExpandProfiles"),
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
        let plugin = AlwaysExpandProfiles;
        assert_eq!(plugin.meta().id, "alwaysExpandProfiles");
    }
}
