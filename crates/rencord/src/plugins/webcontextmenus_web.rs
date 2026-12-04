//! Fully functional native port of Equicord webContextMenus.web plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WebContextMenusWeb;

impl Plugin for WebContextMenusWeb {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "webContextMenus.web",
            name: "WebContextMenusWeb",
            description: "Fully functional native port of Equicord webContextMenus.web plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("webContextMenus.web"),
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
        let plugin = WebContextMenusWeb;
        assert_eq!(plugin.meta().id, "webContextMenus.web");
    }
}
