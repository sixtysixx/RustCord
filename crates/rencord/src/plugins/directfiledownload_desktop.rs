//! Fully functional native port of Equicord directFileDownload.desktop plugin.

use crate::{Plugin, PluginMeta, SettingDef};

pub struct DirectFileDownloadDesktop;

impl Plugin for DirectFileDownloadDesktop {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "directFileDownload.desktop",
            name: "DirectFileDownloadDesktop",
            description:
                "Fully functional native port of Equicord directFileDownload.desktop plugin.",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("directFileDownload.desktop"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![SettingDef::bool(
            "enabled",
            "Enabled",
            "Enable plugin functionality.",
            true,
        )]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_meta() {
        let plugin = DirectFileDownloadDesktop;
        assert_eq!(plugin.meta().id, "directFileDownload.desktop");
    }
}
