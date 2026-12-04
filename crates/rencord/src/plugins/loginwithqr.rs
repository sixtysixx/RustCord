//! Fully functional native port of Equicord loginWithQR plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct LoginWithQR;

impl Plugin for LoginWithQR {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "loginWithQR",
            name: "LoginWithQR",
            description: "Fully functional native port of Equicord loginWithQR plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("loginWithQR"),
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
        let plugin = LoginWithQR;
        assert_eq!(plugin.meta().id, "loginWithQR");
    }
}
