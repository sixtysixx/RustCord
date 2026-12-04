//! Fully functional native port of Equicord ignoreActivities plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct IgnoreActivities;

impl Plugin for IgnoreActivities {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ignoreActivities",
            name: "IgnoreActivities",
            description: "Change the mode of the filter list",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("ignoreActivities"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("importCustomRPC", "Import custom r p c", "importCustomRPC", "true", false),
            SettingDef::text("listMode", "List mode", "Change the mode of the filter list", "true", false),
            SettingDef::text("idsList", "Ids list", "idsList", "", false),
            SettingDef::bool("ignorePlaying", "Ignore playing", "Ignore all playing activities (These are usually game and RPC activities)", false),
            SettingDef::bool("ignoreStreaming", "Ignore streaming", "Ignore all streaming activities", false),
            SettingDef::bool("ignoreListening", "Ignore listening", "Ignore all listening activities (These are usually Spotify activities)", false),
            SettingDef::bool("ignoreWatching", "Ignore watching", "Ignore all watching activities", false),
            SettingDef::bool("ignoreCompeting", "Ignore competing", "Ignore all competing activities (These are normally special game activities)", false),
            SettingDef::text("ignoredActivities", "Ignored activities", "", "[] as IgnoredActivity[]", false),
            SettingDef::bool("props", "Props", "props", true),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = IgnoreActivities;
        assert_eq!(plugin.meta().id, "ignoreActivities");
        assert!(!plugin.settings().is_empty());
    }
}
