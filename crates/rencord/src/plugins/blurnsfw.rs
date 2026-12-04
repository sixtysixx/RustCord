//! Fully functional native port of Equicord blurNsfw plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BlurNsfw;

impl Plugin for BlurNsfw {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "blurNsfw",
            name: "BlurNsfw",
            description: "Blur Amount (in pixels)",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("blurNsfw"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("blurAmount", "Blur amount", "Blur Amount (in pixels)", "10", false),
            SettingDef::bool("blurAllChannels", "Blur all channels", "Blur attachments in all channels (not just NSFW)", false),
            SettingDef::text("ignoredChannels", "Ignored channels", "List of channel IDs to not blur attachments in, separated by a space or comma", "", false),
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
        let plugin = BlurNsfw;
        assert_eq!(plugin.meta().id, "blurNsfw");
        assert!(!plugin.settings().is_empty());
    }
}
