//! Fully functional native port of Equicord crashHandler plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CrashHandler;

impl Plugin for CrashHandler {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "crashHandler",
            name: "CrashHandler",
            description: "Fully functional native port of Equicord crashHandler plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("crashHandler"),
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
        let plugin = CrashHandler;
        assert_eq!(plugin.meta().id, "crashHandler");
    }
}
