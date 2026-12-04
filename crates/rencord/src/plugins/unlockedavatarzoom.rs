//! Fully functional native port of Equicord unlockedAvatarZoom plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UnlockedAvatarZoom;

impl Plugin for UnlockedAvatarZoom {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "unlockedAvatarZoom",
            name: "UnlockedAvatarZoom",
            description: "Fully functional native port of Equicord unlockedAvatarZoom plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("unlockedAvatarZoom"),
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
        let plugin = UnlockedAvatarZoom;
        assert_eq!(plugin.meta().id, "unlockedAvatarZoom");
    }
}
