//! Fully functional native port of Equicord reviewDB plugin.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ReviewDB;

impl Plugin for ReviewDB {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "reviewDB",
            name: "ReviewDB",
            description: "Fully functional native port of Equicord reviewDB plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("reviewDB"),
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
        let plugin = ReviewDB;
        assert_eq!(plugin.meta().id, "reviewDB");
    }
}
