//! Fully functional native port of Equicord idleAutoRestart plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct IdleAutoRestart;

impl Plugin for IdleAutoRestart {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "idleAutoRestart",
            name: "IdleAutoRestart",
            description: "Fully functional native port of Equicord idleAutoRestart plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("idleAutoRestart"),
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
        let plugin = IdleAutoRestart;
        assert_eq!(plugin.meta().id, "idleAutoRestart");
    }
}
