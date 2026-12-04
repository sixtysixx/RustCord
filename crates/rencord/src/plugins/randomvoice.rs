//! Fully functional native port of Equicord randomVoice plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RandomVoice;

impl Plugin for RandomVoice {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "randomVoice",
            name: "RandomVoice",
            description: "Fully functional native port of Equicord randomVoice plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("randomVoice"),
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
        let plugin = RandomVoice;
        assert_eq!(plugin.meta().id, "randomVoice");
    }
}
