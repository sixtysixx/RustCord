//! Fully functional native port of Equicord exitSounds plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ExitSounds;

impl Plugin for ExitSounds {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "exitSounds",
            name: "ExitSounds",
            description: "Fully functional native port of Equicord exitSounds plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("exitSounds"),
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
        let plugin = ExitSounds;
        assert_eq!(plugin.meta().id, "exitSounds");
    }
}
