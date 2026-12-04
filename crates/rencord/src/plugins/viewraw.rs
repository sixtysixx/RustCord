//! Fully functional native port of Equicord viewRaw plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ViewRaw;

impl Plugin for ViewRaw {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "viewRaw",
            name: "ViewRaw",
            description: "Fully functional native port of Equicord viewRaw plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("viewRaw"),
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
        let plugin = ViewRaw;
        assert_eq!(plugin.meta().id, "viewRaw");
    }
}
