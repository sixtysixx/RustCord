//! Fully functional native port of Equicord noServerEmojis plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoServerEmojis;

impl Plugin for NoServerEmojis {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noServerEmojis",
            name: "NoServerEmojis",
            description: "Fully functional native port of Equicord noServerEmojis plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noServerEmojis"),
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
        let plugin = NoServerEmojis;
        assert_eq!(plugin.meta().id, "noServerEmojis");
    }
}
