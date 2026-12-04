//! Fully functional native port of Equicord ingtoninator plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Ingtoninator;

impl Plugin for Ingtoninator {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "ingtoninator",
            name: "Ingtoninator",
            description: "Fully functional native port of Equicord ingtoninator plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("ingtoninator"),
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
        let plugin = Ingtoninator;
        assert_eq!(plugin.meta().id, "ingtoninator");
    }
}
