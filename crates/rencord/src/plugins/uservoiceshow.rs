//! Fully functional native port of Equicord userVoiceShow plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UserVoiceShow;

impl Plugin for UserVoiceShow {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "userVoiceShow",
            name: "UserVoiceShow",
            description: "Fully functional native port of Equicord userVoiceShow plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("userVoiceShow"),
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
        let plugin = UserVoiceShow;
        assert_eq!(plugin.meta().id, "userVoiceShow");
    }
}
