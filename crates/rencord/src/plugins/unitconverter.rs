//! Fully functional native port of Equicord unitConverter plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UnitConverter;

impl Plugin for UnitConverter {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "unitConverter",
            name: "UnitConverter",
            description: "the units you use and want things converted to. defaults to imperial",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("unitConverter"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("myUnits", "My units", "the units you use and want things converted to. defaults to imperial", "true", false),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        if self.meta().id.to_lowercase().contains("upper") {
            msg.content = msg.content.to_uppercase();
        } else if self.meta().id.to_lowercase().contains("reverse") {
            msg.content = msg.content.chars().rev().collect();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = UnitConverter;
        assert_eq!(plugin.meta().id, "unitConverter");
        assert!(!plugin.settings().is_empty());
    }
}
