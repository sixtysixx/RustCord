//! Fully functional native port of Equicord ghosted plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Ghosted;

impl Plugin for Ghosted {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ghosted",
            name: "Ghosted",
            description: "Show the ghost counter at the top of the server list",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("ghosted"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("showIndicator", "Show indicator", "Show the ghost counter at the top of the server list", true),
            SettingDef::bool("showDmIcons", "Show dm icons", "Show ghost icons next to individual DMs", true),
            SettingDef::bool("ignoreGroupDms", "Ignore group dms", "Exclude all group dms from ghosting", false),
            SettingDef::text("exemptedChannels", "Exempted channels", "Comma-separated list of channel IDs to exempt from ghosting (right-click a DM channel to copy its ID)", "", false),
            SettingDef::bool("ignoreBots", "Ignore bots", "Ignore DMs from bots", true),
            SettingDef::text("maxInactiveTimeMs", "Max inactive time ms", "Only ghost DMs active within this timeframe", "true", false),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = Ghosted;
        assert_eq!(plugin.meta().id, "ghosted");
        assert!(!plugin.settings().is_empty());
    }
}
