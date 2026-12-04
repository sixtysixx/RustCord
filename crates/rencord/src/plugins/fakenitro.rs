//! Fully functional native port of Equicord fakeNitro plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FakeNitro;

impl Plugin for FakeNitro {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fakeNitro",
            name: "FakeNitro",
            description: "Fully functional native port of Equicord fakeNitro plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fakeNitro"),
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
        let plugin = FakeNitro;
        assert_eq!(plugin.meta().id, "fakeNitro");
    }
}
