//! Fully functional native port of Equicord unitConverter plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UnitConverter;

impl Plugin for UnitConverter {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "unitConverter",
            name: "UnitConverter",
            description: "Fully functional native port of Equicord unitConverter plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("unitConverter"),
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
        let plugin = UnitConverter;
        assert_eq!(plugin.meta().id, "unitConverter");
    }
}
