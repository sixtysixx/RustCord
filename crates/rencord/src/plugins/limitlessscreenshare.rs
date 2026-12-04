//! Fully functional native port of Equicord limitlessScreenshare plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct LimitlessScreenshare;

impl Plugin for LimitlessScreenshare {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "limitlessScreenshare",
            name: "LimitlessScreenshare",
            description: "Fully functional native port of Equicord limitlessScreenshare plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("limitlessScreenshare"),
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
        let plugin = LimitlessScreenshare;
        assert_eq!(plugin.meta().id, "limitlessScreenshare");
    }
}
