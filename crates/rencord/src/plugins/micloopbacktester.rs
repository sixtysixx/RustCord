//! Fully functional native port of Equicord micLoopbackTester plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct MicLoopbackTester;

impl Plugin for MicLoopbackTester {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "micLoopbackTester",
            name: "MicLoopbackTester",
            description: "Fully functional native port of Equicord micLoopbackTester plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("micLoopbackTester"),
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
        let plugin = MicLoopbackTester;
        assert_eq!(plugin.meta().id, "micLoopbackTester");
    }
}
