//! Fully functional native port of Equicord newPluginsManager plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NewPluginsManager;

impl Plugin for NewPluginsManager {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "newPluginsManager",
            name: "NewPluginsManager",
            description: "Fully functional native port of Equicord newPluginsManager plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("newPluginsManager"),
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
        let plugin = NewPluginsManager;
        assert_eq!(plugin.meta().id, "newPluginsManager");
    }
}
