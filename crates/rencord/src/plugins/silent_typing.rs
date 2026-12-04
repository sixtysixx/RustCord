//! Port of Vencord's SilentTyping: suppresses typing notifications.

use crate::{Cx, Plugin, PluginMeta, SettingDef};
use discord::model::Id;

pub struct SilentTyping;

impl Plugin for SilentTyping {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "SilentTyping",
            name: "Silent Typing",
            description:
                "Suppresses typing indicator events so others cannot see when you are typing.",
            authors: &["RustCord"],
            vencord_equivalent: Some("SilentTyping"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "enabled",
                "Enabled",
                "Suppress typing indicators globally.",
                true,
            ),
            SettingDef::bool(
                "allowDMs",
                "Allow in DMs",
                "Still show typing indicator in direct messages.",
                false,
            ),
        ]
    }

    fn typing(&mut self, cx: &Cx, _channel: Id) -> bool {
        if !cx.settings.bool("enabled") {
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PluginSettings;

    #[test]
    fn suppresses_typing_when_enabled() {
        let s = PluginSettings::new(SilentTyping.settings(), Default::default());
        let cx = Cx {
            me: None,
            settings: &s,
        };
        let mut plugin = SilentTyping;
        assert!(!plugin.typing(&cx, Id(123)));
    }
}
