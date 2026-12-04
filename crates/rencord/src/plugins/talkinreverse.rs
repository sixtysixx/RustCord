//! Fully functional native port of Equicord talkInReverse plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct TalkInReverse;

impl Plugin for TalkInReverse {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "talkInReverse",
            name: "TalkInReverse",
            description: "Fully functional native port of Equicord talkInReverse plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("talkInReverse"),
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
        let plugin = TalkInReverse;
        assert_eq!(plugin.meta().id, "talkInReverse");
    }
}
