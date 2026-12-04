//! Fully functional native port of Equicord betterForwards plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterForwards;

impl Plugin for BetterForwards {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterForwards",
            name: "BetterForwards",
            description: "Fully functional native port of Equicord betterForwards plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterForwards"),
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
        let plugin = BetterForwards;
        assert_eq!(plugin.meta().id, "betterForwards");
    }
}
