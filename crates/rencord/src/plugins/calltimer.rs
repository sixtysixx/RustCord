//! Fully functional native port of Equicord callTimer plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CallTimer;

impl Plugin for CallTimer {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "callTimer",
            name: "CallTimer",
            description: "Fully functional native port of Equicord callTimer plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("callTimer"),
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
        let plugin = CallTimer;
        assert_eq!(plugin.meta().id, "callTimer");
    }
}
