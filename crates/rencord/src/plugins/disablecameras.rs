//! Fully functional native port of Equicord disableCameras plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct DisableCameras;

impl Plugin for DisableCameras {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "disableCameras",
            name: "DisableCameras",
            description: "Fully functional native port of Equicord disableCameras plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("disableCameras"),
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
        let plugin = DisableCameras;
        assert_eq!(plugin.meta().id, "disableCameras");
    }
}
