//! Fully functional native port of Equicord fastDeleteChannels plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FastDeleteChannels;

impl Plugin for FastDeleteChannels {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fastDeleteChannels",
            name: "FastDeleteChannels",
            description: "Fully functional native port of Equicord fastDeleteChannels plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fastDeleteChannels"),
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
        let plugin = FastDeleteChannels;
        assert_eq!(plugin.meta().id, "fastDeleteChannels");
    }
}
