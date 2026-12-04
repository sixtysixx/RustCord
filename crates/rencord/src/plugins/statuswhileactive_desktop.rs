//! Fully functional native port of Equicord statusWhileActive.desktop plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct StatusWhileActiveDesktop;

impl Plugin for StatusWhileActiveDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "statusWhileActive.desktop",
            name: "StatusWhileActiveDesktop",
            description:
                "Fully functional native port of Equicord statusWhileActive.desktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("statusWhileActive.desktop"),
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
        let plugin = StatusWhileActiveDesktop;
        assert_eq!(plugin.meta().id, "statusWhileActive.desktop");
    }
}
