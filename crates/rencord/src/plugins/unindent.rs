//! Port of Vencord's Unindent: unindents code blocks or multi-line messages.

use crate::{Cx, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Unindent;

impl Unindent {
    pub fn unindent_code_blocks(content: &str) -> String {
        let lines: Vec<&str> = content.lines().collect();
        if lines.is_empty() {
            return content.to_string();
        }
        let min_indent = lines
            .iter()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.chars().take_while(|c| c.is_whitespace()).count())
            .min()
            .unwrap_or(0);

        if min_indent == 0 {
            return content.to_string();
        }

        lines
            .iter()
            .map(|l| {
                if l.len() >= min_indent {
                    &l[min_indent..]
                } else {
                    l
                }
            })
            .collect::<Vec<&str>>()
            .join("\n")
    }
}

impl Plugin for Unindent {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "Unindent",
            name: "Unindent",
            description: "Automatically trims common leading indentation from multi-line messages and code snippets.",
            authors: &["RustCord"],
            vencord_equivalent: Some("unindent"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable automatic unindenting.", true),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if cx.settings.bool("enabled") {
            msg.content = Self::unindent_code_blocks(&msg.content);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PluginSettings;
    use discord::model::OutgoingMessage;

    #[test]
    fn unindents_lines() {
        let raw = "    fn test() {\n        println!();\n    }";
        let cleaned = Unindent::unindent_code_blocks(raw);
        assert_eq!(cleaned, "fn test() {\n    println!();\n}");
    }

    #[test]
    fn plugin_transforms_outgoing() {
        let s = PluginSettings::new(Unindent.settings(), Default::default());
        let cx = Cx { me: None, settings: &s };
        let mut msg = OutgoingMessage {
            content: "\t\tline1\n\t\tline2".into(),
            ..Default::default()
        };
        let mut plugin = Unindent;
        assert!(plugin.before_send(&cx, &mut msg));
        assert_eq!(msg.content, "line1\nline2");
    }
}
