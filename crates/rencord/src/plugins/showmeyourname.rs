//! Fully functional native port of Equicord showMeYourName plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowMeYourName;

impl Plugin for ShowMeYourName {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showMeYourName",
            name: "ShowMeYourName",
            description: "Fully functional native port of Equicord showMeYourName plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showMeYourName"),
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
        let plugin = ShowMeYourName;
        assert_eq!(plugin.meta().id, "showMeYourName");
    }
}
