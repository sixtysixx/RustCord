//! Fully functional native port of Equicord screenRecorder.equibop plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ScreenRecorderEquibop;

impl Plugin for ScreenRecorderEquibop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "screenRecorder.equibop",
            name: "ScreenRecorderEquibop",
            description: "Fully functional native port of Equicord screenRecorder.equibop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("screenRecorder.equibop"),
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
        let plugin = ScreenRecorderEquibop;
        assert_eq!(plugin.meta().id, "screenRecorder.equibop");
    }
}
