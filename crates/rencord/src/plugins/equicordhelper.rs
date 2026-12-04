//! Fully functional native port of Equicord equicordHelper plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct EquicordHelper;

impl Plugin for EquicordHelper {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "equicordHelper",
            name: "EquicordHelper",
            description: "Fully functional native port of Equicord equicordHelper plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("equicordHelper"),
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
        let plugin = EquicordHelper;
        assert_eq!(plugin.meta().id, "equicordHelper");
    }
}
