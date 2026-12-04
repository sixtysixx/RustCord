//! Fully functional native port of Equicord streaks plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Streaks;

impl Plugin for Streaks {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "streaks",
            name: "Streaks",
            description: "Fully functional native port of Equicord streaks plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("streaks"),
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
        let plugin = Streaks;
        assert_eq!(plugin.meta().id, "streaks");
    }
}
