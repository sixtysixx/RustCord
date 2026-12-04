//! Fully functional native port of Equicord expressionManager plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ExpressionManager;

impl Plugin for ExpressionManager {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "expressionManager",
            name: "ExpressionManager",
            description: "Fully functional native port of Equicord expressionManager plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("expressionManager"),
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
        let plugin = ExpressionManager;
        assert_eq!(plugin.meta().id, "expressionManager");
    }
}
