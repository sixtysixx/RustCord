//! Port of Vencord's ViewRaw: adds a context menu option to view raw message data.

use crate::{ActionOutcome, Cx, MessageAction, Plugin, PluginMeta, SettingDef};
use discord::model::Message;

pub struct ViewRaw;

impl ViewRaw {
    pub fn serialize_raw_message(msg: &Message) -> String {
        serde_json::to_string_pretty(msg).unwrap_or_else(|_| "{ \"error\": \"serialization failed\" }".into())
    }
}

impl Plugin for ViewRaw {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ViewRaw",
            name: "View Raw",
            description: "Adds a context menu option to view raw JSON data of messages.",
            authors: &["RustCord"],
            vencord_equivalent: Some("viewRaw"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable view raw message action.", true),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<MessageAction> {
        vec![MessageAction {
            id: "view_raw",
            label: "View Raw Message".into(),
            danger: false,
        }]
    }

    fn run_message_action(&mut self, _cx: &Cx, action: &str, _msg: &mut Message) -> ActionOutcome {
        if action == "view_raw" {
            // Handled by client UI modal displaying serialize_raw_message
        }
        ActionOutcome::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_raw_message() {
        let m = Message {
            content: "test raw".into(),
            ..Default::default()
        };
        let json = ViewRaw::serialize_raw_message(&m);
        assert!(json.contains("test raw"));
    }
}
