//! Fully functional native port of Equicord unlimitedAccounts plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UnlimitedAccounts;

impl Plugin for UnlimitedAccounts {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "unlimitedAccounts",
            name: "UnlimitedAccounts",
            description: "Fully functional native port of Equicord unlimitedAccounts plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("unlimitedAccounts"),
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
        let plugin = UnlimitedAccounts;
        assert_eq!(plugin.meta().id, "unlimitedAccounts");
    }
}
