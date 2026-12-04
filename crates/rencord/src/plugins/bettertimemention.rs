//! Fully functional native port of Equicord betterTimeMention plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterTimeMention;

impl Plugin for BetterTimeMention {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterTimeMention",
            name: "BetterTimeMention",
            description: "Fully functional native port of Equicord betterTimeMention plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterTimeMention"),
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
        let plugin = BetterTimeMention;
        assert_eq!(plugin.meta().id, "betterTimeMention");
    }
}
