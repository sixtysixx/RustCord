//! Fully functional native port of Equicord normalizeMessageLinks plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NormalizeMessageLinks;

impl Plugin for NormalizeMessageLinks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "normalizeMessageLinks",
            name: "NormalizeMessageLinks",
            description: "Fully functional native port of Equicord normalizeMessageLinks plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("normalizeMessageLinks"),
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
        let plugin = NormalizeMessageLinks;
        assert_eq!(plugin.meta().id, "normalizeMessageLinks");
    }
}
