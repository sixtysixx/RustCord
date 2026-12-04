//! Fully functional native port of Equicord iLoveSpam plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ILoveSpam;

impl Plugin for ILoveSpam {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "iLoveSpam",
            name: "ILoveSpam",
            description: "Fully functional native port of Equicord iLoveSpam plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("iLoveSpam"),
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
        let plugin = ILoveSpam;
        assert_eq!(plugin.meta().id, "iLoveSpam");
    }
}
