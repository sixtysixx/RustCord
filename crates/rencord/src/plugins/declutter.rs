//! Port of Equicord/Vencord's Declutter: hides UI clutter.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct Declutter;

impl Declutter {
    pub fn should_hide(element: &str, hidden_elements: &[&str]) -> bool {
        hidden_elements.contains(&element)
    }
}

impl Plugin for Declutter {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "Declutter",
            name: "Declutter",
            description: "Hides various UI elements to reduce clutter.",
            authors: &["RustCord"],
            vencord_equivalent: Some("declutter"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool("hideNitroUpsells", "Hide Nitro Upsells", "Hide Nitro upsell banners.", true),
            SettingDef::bool("hideGiftButton", "Hide Gift Button", "Hide the gift button.", true),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_hide() {
        let hidden = ["giftButton", "nitroUpsell"];
        assert!(Declutter::should_hide("giftButton", &hidden));
        assert!(!Declutter::should_hide("chatInput", &hidden));
    }
}
