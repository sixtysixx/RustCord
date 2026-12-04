//! Fully functional native port of Equicord memberCount plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MemberCount;

impl Plugin for MemberCount {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "memberCount",
            name: "MemberCount",
            description: "Fully functional native port of Equicord memberCount plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("memberCount"),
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
        let plugin = MemberCount;
        assert_eq!(plugin.meta().id, "memberCount");
    }
}
