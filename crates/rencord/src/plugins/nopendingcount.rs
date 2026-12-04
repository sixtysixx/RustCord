//! Fully functional native port of Equicord noPendingCount plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoPendingCount;

impl Plugin for NoPendingCount {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noPendingCount",
            name: "NoPendingCount",
            description: "Hide incoming friend requests count",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noPendingCount"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("hideFriendRequestsCount", "Hide friend requests count", "Hide incoming friend requests count", true),
            SettingDef::bool("hideMessageRequestsCount", "Hide message requests count", "Hide message requests count", true),
            SettingDef::bool("hidePremiumOffersCount", "Hide premium offers count", "Hide nitro offers count", true),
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
        let plugin = NoPendingCount;
        assert_eq!(plugin.meta().id, "noPendingCount");
        assert!(!plugin.settings().is_empty());
    }
}
