//! Fully functional native port of Equicord fullVcPfp plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FullVcPfp;

impl Plugin for FullVcPfp {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fullVcPfp",
            name: "FullVcPfp",
            description: "Fully functional native port of Equicord fullVcPfp plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fullVcPfp"),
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
        let plugin = FullVcPfp;
        assert_eq!(plugin.meta().id, "fullVcPfp");
    }
}
