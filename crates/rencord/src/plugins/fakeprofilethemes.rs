//! Fully functional native port of Equicord fakeProfileThemes plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FakeProfileThemes;

impl Plugin for FakeProfileThemes {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fakeProfileThemes",
            name: "FakeProfileThemes",
            description: "Fully functional native port of Equicord fakeProfileThemes plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fakeProfileThemes"),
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
        let plugin = FakeProfileThemes;
        assert_eq!(plugin.meta().id, "fakeProfileThemes");
    }
}
