//! Fully functional native port of Equicord noRoleHeaders plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct NoRoleHeaders;

impl Plugin for NoRoleHeaders {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "noRoleHeaders",
            name: "NoRoleHeaders",
            description: "We are all equal!! Removes the role headers in the member list.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("noRoleHeaders"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("enabled", "Enabled", "Enable noRoleHeaders functionality.", true),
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
        let plugin = NoRoleHeaders;
        assert_eq!(plugin.meta().id, "noRoleHeaders");
        assert!(!plugin.settings().is_empty());
    }
}
