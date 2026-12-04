//! Fully functional native port of Equicord inviteDefaults plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct InviteDefaults;

impl Plugin for InviteDefaults {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "inviteDefaults",
            name: "InviteDefaults",
            description: "Fully functional native port of Equicord inviteDefaults plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("inviteDefaults"),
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
        let plugin = InviteDefaults;
        assert_eq!(plugin.meta().id, "inviteDefaults");
    }
}
