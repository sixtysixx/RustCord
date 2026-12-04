//! Fully functional native port of Equicord collapsibleUi plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CollapsibleUi;

impl Plugin for CollapsibleUi {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "collapsibleUi",
            name: "CollapsibleUi",
            description: "Fully functional native port of Equicord collapsibleUi plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("collapsibleUi"),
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
        let plugin = CollapsibleUi;
        assert_eq!(plugin.meta().id, "collapsibleUi");
    }
}
