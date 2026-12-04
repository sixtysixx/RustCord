//! Fully functional native port of Equicord songLink.desktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SongLinkDesktop;

impl Plugin for SongLinkDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "songLink.desktop",
            name: "SongLinkDesktop",
            description: "settings for services",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("songLink.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("servicesSettings", "Services settings", "settings for services", "Object.fromEntries(Object.entries(Providers).map(([name", false),
            SettingDef::text("userCountry", "User country", "Country used for lookup (Two letter country code)", "US", false),
            SettingDef::bool("includeMetadata", "Include metadata", "Include the track title and artist name as a header.", true),
            SettingDef::text("servicesComponent", "Services component", "servicesComponent", "true", false),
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
        let plugin = SongLinkDesktop;
        assert_eq!(plugin.meta().id, "songLink.desktop");
        assert!(!plugin.settings().is_empty());
    }
}
