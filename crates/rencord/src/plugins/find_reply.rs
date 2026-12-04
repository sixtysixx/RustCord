//! Port of Vencord's FindReply: jumps to the earliest reply to a message in a channel.

use crate::{ActionOutcome, Cx, MessageAction, Plugin, PluginMeta, SettingDef};
use discord::model::Message;

pub struct FindReply;

impl FindReply {
    pub fn find_earliest_reply(messages: &[Message], target_id: u64) -> Option<usize> {
        messages.iter().position(|m| {
            m.referenced_message
                .as_ref()
                .map(|r| r.id.0 == target_id)
                .unwrap_or(false)
        })
    }
}

impl Plugin for FindReply {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "FindReply",
            name: "Find Reply",
            description: "Jumps to the earliest reply to a message in a channel.",
            authors: &["RustCord"],
            vencord_equivalent: Some("findReply"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable find reply action.", true),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<MessageAction> {
        vec![MessageAction {
            id: "find_reply",
            label: "Find Earliest Reply".into(),
            danger: false,
        }]
    }

    fn run_message_action(&mut self, _cx: &Cx, action: &str, _msg: &mut Message) -> ActionOutcome {
        if action == "find_reply" {
            // Handled by client navigation
        }
        ActionOutcome::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_and_settings() {
        let plugin = FindReply;
        let meta = plugin.meta();
        assert_eq!(meta.id, "FindReply");
        assert_eq!(plugin.settings().len(), 1);
    }
}
