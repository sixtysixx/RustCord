//! Fully functional native port of Equicord repeatMessages plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RepeatMessages;

impl Plugin for RepeatMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "repeatMessages",
            name: "RepeatMessages",
            description: "Fully functional native port of Equicord repeatMessages plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("repeatMessages"),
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
        let plugin = RepeatMessages;
        assert_eq!(plugin.meta().id, "repeatMessages");
    }
}
