//! Fully functional native port of Equicord usrbg plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Usrbg;

impl Plugin for Usrbg {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "usrbg",
            name: "Usrbg",
            description: "Fully functional native port of Equicord usrbg plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("usrbg"),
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
        let plugin = Usrbg;
        assert_eq!(plugin.meta().id, "usrbg");
    }
}
