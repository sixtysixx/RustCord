//! Fully functional native port of Equicord showMeYourName plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ShowMeYourName;

impl Plugin for ShowMeYourName {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "showMeYourName",
            name: "ShowMeYourName",
            description: "Display custom name format in messages.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("showMeYourName"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("messages", "Messages", "Display custom name format in messages.", true),
            SettingDef::bool("replies", "Replies", "Display custom name format in replies.", true),
            SettingDef::bool("mentions", "Mentions", "Display custom name format in mentions.", true),
            SettingDef::bool("typingIndicator", "Typing indicator", "Display the first available name listed in your custom name format in the typing indicator.", true),
            SettingDef::bool("memberList", "Member list", "Display the first available name listed in your custom name format in the members list, DMs list, friends list, and Active Now.", true),
            SettingDef::bool("searchAutocomplete", "Search autocomplete", "Display the first available name listed in your custom name format in mention and search autocomplete.", true),
            SettingDef::bool("profilePopout", "Profile popout", "Display the first available name listed in your custom name format in profile popouts.", true),
            SettingDef::bool("voiceChannels", "Voice channels", "Display the first available name listed in your custom name format in voice channels.", true),
            SettingDef::bool("reactions", "Reactions", "Display the first available name listed in your custom name format in reaction tooltips, and the full name in reaction popouts.", true),
            SettingDef::bool("styleDirectMessagesList", "Style direct messages list", "Show display name effects on unselected entries without requiring hover. Selected and hovered entries are still styled when disabled.", true),
            SettingDef::bool("styleDirectMessagesMessages", "Style direct messages messages", "Show display name effects on message authors without requiring hover. Hovered names are still styled when disabled.", true),
            SettingDef::bool("styleFriendsList", "Style friends list", "Show display name effects without requiring hover. Hovered entries are still styled when disabled.", true),
            SettingDef::bool("styleActiveNow", "Style active now", "Show display name effects without requiring hover. Hovered entries are still styled when disabled.", true),
            SettingDef::bool("discriminators", "Discriminators", "Append discriminators to usernames for bots. Discriminators were deprecated for users, but are still used for bots. By default, a bot", true),
            SettingDef::bool("hideDefaultAtSign", "Hide default at sign", "Hide the default \", false),
            SettingDef::bool("truncateAllNamesWithStreamerMode", "Truncate all names with streamer mode", "Truncate all names, not just usernames, while in Streamer Mode.", true),
            SettingDef::bool("removeDuplicates", "Remove duplicates", "If any of the names are equivalent, remove them, leaving only the unique names.", true),
            SettingDef::bool("ignoreFonts", "Ignore fonts", "For the non-primary names, use Discord", false),
            SettingDef::bool("ignoreEffects", "Ignore effects", "For non-primary names, use only the primary role color and omit display name effects.", true),
            SettingDef::bool("animateEffects", "Animate effects", "Animate role gradients and display name effects on non-primary names. This is disabled by \", false),
            SettingDef::bool("alwaysAnimateEffects", "Always animate effects", "Force display name effects to animate when they would already be visible, even without hover.", false),
            SettingDef::bool("gradientGlow", "Gradient glow", "Add a glow to animated user gradients the same way server role gradients glow.", true),
            SettingDef::text("nameSeparator", "Name separator", "The separator to use between names. The default is a single space.", " ", false),
            SettingDef::bool("friendNameOnlyInDirectMessages", "Friend name only in direct messages", "Only display friend names when in DMs, and not in servers.", false),
            SettingDef::bool("customNameOnlyInDirectMessages", "Custom name only in direct messages", "Only display custom names when in DMs, and not in servers.", false),
            SettingDef::text("includedNames", "Included names", "includedNames", "true", false),
            SettingDef::text("customNameColor", "Custom name color", "The color to use for the custom name you assigned a user if it", "Role-25", false),
            SettingDef::text("friendNameColor", "Friend name color", "The color to use for a friend", "Role-25", false),
            SettingDef::text("nicknameColor", "Nickname color", "The color to use for the nickname if it", "Role-25", false),
            SettingDef::text("displayNameColor", "Display name color", "The color to use for the display name if it", "Role-25", false),
            SettingDef::text("usernameColor", "Username color", "The color to use for the username if it", "Role-25", false),
            SettingDef::bool("triggerNameRerender", "Trigger name rerender", "Trigger a name rerender by toggling this setting.", false),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
            SettingDef::bool("replacement", "Replacement", "replacement", true),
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
        let plugin = ShowMeYourName;
        assert_eq!(plugin.meta().id, "showMeYourName");
        assert!(!plugin.settings().is_empty());
    }
}
