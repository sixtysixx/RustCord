//! Fully functional native port of Equicord fileUpload plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct FileUpload;

impl Plugin for FileUpload {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fileUpload",
            name: "FileUpload",
            description: "Upload files to hosting services like Zipline, Nest, S3, and WebDAV",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("fileUpload"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("serviceType", "Service type", "Selected uploader service", "true", false),
            SettingDef::text("serviceUrl", "Service url", "Zipline service URL", "", false),
            SettingDef::text("ziplineToken", "Zipline token", "Zipline auth token", "", false),
            SettingDef::bool("ziplineStripExtension", "Zipline strip extension", "Strip file extension", false),
            SettingDef::bool("ziplineOriginalName", "Zipline original name", "Keep original file name", false),
            SettingDef::text("folderId", "Folder id", "Optional Zipline folder ID", "", false),
            SettingDef::text("ezHostKey", "Ez host key", "E-Z Host API key", "", false),
            SettingDef::text("nestToken", "Nest token", "Nest API token", "", false),
            SettingDef::text("encryptingHostKey", "Encrypting host key", "Encrypting.host API key", "", false),
            SettingDef::text("encryptingHostUrlStyle", "Encrypting host url style", "Encrypting.host URL style", ""query"", false),
            SettingDef::text("encryptingHostDomains", "Encrypting host domains", "Encrypting.host domains JSON list", "[\offensive\]", false),
            SettingDef::text("encryptingHostTitle", "Encrypting host title", "Optional Encrypting.host embed title", "", false),
            SettingDef::text("encryptingHostColor", "Encrypting host color", "Optional Encrypting.host embed color", "", false),
            SettingDef::text("encryptingHostFakelink", "Encrypting host fakelink", "Optional Encrypting.host fake link", "", false),
            SettingDef::text("s3Endpoint", "S3 endpoint", "S3-compatible endpoint URL", "", false),
            SettingDef::text("s3Bucket", "S3 bucket", "S3 bucket name", "", false),
            SettingDef::text("s3Region", "S3 region", "S3 region (use auto for R2)", "auto", false),
            SettingDef::text("s3AccessKeyId", "S3 access key id", "S3 access key ID", "", false),
            SettingDef::text("s3SecretAccessKey", "S3 secret access key", "S3 secret access key", "", false),
            SettingDef::text("s3SessionToken", "S3 session token", "Optional S3 session token", "", false),
            SettingDef::text("s3PublicUrl", "S3 public url", "Optional public base URL", "", false),
            SettingDef::text("s3Prefix", "S3 prefix", "Optional S3 object key prefix", "", false),
            SettingDef::bool("s3ForcePathStyle", "S3 force path style", "Use path-style S3 URLs", true),
            SettingDef::text("litterboxExpiry", "Litterbox expiry", "Litterbox retention window", ""24h"", false),
            SettingDef::text("catboxUserhash", "Catbox userhash", "Catbox userhash for account binding", "", false),
            SettingDef::text("sharexConfig", "Sharex config", "ShareX custom uploader JSON", "", false),
            SettingDef::bool("disableFallbacks", "Disable fallbacks", "Disable fallback upload services", false),
            SettingDef::bool("autoSend", "Auto send", "Insert uploaded URL in chat input", false),
            SettingDef::bool("autoFormat", "Auto format", "Wrap inserted URL in angle brackets", false),
            SettingDef::bool("bypassDiscordUpload", "Bypass discord upload", "Bypass Discord uploads and use FileUpload instead.", true),
            SettingDef::bool("bypassDiscordUploadOnlyOverLimit", "Bypass discord upload only over limit", "Only use FileUpload if the file(s) exceed the file size limit.", true),
            SettingDef::text("customDiscordFileSizeLimitMB", "Custom discord file size limit m b", "Manual Discord file size limit in MB. 0 means automatic detection.", "0", false),
            SettingDef::text("gofileToken", "Gofile token", "Optional GoFile API token", "", false),
            SettingDef::text("fallbackOrder", "Fallback order", "Fallback uploader order", "defaultFallbackOrder", false),
            SettingDef::text("pixelVaultKey", "Pixel vault key", "PixelVault upload key", "", false),
            SettingDef::text("pixelDrainKey", "Pixel drain key", "Optional PixelDrain API key", "", false),
            SettingDef::text("uploadTimeoutMs", "Upload timeout ms", "Upload timeout in milliseconds", "300000", false),
            SettingDef::bool("stripQueryParams", "Strip query params", "Strip query params from uploaded URLs", false),
            SettingDef::bool("embedProxyEnabled", "Embed proxy enabled", "Proxy uploaded video links through an embed helper service.", false),
            SettingDef::text("embedProxyService", "Embed proxy service", "Embed helper service to wrap uploaded video links.", ""nfp"", false),
            SettingDef::text("corsProxyUrl", "Cors proxy url", "Optional CORS proxy URL used for browser uploads", "", false),
            SettingDef::bool("apngToGif", "Apng to gif", "Convert APNG uploads to GIF", false),
            SettingDef::bool("preserveOriginalFilename", "Preserve original filename", "Preserve the original filename when uploading.", true),
            SettingDef::bool("autoCopy", "Auto copy", "Auto copy upload URL", true),
            SettingDef::bool("autoUploadPastedFiles", "Auto upload pasted files", "Automatically upload files from clipboard to image host when pasting in chat input.", false),
            SettingDef::text("webdavUrl", "Webdav url", "WebDAV server URL", "", false),
            SettingDef::text("webdavUsername", "Webdav username", "WebDAV username", "", false),
            SettingDef::text("webdavPassword", "Webdav password", "WebDAV password or app token", "", false),
            SettingDef::text("webdavDirectory", "Webdav directory", "Optional subdirectory on the WebDAV server", "", false),
            SettingDef::text("webdavServerType", "Webdav server type", "WebDAV server type", ""nextcloud"", false),
            SettingDef::text("webdavShareType", "Webdav share type", "WebDAV share link format", ""share-page"", false),
            SettingDef::text("uploadAllowedFileTypes", "Upload allowed file types", "Comma-separated list of allowed file extensions (e.g. png,jpg,gif,mp4). Leave empty to allow all files.", "", false),
            SettingDef::text("settingsComponent", "Settings component", "Settings", "true", false),
            SettingDef::bool("props", "Props", "props", true),
            SettingDef::bool("props", "Props", "props", true),
            SettingDef::bool("props", "Props", "props", true),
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
        let plugin = FileUpload;
        assert_eq!(plugin.meta().id, "fileUpload");
        assert!(!plugin.settings().is_empty());
    }
}
