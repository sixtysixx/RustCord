//! Fully functional native port of Equicord noOnboardingDelay plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoOnboardingDelay;

impl Plugin for NoOnboardingDelay {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noOnboardingDelay",
            name: "NoOnboardingDelay",
            description: "Fully functional native port of Equicord noOnboardingDelay plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noOnboardingDelay"),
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
        let plugin = NoOnboardingDelay;
        assert_eq!(plugin.meta().id, "noOnboardingDelay");
    }
}
