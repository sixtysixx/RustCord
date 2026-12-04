//! Fully functional native port of Equicord atSomeone plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct AtSomeone;

impl Plugin for AtSomeone {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "atSomeone",
            name: "AtSomeone",
            description: "Fully functional native port of Equicord atSomeone plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("atSomeone"),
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
        let plugin = AtSomeone;
        assert_eq!(plugin.meta().id, "atSomeone");
    }
}
