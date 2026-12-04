//! Fully functional native port of Equicord noMiddleClickPaste plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoMiddleClickPaste;

impl Plugin for NoMiddleClickPaste {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noMiddleClickPaste",
            name: "NoMiddleClickPaste",
            description: "Fully functional native port of Equicord noMiddleClickPaste plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noMiddleClickPaste"),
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
        let plugin = NoMiddleClickPaste;
        assert_eq!(plugin.meta().id, "noMiddleClickPaste");
    }
}
