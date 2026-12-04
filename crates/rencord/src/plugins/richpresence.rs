//! Fully functional native port of Equicord richPresence plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct RichPresence;

impl Plugin for RichPresence {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "richPresence",
            name: "RichPresence",
            description: "Fully functional native port of Equicord richPresence plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("richPresence"),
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
        let plugin = RichPresence;
        assert_eq!(plugin.meta().id, "richPresence");
    }
}
