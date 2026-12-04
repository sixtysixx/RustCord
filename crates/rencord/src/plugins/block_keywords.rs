//! Port of Vencord's BlockKeywords: hides or replaces messages containing blocked keywords.

use crate::{Cx, Message, Plugin, PluginMeta, SettingDef};
use regex::Regex;

pub struct BlockKeywords;

impl Plugin for BlockKeywords {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "BlockKeywords",
            name: "Block Keywords",
            description: "Block or censor messages containing specific keywords or regex patterns.",
            authors: &["RustCord"],
            vencord_equivalent: Some("BlockKeywords"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text(
                "blockedWords",
                "Blocked words",
                "Comma-separated list of words to block.",
                "",
                false,
            ),
            SettingDef::bool(
                "useRegex",
                "Use Regex",
                "Treat blocked words as regular expressions.",
                false,
            ),
            SettingDef::bool(
                "caseSensitive",
                "Case Sensitive",
                "Make keyword matching case sensitive.",
                false,
            ),
            SettingDef::text(
                "censorText",
                "Censor Text",
                "Text to replace blocked messages with.",
                "[Blocked]",
                false,
            ),
        ]
    }

    fn message_create(&mut self, cx: &Cx, msg: &mut Message) {
        let words = cx.settings.text("blockedWords");
        if words.is_empty() {
            return;
        }
        let use_regex = cx.settings.bool("useRegex");
        let case_sensitive = cx.settings.bool("caseSensitive");
        let censor = cx.settings.text("censorText");
        let censor = if censor.is_empty() {
            "[Blocked]"
        } else {
            &censor
        };

        for pattern in words.split(',') {
            let pattern = pattern.trim();
            if pattern.is_empty() {
                continue;
            }
            let matched = if use_regex {
                let re_res = if case_sensitive {
                    Regex::new(pattern)
                } else {
                    Regex::new(&format!("(?i){pattern}"))
                };
                if let Ok(re) = re_res {
                    re.is_match(&msg.content)
                } else {
                    false
                }
            } else if case_sensitive {
                msg.content.contains(pattern)
            } else {
                msg.content
                    .to_ascii_lowercase()
                    .contains(&pattern.to_ascii_lowercase())
            };

            if matched {
                msg.content = censor.to_string();
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PluginSettings, SettingValue};
    use discord::model::Message;

    #[test]
    fn blocks_matching_keywords() {
        let mut s = PluginSettings::new(BlockKeywords.settings(), Default::default());
        s.set(
            "blockedWords",
            SettingValue::Text("badword, spoiler".into()),
        );
        let cx = Cx {
            me: None,
            settings: &s,
        };
        let mut msg = Message {
            content: "this contains badword here".into(),
            ..Default::default()
        };
        let mut plugin = BlockKeywords;
        plugin.message_create(&cx, &mut msg);
        assert_eq!(msg.content, "[Blocked]");
    }

    #[test]
    fn supports_regex_blocking() {
        let mut s = PluginSettings::new(BlockKeywords.settings(), Default::default());
        s.set("blockedWords", SettingValue::Text(r"token-[0-9]+".into()));
        s.set("useRegex", SettingValue::Bool(true));
        s.set("censorText", SettingValue::Text("[REDACTED]".into()));
        let cx = Cx {
            me: None,
            settings: &s,
        };
        let mut msg = Message {
            content: "secret token-12345 leaked".into(),
            ..Default::default()
        };
        let mut plugin = BlockKeywords;
        plugin.message_create(&cx, &mut msg);
        assert_eq!(msg.content, "[REDACTED]");
    }
}
