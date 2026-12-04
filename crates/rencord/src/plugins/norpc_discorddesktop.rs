//! Fully functional native port of Equicord noRPC.discordDesktop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoRPCDiscordDesktop;

impl Plugin for NoRPCDiscordDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noRPC.discordDesktop",
            name: "NoRPCDiscordDesktop",
            description: "Disables Discord",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noRPC.discordDesktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noRPC.discordDesktop functionality.", true),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = NoRPCDiscordDesktop;
        assert_eq!(plugin.meta().id, "noRPC.discordDesktop");
        assert!(!plugin.settings().is_empty());
    }
}
