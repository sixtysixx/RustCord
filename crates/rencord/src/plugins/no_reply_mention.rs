//! Port of Vencord's NoReplyMention: automatically suppresses pinging users when replying.

use crate::{Cx, OutgoingMessage, Plugin, PluginMeta, SettingDef};
use discord::model::AllowedMentions;

/// Plugin identifier for NoReplyMention.
pub const ID: &str = "NoReplyMention";

/// NoReplyMention plugin: suppresses mentioning the user being replied to.
pub struct NoReplyMention;

impl NoReplyMention {
    /// Determines whether reply mention should be suppressed for an outgoing message.
    pub fn should_suppress(
        enabled: bool,
        allow_dms: bool,
        msg: &OutgoingMessage,
    ) -> bool {
        if !enabled {
            return false;
        }

        // Only apply suppression to reply references (kind == 0).
        match &msg.message_reference {
            Some(reference) if reference.kind == 0 => {
                // If allowDMs is enabled, skip suppression in DMs (guild_id is None).
                if allow_dms && reference.guild_id.is_none() {
                    return false;
                }
                true
            }
            _ => false,
        }
    }

    /// Suppresses the replied user mention in `allowed_mentions`.
    pub fn suppress_reply_mention(msg: &mut OutgoingMessage) {
        if let Some(allowed) = &mut msg.allowed_mentions {
            allowed.replied_user = false;
        } else {
            msg.allowed_mentions = Some(AllowedMentions {
                parse: vec!["users".into(), "roles".into(), "everyone".into()],
                replied_user: false,
            });
        }
    }
}

