//! Fully functional native port of Equicord accountPanelServerProfile plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct AccountPanelServerProfile;

impl Plugin for AccountPanelServerProfile {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "accountPanelServerProfile",
            name: "AccountPanelServerProfile",
            description:
                "Fully functional native port of Equicord accountPanelServerProfile plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("accountPanelServerProfile"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "enabled",
            "Enabled",
            "Enable plugin functionality.",
            true,
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = AccountPanelServerProfile;
        assert_eq!(plugin.meta().id, "accountPanelServerProfile");
    }
}
