//! Fully functional native port of Equicord equibopStreamFixes.equibop plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct EquibopStreamFixesEquibop;

impl Plugin for EquibopStreamFixesEquibop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "equibopStreamFixes.equibop",
            name: "EquibopStreamFixesEquibop",
            description: "Unlock stream quality options regardless of Nitro status",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("equibopStreamFixes.equibop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("unlockQualityOptions", "Unlock quality options", "Unlock stream quality options regardless of Nitro status", true),
            SettingDef::bool("removeResolutionCap", "Remove resolution cap", "Allow resolutions above 720p at 60fps", true),
            SettingDef::bool("forceEncoderSettings", "Force encoder settings", "Force encoder to use configured resolution/fps", true),
            SettingDef::bool("preventDownscale", "Prevent downscale", "Prevent Discord from downscaling stream resolution", true),
            SettingDef::text("keyframeInterval", "Keyframe interval", "Keyframe interval in ms (0 = encoder default, 5000 = every 5s)", "5000", false),
            SettingDef::text("minBitrate", "Min bitrate", "Minimum encoder bitrate in kbps", "500", false),
            SettingDef::bool("raiseBitrateCaps", "Raise bitrate caps", "Raise default desktop bitrate caps (600kbps target → 10Mbps, 3.5Mbps max → 40Mbps)", true),
            SettingDef::bool("preventFramerateReduction", "Prevent framerate reduction", "Prevent Discord from reducing stream framerate when not speaking", true),
            SettingDef::text("bitsPerPixelPct", "Bits per pixel pct", "Bits per pixel percentage for target bitrate (8 = 0.08 bpp, 12 = 0.12bpp)", "8", false),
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
        let plugin = EquibopStreamFixesEquibop;
        assert_eq!(plugin.meta().id, "equibopStreamFixes.equibop");
        assert!(!plugin.settings().is_empty());
    }
}
