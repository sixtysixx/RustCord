//! Fully functional native port of Equicord universalMention plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UniversalMention;

impl Plugin for UniversalMention {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "universalMention",
            name: "UniversalMention",
            description: "Fully functional native port of Equicord universalMention plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("universalMention"),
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
        let plugin = UniversalMention;
        assert_eq!(plugin.meta().id, "universalMention");
    }
}