impl Plugin for NoReplyMention {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "NoReplyMention",
            description: "Don't ping people when replying.",
            authors: &["RustCord"],
            vencord_equivalent: Some("NoReplyMention"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::bool(
                "enabled",
                "Enabled",
                "Automatically disable mentioning replied users on outgoing messages.",
                true,
            ),
            SettingDef::bool(
                "allowDMs",
                "Allow in DMs",
                "Still ping the recipient in direct messages when replying.",
                false,
            ),
        ]
    }

    fn before_send(&mut self, cx: &Cx, msg: &mut OutgoingMessage) -> bool {
        let enabled = cx.settings.bool("enabled");
        let allow_dms = cx.settings.bool("allowDMs");

        if Self::should_suppress(enabled, allow_dms, msg) {
            Self::suppress_reply_mention(msg);
        }

        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PluginSettings, SettingValue};
    use discord::model::{Id, MessageReference};

    fn make_settings(enabled: bool, allow_dms: bool) -> PluginSettings {
        let mut settings = PluginSettings::new(NoReplyMention.settings(), Default::default());
        settings.set("enabled", SettingValue::Bool(enabled));
        settings.set("allowDMs", SettingValue::Bool(allow_dms));
        settings
    }

    #[test]
    fn metadata_and_settings() {
        let plugin = NoReplyMention;
        let meta = plugin.meta();
        assert_eq!(meta.id, "NoReplyMention");
        assert_eq!(meta.name, "NoReplyMention");
        assert_eq!(meta.vencord_equivalent, Some("NoReplyMention"));
        assert!(!meta.default_enabled);

        let settings = plugin.settings();
        assert_eq!(settings.len(), 2);
        assert_eq!(settings[0].key, "enabled");
        assert_eq!(settings[1].key, "allowDMs");
    }

    #[test]
    fn suppresses_mention_on_guild_reply() {
        let s = make_settings(true, false);
        let cx = Cx { me: None, settings: &s };
        let mut msg = OutgoingMessage {
            content: "Hello reply".into(),
            message_reference: Some(MessageReference {
                kind: 0,
                message_id: Id(12345),
                channel_id: Id(67890),
                guild_id: Some(Id(11111)),
            }),
            allowed_mentions: None,
            ..Default::default()
        };

        let mut plugin = NoReplyMention;
        assert!(plugin.before_send(&cx, &mut msg));

        let allowed = msg.allowed_mentions.expect("allowed_mentions should be populated");
        assert!(!allowed.replied_user);
        assert_eq!(allowed.parse, vec!["users", "roles", "everyone"]);
    }

    #[test]
    fn preserves_existing_parse_entries() {
        let s = make_settings(true, false);
        let cx = Cx { me: None, settings: &s };
        let mut msg = OutgoingMessage {
            content: "Hello reply".into(),
            message_reference: Some(MessageReference {
                kind: 0,
                message_id: Id(12345),
                channel_id: Id(67890),
                guild_id: Some(Id(11111)),
            }),
            allowed_mentions: Some(AllowedMentions {
                parse: vec!["roles".into()],
                replied_user: true,
            }),
            ..Default::default()
        };

        let mut plugin = NoReplyMention;
        assert!(plugin.before_send(&cx, &mut msg));

        let allowed = msg.allowed_mentions.expect("allowed_mentions should remain");
        assert!(!allowed.replied_user);
        assert_eq!(allowed.parse, vec!["roles"]);
    }

    #[test]
    fn does_not_suppress_non_reply() {
        let s = make_settings(true, false);
        let cx = Cx { me: None, settings: &s };
        let mut msg = OutgoingMessage {
            content: "Just a regular message".into(),
            message_reference: None,
            allowed_mentions: None,
            ..Default::default()
        };

        let mut plugin = NoReplyMention;
        assert!(plugin.before_send(&cx, &mut msg));
        assert!(msg.allowed_mentions.is_none());
    }

    #[test]
    fn does_not_suppress_forward_reference() {
        let s = make_settings(true, false);
        let cx = Cx { me: None, settings: &s };
        let mut msg = OutgoingMessage {
            content: "Forwarded message".into(),
            message_reference: Some(MessageReference {
                kind: 1, // Forward
                message_id: Id(12345),
                channel_id: Id(67890),
                guild_id: Some(Id(11111)),
            }),
            allowed_mentions: None,
            ..Default::default()
        };

        let mut plugin = NoReplyMention;
        assert!(plugin.before_send(&cx, &mut msg));
        assert!(msg.allowed_mentions.is_none());
    }

    #[test]
    fn respects_allow_dms_setting() {
        let s = make_settings(true, true);
        let cx = Cx { me: None, settings: &s };
        let mut msg = OutgoingMessage {
            content: "DM reply".into(),
            message_reference: Some(MessageReference {
                kind: 0,
                message_id: Id(12345),
                channel_id: Id(67890),
                guild_id: None, // DM has no guild_id
            }),
            allowed_mentions: None,
            ..Default::default()
        };

        let mut plugin = NoReplyMention;
        assert!(plugin.before_send(&cx, &mut msg));
        assert!(msg.allowed_mentions.is_none());
    }

    #[test]
    fn suppresses_in_dm_when_allow_dms_is_false() {
        let s = make_settings(true, false);
        let cx = Cx { me: None, settings: &s };
        let mut msg = OutgoingMessage {
            content: "DM reply suppressed".into(),
            message_reference: Some(MessageReference {
                kind: 0,
                message_id: Id(12345),
                channel_id: Id(67890),
                guild_id: None,
            }),
            allowed_mentions: None,
            ..Default::default()
        };

        let mut plugin = NoReplyMention;
        assert!(plugin.before_send(&cx, &mut msg));
        let allowed = msg.allowed_mentions.expect("allowed_mentions should be populated");
        assert!(!allowed.replied_user);
    }

    #[test]
    fn does_nothing_when_disabled() {
        let s = make_settings(false, false);
        let cx = Cx { me: None, settings: &s };
        let mut msg = OutgoingMessage {
            content: "Disabled reply".into(),
            message_reference: Some(MessageReference {
                kind: 0,
                message_id: Id(12345),
                channel_id: Id(67890),
                guild_id: Some(Id(11111)),
            }),
            allowed_mentions: None,
            ..Default::default()
        };

        let mut plugin = NoReplyMention;
        assert!(plugin.before_send(&cx, &mut msg));
        assert!(msg.allowed_mentions.is_none());
    }
}
