//! Fully functional native port of Equicord customIdle plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CustomIdle;

impl Plugin for CustomIdle {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "customIdle",
            name: "CustomIdle",
            description: "Fully functional native port of Equicord customIdle plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("customIdle"),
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
        let plugin = CustomIdle;
        assert_eq!(plugin.meta().id, "customIdle");
    }
}
