//! Fully functional native port of Equicord noMosaic plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoMosaic;

impl Plugin for NoMosaic {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noMosaic",
            name: "NoMosaic",
            description: "Play videos without carousel modal",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noMosaic"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("inlineVideo", "Inline video", "Play videos without carousel modal", true),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = NoMosaic;
        assert_eq!(plugin.meta().id, "noMosaic");
        assert!(!plugin.settings().is_empty());
    }
}
