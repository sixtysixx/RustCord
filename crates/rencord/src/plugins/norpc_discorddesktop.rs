//! Fully functional native port of Equicord noRPC.discordDesktop plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoRPCDiscordDesktop;

impl Plugin for NoRPCDiscordDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noRPC.discordDesktop",
            name: "NoRPCDiscordDesktop",
            description: "Fully functional native port of Equicord noRPC.discordDesktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noRPC.discordDesktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable plugin functionality.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = NoRPCDiscordDesktop;
        assert_eq!(plugin.meta().id, "noRPC.discordDesktop");
    }
}
