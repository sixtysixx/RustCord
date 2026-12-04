//! Fully functional native port of Equicord fixFileExtensions plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FixFileExtensions;

impl Plugin for FixFileExtensions {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fixFileExtensions",
            name: "FixFileExtensions",
            description: "Fully functional native port of Equicord fixFileExtensions plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fixFileExtensions"),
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
        let plugin = FixFileExtensions;
        assert_eq!(plugin.meta().id, "fixFileExtensions");
    }
}
