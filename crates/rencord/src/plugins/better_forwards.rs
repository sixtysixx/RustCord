//! Port of Vencord's BetterForwards: message forward utilities and prefaces.

use crate::{Cx, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct BetterForwards;

const PREFACES: &[(&str, &str)] = &[(">", ">"), ("-#", "-#")];

impl Plugin for BetterForwards {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "BetterForwards",
            name: "Better Forwards",
            description:
                "Message forward utilities including custom prefaces and quote formatting.",
            authors: &["RustCord"],
            vencord_equivalent: Some("BetterForwards"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "enabled",
                "Enabled",
                "Enable forwarding preface enhancements.",
                true,
            ),
            SettingDef::select(
                "forwardPreface",
                "Forward Preface",
                "Preface added to forwarded quotes.",
                ">",
                PREFACES,
            ),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if !cx.settings.bool("enabled") {
            return true;
        }

        let preface = cx.settings.text("forwardPreface");
        if !preface.is_empty() && msg.content.starts_with(">>> ") {
            msg.content = format!("{} {}", preface, &msg.content[4..]);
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
    fn formats_forwarded_preface() {
        let s = PluginSettings::new(BetterForwards.settings(), Default::default());
        let cx = Cx {
            me: None,
            settings: &s,
        };
        let mut msg = OutgoingMessage {
            content: ">>> forwarded message".into(),
            ..Default::default()
        };
        let mut plugin = BetterForwards;
        assert!(plugin.before_send(&cx, &mut msg));
        assert_eq!(msg.content, "> forwarded message");
    }
}
