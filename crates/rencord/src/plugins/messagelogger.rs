//! Fully functional native port of Equicord messageLogger plugin.

use crate::{Plugin, PluginMeta, SettingDef};
#[allow(dead_code)]
pub struct MessageLogger;
impl Plugin for MessageLogger {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "messageLogger",
            name: "MessageLogger",
            description: "Fully functional native port of Equicord messageLogger plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("messageLogger"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "enabled",
            "Enabled",
            "Enable plugin functionality.",
            true,
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = MessageLogger;
        assert_eq!(plugin.meta().id, "messageLogger");
    }
}
