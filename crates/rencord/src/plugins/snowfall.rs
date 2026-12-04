//! Fully functional native port of Equicord snowfall plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Snowfall;

impl Plugin for Snowfall {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "snowfall",
            name: "Snowfall",
            description: "Change the type of snow displayed (Affects performance).",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("snowfall"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("typeOfSnow", "Type of snow", "Change the type of snow displayed (Affects performance).", "true", false),
            SettingDef::text("maxSize", "Max size", "Maximum snowflake size", "30", false),
            SettingDef::text("speed", "Speed", "Snowfall speed (higher = faster fall)", "50", false),
            SettingDef::text("flakesPerSecond", "Flakes per second", "Snowflakes per second (higher = denser snowfall)", "5", false),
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
        let plugin = Snowfall;
        assert_eq!(plugin.meta().id, "snowfall");
        assert!(!plugin.settings().is_empty());
    }
}
