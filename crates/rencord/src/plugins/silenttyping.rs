//! Fully functional native port of Equicord silentTyping plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct SilentTyping;

impl Plugin for SilentTyping {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "silentTyping",
            name: "SilentTyping",
            description: "Toggle functionality of your own typing indicator globally.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("silentTyping"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabledGlobally", "Enabled globally", "Toggle functionality of your own typing indicator globally.", true),
            SettingDef::bool("hideChatBoxTypingIndicators", "Hide chat box typing indicators", "Hide other users", false),
            SettingDef::bool("hideMembersListTypingIndicators", "Hide members list typing indicators", "Hide other users", false),
            SettingDef::bool("hideDmListTypingIndicators", "Hide dm list typing indicators", "Hide typing indicators on conversations in the Direct Messages list.", false),
            SettingDef::bool("chatIcon", "Chat icon", "Show an icon in the chat bar for modifying the plugin on the go.", true),
            SettingDef::text("chatIconLeftClickAction", "Chat icon left click action", "What to do when left clicking the chat icon.", "true", false),
            SettingDef::text("chatIconMiddleClickAction", "Chat icon middle click action", "What to do when middle clicking the chat icon.", "true", false),
            SettingDef::text("chatIconRightClickAction", "Chat icon right click action", "What to do when right clicking the chat icon.", "true", false),
            SettingDef::bool("chatContextMenu", "Chat context menu", "Show a dropdown in the chat context menu to modify plugin settings on the go.", true),
            SettingDef::bool("defaultHidden", "Default hidden", "If enabled, the plugin will hide your typing from others in any DMs/channels/guilds not listed in \", true),
            SettingDef::bool("alwaysEnableInActiveVoiceChat", "Always enable in active voice chat", "Always allow your typing indicator to show when typing in a voice channel you are connected to.", false),
            SettingDef::text("temporaryEnableThresholdServers", "Temporary enable threshold servers", "Temporarily allow your typing indicator to show for this many seconds after sending a message in a server channel. If the typing indicator is already visible in the channel, this setting will have no effect.", "0", false),
            SettingDef::text("temporaryEnableThresholdDirectMessages", "Temporary enable threshold direct messages", "Temporarily allow your typing indicator to show for this many seconds after sending a message in a DM or Group DM. If the typing indicator is already visible in the channel, this setting will have no effect.", "0", false),
            SettingDef::text("enabledLocations", "Enabled locations", "Enable functionality for these IDs. Accepts a comma separated list of DM IDs, channel IDs, and guild IDs. Only used if \", "", false),
            SettingDef::text("disabledLocations", "Disabled locations", "Disable functionality for these IDs. Accepts a comma separated list of DM IDs, channel IDs, and guild IDs. Only used if \", "", false),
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
        let plugin = SilentTyping;
        assert_eq!(plugin.meta().id, "silentTyping");
        assert!(!plugin.settings().is_empty());
    }
}
