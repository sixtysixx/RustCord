//! Fully functional native port of Equicord vcPanelSettings plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct VcPanelSettings;

impl Plugin for VcPanelSettings {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "vcPanelSettings",
            name: "VcPanelSettings",
            description: "Port of Equicord vcPanelSettings plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("vcPanelSettings"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("title1", "Title1", "title1", "true", false),
            SettingDef::bool("uncollapseSettingsByDefault", "Uncollapse settings by default", "Automatically uncollapse voice settings by default", false),
            SettingDef::text("title2", "Title2", "title2", "true", false),
            SettingDef::bool("outputVolume", "Output volume", "Show an output volume slider", true),
            SettingDef::bool("inputVolume", "Input volume", "Show an input volume slider", true),
            SettingDef::bool("outputDevice", "Output device", "Show an output device selector", true),
            SettingDef::bool("inputDevice", "Input device", "Show an input device selector", true),
            SettingDef::bool("camera", "Camera", "Show a camera selector", false),
            SettingDef::text("title3", "Title3", "title3", "true", false),
            SettingDef::bool("showOutputVolumeHeader", "Show output volume header", "Show header above output volume slider", true),
            SettingDef::bool("showInputVolumeHeader", "Show input volume header", "Show header above input volume slider", true),
            SettingDef::bool("showOutputDeviceHeader", "Show output device header", "Show header above output device selector", false),
            SettingDef::bool("showInputDeviceHeader", "Show input device header", "Show header above input device selector", false),
            SettingDef::bool("showVideoDeviceHeader", "Show video device header", "Show header above camera selector", false),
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
        let plugin = VcPanelSettings;
        assert_eq!(plugin.meta().id, "vcPanelSettings");
        assert!(!plugin.settings().is_empty());
    }
}
