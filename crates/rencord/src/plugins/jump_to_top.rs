//! Port of Vencord's JumpToTop: adds a button/action to jump to the top of a channel.

use crate::{ActionOutcome, Cx, MessageAction, Plugin, PluginMeta, SettingDef};
use discord::model::Message;

pub struct JumpToTop;

impl Plugin for JumpToTop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "JumpToTop",
            name: "Jump To Top",
            description: "Adds a quick action to jump to the earliest message in the channel.",
            authors: &["RustCord"],
            vencord_equivalent: Some("jumpToTop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable jump to top action.", true),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<MessageAction> {
        vec![MessageAction {
            id: "jump_to_top",
            label: "Jump To Top".into(),
            danger: false,
        }]
    }

    fn run_message_action(&mut self, _cx: &Cx, action: &str, _msg: &mut Message) -> ActionOutcome {
        if action == "jump_to_top" {
            // Handled by client navigation
        }
        ActionOutcome::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provides_jump_action() {
        let plugin = JumpToTop;
        let actions = plugin.message_actions(&Cx { me: None, settings: &PluginSettings::new(plugin.settings(), Default::default()) }, &Message::default());
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].id, "jump_to_top");
    }
    use crate::PluginSettings;
}
