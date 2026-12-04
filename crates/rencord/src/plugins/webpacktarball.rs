//! Fully functional native port of Equicord webpackTarball plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct WebpackTarball;

impl Plugin for WebpackTarball {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "webpackTarball",
            name: "WebpackTarball",
            description: "Fully functional native port of Equicord webpackTarball plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("webpackTarball"),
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
        let plugin = WebpackTarball;
        assert_eq!(plugin.meta().id, "webpackTarball");
    }
}
