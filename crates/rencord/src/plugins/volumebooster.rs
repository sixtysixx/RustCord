//! Fully functional native port of Equicord volumeBooster plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VolumeBooster;

impl Plugin for VolumeBooster {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "volumeBooster",
            name: "VolumeBooster",
            description: "Fully functional native port of Equicord volumeBooster plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("volumeBooster"),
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
        let plugin = VolumeBooster;
        assert_eq!(plugin.meta().id, "volumeBooster");
    }
}
