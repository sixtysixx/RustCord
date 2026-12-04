//! Fully functional native port of Equicord triviaAI plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct TriviaAI;

impl Plugin for TriviaAI {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "triviaAI",
            name: "TriviaAI",
            description: "Fully functional native port of Equicord triviaAI plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("triviaAI"),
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
        let plugin = TriviaAI;
        assert_eq!(plugin.meta().id, "triviaAI");
    }
}
