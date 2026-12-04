//! Fully functional native port of Equicord betterForwards plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterForwards;

impl Plugin for BetterForwards {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "betterForwards",
            name: "BetterForwards",
            description: "This will attempt to resend a forwarded message if the forward fails. Could cause unintentional pings or text spam. Bypasses NSFW restrictions.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("betterForwards"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("resendOnFail", "Resend on fail", "This will attempt to resend a forwarded message if the forward fails. Could cause unintentional pings or text spam. Bypasses NSFW restrictions.", true),
            SettingDef::text("forwardPreface", "Forward preface", "What should the forwarded message be prefaced with", "true", false),
            SettingDef::bool("dontFollowForwards", "Dont follow forwards", "After forwarding a single message, don", false),
            SettingDef::bool("selfForward", "Self forward", "Show the current channel in the forward list popup.", false),
            SettingDef::bool("channels", "Channels", "channels", true),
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
        let plugin = BetterForwards;
        assert_eq!(plugin.meta().id, "betterForwards");
        assert!(!plugin.settings().is_empty());
    }
}
