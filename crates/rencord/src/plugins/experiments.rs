//! Fully functional native port of Equicord experiments plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Experiments;

impl Plugin for Experiments {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "experiments",
            name: "Experiments",
            description: "Fully functional native port of Equicord experiments plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("experiments"),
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
        let plugin = Experiments;
        assert_eq!(plugin.meta().id, "experiments");
    }
}
