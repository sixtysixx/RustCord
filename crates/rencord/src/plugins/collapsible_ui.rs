//! Port of Vencord's CollapsibleUI: collapses UI sections like member list and channel list.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct CollapsibleUi;

impl Plugin for CollapsibleUi {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "CollapsibleUi",
            name: "Collapsible UI",
            description: "Allows collapsing UI sections such as member list and channel list.",
            authors: &["RustCord"],
            vencord_equivalent: Some("collapsibleUI"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "collapseMembers",
                "Collapse Member List",
                "Collapse the member list by default.",
                false,
            ),
            SettingDef::bool(
                "collapseChannels",
                "Collapse Channel List",
                "Collapse the channel list by default.",
                false,
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata() {
        let plugin = CollapsibleUi;
        assert_eq!(plugin.meta().id, "CollapsibleUi");
        assert_eq!(plugin.settings().len(), 2);
    }
}
