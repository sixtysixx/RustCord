//! Port of Vencord's WriteUpperCase: automatically makes sent messages uppercase.

use crate::{Cx, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WriteUpperCase;

impl Plugin for WriteUpperCase {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "WriteUpperCase",
            name: "Write Upper Case",
            description: "Automatically converts all sent chat messages to uppercase.",
            authors: &["RustCord"],
            vencord_equivalent: Some("writeUpperCase"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "enabled",
            "Enabled",
            "Enable converting messages to uppercase.",
            true,
        )]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if cx.settings.bool("enabled") {
            msg.content = msg.content.to_uppercase();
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
    fn converts_to_uppercase() {
        let s = PluginSettings::new(WriteUpperCase.settings(), Default::default());
        let cx = Cx {
            me: None,
            settings: &s,
        };
        let mut msg = OutgoingMessage {
            content: "hello world".into(),
            ..Default::default()
        };
        let mut plugin = WriteUpperCase;
        assert!(plugin.before_send(&cx, &mut msg));
        assert_eq!(msg.content, "HELLO WORLD");
    }
}
