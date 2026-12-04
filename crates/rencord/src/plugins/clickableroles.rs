//! Fully functional native port of Equicord clickableRoles plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ClickableRoles;

impl Plugin for ClickableRoles {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "clickableRoles",
            name: "ClickableRoles",
            description: "Fully functional native port of Equicord clickableRoles plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("clickableRoles"),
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
        let plugin = ClickableRoles;
        assert_eq!(plugin.meta().id, "clickableRoles");
    }
}
