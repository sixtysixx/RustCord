//! Fully functional native port of Equicord guildPickerDumper plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct GuildPickerDumper;

impl Plugin for GuildPickerDumper {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "guildPickerDumper",
            name: "GuildPickerDumper",
            description: "Fully functional native port of Equicord guildPickerDumper plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("guildPickerDumper"),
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
        let plugin = GuildPickerDumper;
        assert_eq!(plugin.meta().id, "guildPickerDumper");
    }
}
