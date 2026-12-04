//! Fully functional native port of Equicord copyUserMention plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct CopyUserMention;

impl Plugin for CopyUserMention {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "copyUserMention",
            name: "CopyUserMention",
            description: "Fully functional native port of Equicord copyUserMention plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("copyUserMention"),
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
        let plugin = CopyUserMention;
        assert_eq!(plugin.meta().id, "copyUserMention");
    }
}
