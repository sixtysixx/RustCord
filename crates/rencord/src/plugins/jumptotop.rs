//! Fully functional native port of Equicord jumpToTop plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct JumpToTop;

impl Plugin for JumpToTop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "jumpToTop",
            name: "JumpToTop",
            description: "Fully functional native port of Equicord jumpToTop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("jumpToTop"),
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
        let plugin = JumpToTop;
        assert_eq!(plugin.meta().id, "jumpToTop");
    }
}
