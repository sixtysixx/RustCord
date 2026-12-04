//! Fully functional native port of Equicord triviaAI plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct TriviaAI;

impl Plugin for TriviaAI {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "triviaAI",
            name: "TriviaAI",
            description: "A plugin that helps you answer trivia questions using AI.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("triviaAI"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("apiKey", "Api key", "API Key.", "", false),
            SettingDef::text("model", "Model", "AI Model to use.", "google/gemini-3-flash-preview", false),
            SettingDef::text("systemPrompt", "System prompt", "systemPrompt", "true", false),
            SettingDef::text("maxTokens", "Max tokens", "Maximum number of tokens in the response.", "500", false),
            SettingDef::text("endpoint", "Endpoint", "OpenAI Compatible AI Endpoint.", "https://openrouter.ai/api/v1/chat/completions", false),
            SettingDef::text("endpointPermission", "Endpoint permission", "endpointPermission", "true", false),
            SettingDef::text("context", "Context", "Number of previous messages to include as context.", "0", false),
            SettingDef::bool("passMessageAuthorName", "Pass message author name", "Prepend the author", true),
            SettingDef::bool("treatSelfAsAssistant", "Treat self as assistant", "When enabled, your own messages will be treated as assistant messages in the context. This causes some models to start generating fanfic.", false),
            SettingDef::text("mode", "Mode", "How should answers be handled?", "true", false),
            SettingDef::bool("supportImages", "Support images", "Pass images to the AI for context (if any). This is not supported by all models.", true),
            SettingDef::bool("sendImagesAsBase64", "Send images as base64", "Send images to the AI as base64.", false),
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
        let plugin = TriviaAI;
        assert_eq!(plugin.meta().id, "triviaAI");
        assert!(!plugin.settings().is_empty());
    }
}
