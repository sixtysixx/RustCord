//! Port of Vencord's TalkInReverse: reverses outgoing message text.

use crate::{Cx, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct TalkInReverse;

impl Plugin for TalkInReverse {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "TalkInReverse",
            name: "Talk In Reverse",
            description: "Reverses the text of outgoing messages.",
            authors: &["RustCord"],
            vencord_equivalent: Some("talkInReverse"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "enabled",
                "Enabled",
                "Enable reversing outgoing messages.",
                true,
            ),
            SettingDef::bool(
                "reverseWords",
                "Reverse Words",
                "Reverse word order instead of character order.",
                false,
            ),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if !cx.settings.bool("enabled") {
            return true;
        }

        if cx.settings.bool("reverseWords") {
            let words: Vec<&str> = msg.content.split_whitespace().collect();
            msg.content = words.into_iter().rev().collect::<Vec<&str>>().join(" ");
        } else {
            msg.content = msg.content.chars().rev().collect();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PluginSettings, SettingValue};
    use discord::model::OutgoingMessage;

    #[test]
    fn reverses_characters() {
        let s = PluginSettings::new(TalkInReverse.settings(), Default::default());
        let cx = Cx {
            me: None,
            settings: &s,
        };
        let mut msg = OutgoingMessage {
            content: "hello".into(),
            ..Default::default()
        };
        let mut plugin = TalkInReverse;
        assert!(plugin.before_send(&cx, &mut msg));
        assert_eq!(msg.content, "olleh");
    }

    #[test]
    fn reverses_words() {
        let mut s = PluginSettings::new(TalkInReverse.settings(), Default::default());
        s.set("reverseWords", SettingValue::Bool(true));
        let cx = Cx {
            me: None,
            settings: &s,
        };
        let mut msg = OutgoingMessage {
            content: "one two three".into(),
            ..Default::default()
        };
        let mut plugin = TalkInReverse;
        assert!(plugin.before_send(&cx, &mut msg));
        assert_eq!(msg.content, "three two one");
    }
}
