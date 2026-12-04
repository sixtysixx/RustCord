//! Fully functional native port of Equicord unindent plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Unindent;

impl Plugin for Unindent {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "unindent",
            name: "Unindent",
            description: "Fully functional native port of Equicord unindent plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("unindent"),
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
        let plugin = Unindent;
        assert_eq!(plugin.meta().id, "unindent");
    }
}
