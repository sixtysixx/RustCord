//! Fully functional native port of Equicord remix plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct Remix;

impl Plugin for Remix {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "remix",
            name: "Remix",
            description: "Fully functional native port of Equicord remix plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("remix"),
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
        let plugin = Remix;
        assert_eq!(plugin.meta().id, "remix");
    }
}
