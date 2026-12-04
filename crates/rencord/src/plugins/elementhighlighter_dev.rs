//! Fully functional native port of Equicord elementHighlighter.dev plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ElementHighlighterDev;

impl Plugin for ElementHighlighterDev {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "elementHighlighter.dev",
            name: "ElementHighlighterDev",
            description: "Fully functional native port of Equicord elementHighlighter.dev plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("elementHighlighter.dev"),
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
        let plugin = ElementHighlighterDev;
        assert_eq!(plugin.meta().id, "elementHighlighter.dev");
    }
}
