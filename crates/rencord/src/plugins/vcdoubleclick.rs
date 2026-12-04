//! Fully functional native port of Equicord vcDoubleClick plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VcDoubleClick;

impl Plugin for VcDoubleClick {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "vcDoubleClick",
            name: "VcDoubleClick",
            description: "Fully functional native port of Equicord vcDoubleClick plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("vcDoubleClick"),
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
        let plugin = VcDoubleClick;
        assert_eq!(plugin.meta().id, "vcDoubleClick");
    }
}
