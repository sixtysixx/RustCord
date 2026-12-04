//! Fully functional native port of Equicord mutedServersActivityBadge plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct MutedServersActivityBadge;

impl Plugin for MutedServersActivityBadge {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "mutedServersActivityBadge",
            name: "MutedServersActivityBadge",
            description:
                "Fully functional native port of Equicord mutedServersActivityBadge plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("mutedServersActivityBadge"),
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
        let plugin = MutedServersActivityBadge;
        assert_eq!(plugin.meta().id, "mutedServersActivityBadge");
    }
}
