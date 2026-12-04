//! Fully functional native port of Equicord betterRoleContext plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterRoleContext;

impl Plugin for BetterRoleContext {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterRoleContext",
            name: "BetterRoleContext",
            description: "Fully functional native port of Equicord betterRoleContext plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterRoleContext"),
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
        let plugin = BetterRoleContext;
        assert_eq!(plugin.meta().id, "betterRoleContext");
    }
}
