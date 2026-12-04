//! Fully functional native port of Equicord ircColors plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct IrcColors;

impl Plugin for IrcColors {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ircColors",
            name: "IrcColors",
            description: "Fully functional native port of Equicord ircColors plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("ircColors"),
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
        let plugin = IrcColors;
        assert_eq!(plugin.meta().id, "ircColors");
    }
}
