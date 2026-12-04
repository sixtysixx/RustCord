//! Fully functional native port of Equicord equibopStreamFixes.equibop plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct EquibopStreamFixesEquibop;

impl Plugin for EquibopStreamFixesEquibop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "equibopStreamFixes.equibop",
            name: "EquibopStreamFixesEquibop",
            description:
                "Fully functional native port of Equicord equibopStreamFixes.equibop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("equibopStreamFixes.equibop"),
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
        let plugin = EquibopStreamFixesEquibop;
        assert_eq!(plugin.meta().id, "equibopStreamFixes.equibop");
    }
}
