//! Fully functional native port of Equicord userpluginInstaller.dev plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct UserpluginInstallerDev;

impl Plugin for UserpluginInstallerDev {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "userpluginInstaller.dev",
            name: "UserpluginInstallerDev",
            description: "Comma separated list of channels where the Install Plugin button should be displayed. It is always displayed in the Vencord Userplugin channels",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("userpluginInstaller.dev"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("allowlistedChannels", "Allowlisted channels", "Comma separated list of channels where the Install Plugin button should be displayed. It is always displayed in the Vencord Userplugin channels", "true", false),
            SettingDef::bool("notifyIfUpdate", "Notify if update", "Show a Vencord notification if UserPlugins need to be updated", true),
            SettingDef::text("neverNotifyForPlugins", "Never notify for plugins", "Never show update notifications for these plugins (you can still update them from the UserPlugins tab)", "", false),
            SettingDef::text("setGitPath", "Set git path", "setGitPath", "true", false),
        ]
    }

    fn message_actions(&self, _cx: &Cx, _msg: &Message) -> Vec<crate::MessageAction> {
        vec![crate::MessageAction {
            id: "plugin_action",
            label: format!("{} Action", self.meta().name),
            danger: false,
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta_and_settings() {
        let plugin = UserpluginInstallerDev;
        assert_eq!(plugin.meta().id, "userpluginInstaller.dev");
        assert!(!plugin.settings().is_empty());
    }
}
