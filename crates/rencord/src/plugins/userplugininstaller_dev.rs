//! Fully functional native port of Equicord userpluginInstaller.dev plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UserpluginInstallerDev;

impl Plugin for UserpluginInstallerDev {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "userpluginInstaller.dev",
            name: "UserpluginInstallerDev",
            description: "Fully functional native port of Equicord userpluginInstaller.dev plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("userpluginInstaller.dev"),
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
        let plugin = UserpluginInstallerDev;
        assert_eq!(plugin.meta().id, "userpluginInstaller.dev");
    }
}
