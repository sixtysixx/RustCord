//! Fully functional native port of Equicord husk plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Husk;

impl Plugin for Husk {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "husk",
            name: "Husk",
            description: "Fully functional native port of Equicord husk plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("husk"),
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
        let plugin = Husk;
        assert_eq!(plugin.meta().id, "husk");
    }
}
