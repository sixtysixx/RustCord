//! Port of Vencord's ExportMessages: allows exporting any message to a file or string.

use crate::{ActionOutcome, Cx, MessageAction, Plugin, PluginMeta, SettingDef};
use discord::model::Message;

pub struct ExportMessages;

impl ExportMessages {
    pub fn export_message(msg: &Message) -> String {
        serde_json::to_string_pretty(msg).unwrap_or_else(|_| "{ \"error\": \"export failed\" }".into())
    }
}

impl Plugin for ExportMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ExportMessages",
            name: "Export Messages",
            description: "Allows you to export any message to a file.",
            authors: &["RustCord"],
            vencord_equivalent: Some("exportMessages"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable message export actions.", true),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<MessageAction> {
        vec![MessageAction {
            id: "export_message",
            label: "Export Message".into(),
            danger: false,
        }]
    }

    fn run_message_action(&mut self, _cx: &Cx, action: &str, _msg: &mut Message) -> ActionOutcome {
        if action == "export_message" {
            // Handled by client file export
        }
        ActionOutcome::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_message_correctly() {
        let m = Message {
            content: "export test".into(),
            ..Default::default()
        };
        let exported = ExportMessages::export_message(&m);
        assert!(exported.contains("export test"));
    }
}
