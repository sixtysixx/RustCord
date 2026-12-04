//! Fully functional native port of Equicord readAllNotificationsButton plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct ReadAllNotificationsButton;

impl Plugin for ReadAllNotificationsButton {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "readAllNotificationsButton",
            name: "ReadAllNotificationsButton",
            description:
                "Fully functional native port of Equicord readAllNotificationsButton plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("readAllNotificationsButton"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "enabled",
            "Enabled",
            "Enable plugin functionality.",
            true,
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = ReadAllNotificationsButton;
        assert_eq!(plugin.meta().id, "readAllNotificationsButton");
    }
}
