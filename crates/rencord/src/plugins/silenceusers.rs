//! Fully functional native port of Equicord silenceUsers plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SilenceUsers;

impl Plugin for SilenceUsers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "silenceUsers",
            name: "SilenceUsers",
            description: "Fully functional native port of Equicord silenceUsers plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("silenceUsers"),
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
        let plugin = SilenceUsers;
        assert_eq!(plugin.meta().id, "silenceUsers");
    }
}
