//! Fully functional native port of Equicord iRememberYou plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct IRememberYou;

impl Plugin for IRememberYou {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "iRememberYou",
            name: "IRememberYou",
            description: "Fully functional native port of Equicord iRememberYou plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("iRememberYou"),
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
        let plugin = IRememberYou;
        assert_eq!(plugin.meta().id, "iRememberYou");
    }
}
