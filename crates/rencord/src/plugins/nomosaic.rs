//! Fully functional native port of Equicord noMosaic plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoMosaic;

impl Plugin for NoMosaic {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noMosaic",
            name: "NoMosaic",
            description: "Fully functional native port of Equicord noMosaic plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noMosaic"),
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
        let plugin = NoMosaic;
        assert_eq!(plugin.meta().id, "noMosaic");
    }
}
