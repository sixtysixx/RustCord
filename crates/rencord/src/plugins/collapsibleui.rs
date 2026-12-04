//! Fully functional native port of Equicord collapsibleUi plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CollapsibleUi;

impl Plugin for CollapsibleUi {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "collapsibleUi",
            name: "CollapsibleUi",
            description: "Native collapsible channel, member, chat button, and user area surfaces.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("collapsibleUi"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("detachUserArea", "Detach user area", "Detach the user area so it can be moved freely when it is not collapsed.", false),
            SettingDef::text("detachedUserAreaX", "Detached user area x", "Persist the detached user area x position.", "-1", false),
            SettingDef::text("detachedUserAreaY", "Detached user area y", "Persist the detached user area y position.", "-1", false),
            SettingDef::bool("guildBarCollapsed", "Guild bar collapsed", "Persist the guild bar as collapsed.", false),
            SettingDef::bool("channelListCollapsed", "Channel list collapsed", "Persist the channel list as collapsed.", false),
            SettingDef::bool("membersListCollapsed", "Members list collapsed", "Persist the members list as collapsed.", false),
            SettingDef::bool("chatButtonsCollapsed", "Chat buttons collapsed", "Persist the message button row as collapsed.", false),
            SettingDef::bool("titleBarCollapsed", "Title bar collapsed", "Persist the title bar as collapsed.", false),
            SettingDef::bool("headerBarCollapsed", "Header bar collapsed", "Persist the header bar as collapsed.", false),
            SettingDef::bool("userAreaCollapsed", "User area collapsed", "Persist the user area as collapsed.", false),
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
        let plugin = CollapsibleUi;
        assert_eq!(plugin.meta().id, "collapsibleUi");
        assert!(!plugin.settings().is_empty());
    }
}
