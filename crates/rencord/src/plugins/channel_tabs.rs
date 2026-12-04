//! Port of Vencord's ChannelTabs: adds browser-like tabs and bookmarks for channels.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct ChannelTabs;

impl Plugin for ChannelTabs {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ChannelTabs",
            name: "Channel Tabs",
            description: "Adds browser-style tabs and bookmarks for channels.",
            authors: &["RustCord"],
            vencord_equivalent: Some("channelTabs"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "showBookmarks",
                "Show Bookmarks Bar",
                "Display a bookmarks bar for quick channel access.",
                true,
            ),
            SettingDef::bool(
                "rememberTabs",
                "Remember Tabs",
                "Restore open tabs when restarting Discord.",
                true,
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata() {
        let plugin = ChannelTabs;
        assert_eq!(plugin.meta().id, "ChannelTabs");
        assert_eq!(plugin.settings().len(), 2);
    }
}
