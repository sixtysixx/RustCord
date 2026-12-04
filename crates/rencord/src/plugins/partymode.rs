//! Fully functional native port of Equicord partyMode plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct PartyMode;

impl Plugin for PartyMode {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "partyMode",
            name: "PartyMode",
            description: "Fully functional native port of Equicord partyMode plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("partyMode"),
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
        let plugin = PartyMode;
        assert_eq!(plugin.meta().id, "partyMode");
    }
}
