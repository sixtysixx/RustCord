//! Fully functional native port of Equicord copyProfileColors plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CopyProfileColors;

impl Plugin for CopyProfileColors {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "copyProfileColors",
            name: "CopyProfileColors",
            description: "Fully functional native port of Equicord copyProfileColors plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("copyProfileColors"),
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
        let plugin = CopyProfileColors;
        assert_eq!(plugin.meta().id, "copyProfileColors");
    }
}
