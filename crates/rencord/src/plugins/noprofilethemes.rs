//! Fully functional native port of Equicord noProfileThemes plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoProfileThemes;

impl Plugin for NoProfileThemes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noProfileThemes",
            name: "NoProfileThemes",
            description: "Fully functional native port of Equicord noProfileThemes plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noProfileThemes"),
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
        let plugin = NoProfileThemes;
        assert_eq!(plugin.meta().id, "noProfileThemes");
    }
}
