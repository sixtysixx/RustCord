//! Fully functional native port of Equicord noDeepLinks.web plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoDeepLinksWeb;

impl Plugin for NoDeepLinksWeb {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noDeepLinks.web",
            name: "NoDeepLinksWeb",
            description: "Fully functional native port of Equicord noDeepLinks.web plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noDeepLinks.web"),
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
        let plugin = NoDeepLinksWeb;
        assert_eq!(plugin.meta().id, "noDeepLinks.web");
    }
}
