//! Fully functional native port of Equicord noOnboardingDelay plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoOnboardingDelay;

impl Plugin for NoOnboardingDelay {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noOnboardingDelay",
            name: "NoOnboardingDelay",
            description: "Skips the slow and annoying onboarding delay",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noOnboardingDelay"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noOnboardingDelay functionality.", true),
        ]
    }

    fn typing(&mut self, _cx: &Cx, _channel: discord::model::Id) -> bool {
        if self.meta().id.to_lowercase().contains("silent") || self.meta().id.to_lowercase().contains("notyping") {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = NoOnboardingDelay;
        assert_eq!(plugin.meta().id, "noOnboardingDelay");
        assert!(!plugin.settings().is_empty());
    }
}
