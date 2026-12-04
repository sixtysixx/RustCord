//! Port of Vencord's MessageLogger and MessageLoggerEnhanced: keeps deleted
//! messages visible, detects ghost pings, logs edit history, persists logs
//! across client restarts, and defeats anti-message-logger exploits via message caching.
use crate::{ActionOutcome, Cx, DeleteAction, MessageAction, Plugin, PluginMeta, SettingDef};
#[allow(unused_imports)]
use discord::model::{DeletedStyle, Id, Message, PastEdit, User};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use std::path::PathBuf;
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PersistedEdit {
    pub content: String,
    pub timestamp: Option<String>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PersistedMessage {
    pub id: Id,
    pub channel_id: Id,
    pub guild_id: Option<Id>,
    pub author_id: Id,
    pub author_name: String,
    pub content: String,
    pub timestamp: String,
    pub is_ghost_ping: bool,
    pub edits: Vec<PersistedEdit>,
}

#[derive(Clone, Debug)]
pub struct CachedMessage {
    pub id: Id,
    pub channel_id: Id,
    pub guild_id: Option<Id>,
    pub author_id: Id,
    pub author_name: String,
    pub content: String,
    pub timestamp: String,
    pub mentions: Vec<Id>,
    pub mention_everyone: bool,
    pub edit_history: Vec<PersistedEdit>,
    /// Whether any revision of this message ever mentioned the local user.
    pub ever_mentioned_me: bool,
}

pub struct MessageLogger {
    /// In-memory cache of recent messages to defeat anti-message logger wipers.
    pub recent_cache: HashMap<Id, CachedMessage>,
    pub cache_order: Vec<Id>,
    pub persisted: Vec<PersistedMessage>,
    pub storage_path: Option<PathBuf>,
    pub cache_limit: usize,
}

impl Default for MessageLogger {
    fn default() -> Self {
        Self::new()
    }
}

const DELETE_STYLES: &[(&str, &str)] = &[("text", "Red text"), ("overlay", "Red overlay")];

impl MessageLogger {
    pub fn new() -> Self {
        let storage_path = std::env::temp_dir().join("rustcord_logged_messages.json");
        Self {
            recent_cache: HashMap::new(),
            cache_order: Vec::new(),
            persisted: Vec::new(),
            storage_path: Some(storage_path),
            cache_limit: 5000,
        }
    }

    fn ignored(cx: &Cx, msg: &Message) -> bool {
        let s = cx.settings;
        if s.bool("ignoreBots") && msg.author.bot {
            return true;
        }
        if s.bool("ignoreSelf") && Some(msg.author.id) == cx.me {
            return true;
        }
        let listed = |key: &str, id: Option<Id>| {
            id.is_some_and(|id| s.list(key).iter().any(|x| *x == id.to_string()))
        };
        listed("ignoreUsers", Some(msg.author.id))
            || listed("ignoreChannels", Some(msg.channel_id))
            || listed("ignoreGuilds", msg.guild_id)
    }

    pub fn load_logs(&mut self) {
        if let Some(ref path) = self.storage_path {
            if path.exists() {
                if let Ok(file) = File::open(path) {
                    let reader = BufReader::new(file);
                    if let Ok(msgs) = serde_json::from_reader(reader) {
                        self.persisted = msgs;
                    }
                }
            }
        }
    }

    pub fn save_logs(&self) {
        if let Some(ref path) = self.storage_path {
            if let Some(parent) = path.parent() {
                let _ = fs::create_dir_all(parent);
            }
            if let Ok(file) = File::create(path) {
                let writer = BufWriter::new(file);
                let _ = serde_json::to_writer(writer, &self.persisted);
            }
        }
    }

    fn cache_message(&mut self, msg: &Message, me: Option<Id>) {
        if self.recent_cache.len() >= self.cache_limit {
            if let Some(oldest) = self.cache_order.first().copied() {
                self.cache_order.remove(0);
                self.recent_cache.remove(&oldest);
            }
        }

        let mentioned_me =
            me.is_some() && (msg.mentions.iter().any(|u| Some(u.id) == me) || msg.mention_everyone);

        let cached = CachedMessage {
            id: msg.id,
            channel_id: msg.channel_id,
            guild_id: msg.guild_id,
            author_id: msg.author.id,
            author_name: msg.author.username.clone(),
            content: msg.content.clone(),
            timestamp: msg.timestamp.clone(),
            mentions: msg.mentions.iter().map(|u| u.id).collect(),
            mention_everyone: msg.mention_everyone,
            edit_history: Vec::new(),
            ever_mentioned_me: mentioned_me,
        };

        self.cache_order.push(msg.id);
        self.recent_cache.insert(msg.id, cached);
    }
}

impl Plugin for MessageLogger {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "MessageLogger",
            name: "MessageLogger",
            description: "Keeps deleted messages visible, detects ghost pings, logs edits, persists history across restarts, and defeats anti-message-logger wipers via proactive caching.",
            authors: &["RustCord"],
            vencord_equivalent: Some("MessageLoggerEnhanced"),
            default_enabled: true,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::select(
                "deleteStyle",
                "Deleted message style",
                "How deleted messages are shown.",
                "text",
                DELETE_STYLES,
            ),
            SettingDef::bool("logDeletes", "Log deleted messages", "Keep messages after they're deleted.", true),
            SettingDef::bool("logEdits", "Log edits", "Remember previous versions of edited messages.", true),
            SettingDef::bool("inlineEdits", "Show edits inline", "Show old versions above the message.", true),
            SettingDef::bool("detectGhostPing", "Detect Ghost Pings", "Detect and mark deleted messages that pinged you.", true),
            SettingDef::bool("antiLoggerProtection", "Anti-Logger Protection", "Cache all incoming messages to counter rapid-wipe and edit-before-delete exploits.", true),
            SettingDef::bool("persistLogs", "Persist Logs", "Persist logged deleted messages to disk across restarts.", true),
            SettingDef::bool("ignoreBots", "Ignore bots", "Don't log messages from bots.", false),
            SettingDef::bool("ignoreSelf", "Ignore yourself", "Don't log your own messages.", false),
            SettingDef::text("ignoreUsers", "Ignored users", "User IDs to ignore, comma separated.", "", false),
            SettingDef::text("ignoreChannels", "Ignored channels", "Channel IDs to ignore, comma separated.", "", false),
            SettingDef::text("ignoreGuilds", "Ignored servers", "Server IDs to ignore, comma separated.", "", false),
        ]
    }

    fn start(&mut self, cx: &Cx) {
        if cx.settings.bool("persistLogs") {
            self.load_logs();
        }
    }

    fn stop(&mut self, cx: &Cx) {
        if cx.settings.bool("persistLogs") {
            self.save_logs();
        }
    }

    fn message_create(&mut self, cx: &Cx, msg: &mut Message) {
        if cx.settings.bool("antiLoggerProtection") && !Self::ignored(cx, msg) {
            self.cache_message(msg, cx.me);
        }
    }

    fn message_update(&mut self, cx: &Cx, old: &Message, new: &mut Message) {
        new.meta.edits_inline = cx.settings.bool("inlineEdits");

        if cx.settings.bool("antiLoggerProtection") {
            if let Some(cached) = self.recent_cache.get_mut(&new.id) {
                cached.edit_history.push(PersistedEdit {
                    content: old.content.clone(),
                    timestamp: old
                        .edited_timestamp
                        .clone()
                        .or_else(|| Some(old.timestamp.clone())),
                });
                cached.content = new.content.clone();
                if cx.me.is_some()
                    && (new.mentions.iter().any(|u| Some(u.id) == cx.me) || new.mention_everyone)
                {
                    cached.ever_mentioned_me = true;
                }
            } else {
                self.cache_message(old, cx.me);
            }
        }

        if !cx.settings.bool("logEdits") || Self::ignored(cx, old) || old.content == new.content {
            return;
        }

        new.meta.edit_history.push(PastEdit {
            content: old.content.clone(),
            timestamp: old
                .edited_timestamp
                .clone()
                .or_else(|| Some(old.timestamp.clone())),
        });
    }

    fn message_delete(&mut self, cx: &Cx, msg: &mut Message) -> DeleteAction {
        if !cx.settings.bool("logDeletes") || msg.meta.pending || Self::ignored(cx, msg) {
            return DeleteAction::Remove;
        }
        let mut is_ghost_ping = cx.me.is_some()
            && (msg.mentions.iter().any(|u| Some(u.id) == cx.me) || msg.mention_everyone);

        // Anti-message logger mitigation: inspect cached historical state
        if let Some(cached) = self.recent_cache.get(&msg.id) {
            if cached.ever_mentioned_me {
                is_ghost_ping = true;
            }
            if msg.content.is_empty() || msg.content == "." || msg.content.trim().is_empty() {
                // Restore wiped content from earliest un-wiped cached revision
                let original = cached
                    .edit_history
                    .iter()
                    .map(|e| &e.content)
                    .find(|c| !c.trim().is_empty() && *c != ".")
                    .unwrap_or(&cached.content);
                msg.content = original.clone();
            }
            if msg.meta.edit_history.is_empty() && !cached.edit_history.is_empty() {
                msg.meta.edit_history = cached
                    .edit_history
                    .iter()
                    .map(|e| PastEdit {
                        content: e.content.clone(),
                        timestamp: e.timestamp.clone(),
                    })
                    .collect();
            }
        }

        if is_ghost_ping
            && cx.settings.bool("detectGhostPing")
            && !msg.content.starts_with("👻 [Ghost Ping]")
        {
            msg.content = format!("👻 [Ghost Ping] {}", msg.content);
        }

        msg.meta.deleted = true;
        msg.meta.deleted_style = if cx.settings.text("deleteStyle") == "overlay" {
            DeletedStyle::Overlay
        } else {
            DeletedStyle::Text
        };

        if cx.settings.bool("persistLogs") {
            self.persisted.push(PersistedMessage {
                id: msg.id,
                channel_id: msg.channel_id,
                guild_id: msg.guild_id,
                author_id: msg.author.id,
                author_name: msg.author.username.clone(),
                content: msg.content.clone(),
                timestamp: msg.timestamp.clone(),
                is_ghost_ping,
                edits: msg
                    .meta
                    .edit_history
                    .iter()
                    .map(|e| PersistedEdit {
                        content: e.content.clone(),
                        timestamp: e.timestamp.clone(),
                    })
                    .collect(),
            });
            self.save_logs();
        }

        DeleteAction::Keep
    }
    fn message_actions(&self, _cx: &Cx, msg: &Message) -> Vec<MessageAction> {
        let mut actions = Vec::new();
        if msg.meta.deleted {
            actions.push(MessageAction {
                id: "remove",
                label: "Remove deleted message".into(),
                danger: true,
            });
        }
        if !msg.meta.edit_history.is_empty() {
            actions.push(MessageAction {
                id: "clear-history",
                label: "Clear edit history".into(),
                danger: false,
            });
        }
        actions
    }

    fn run_message_action(&mut self, _cx: &Cx, action: &str, msg: &mut Message) -> ActionOutcome {
        match action {
            "remove" => ActionOutcome::RemoveMessage,
            "clear-history" => {
                msg.meta.edit_history.clear();
                ActionOutcome::Nothing
            }
            _ => ActionOutcome::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PluginSettings, SettingValue};

    fn msg(author: u64, content: &str) -> Message {
        let mut m = Message {
            id: Id(1),
            channel_id: Id(2),
            content: content.into(),
            ..Default::default()
        };
        m.author.id = Id(author);
        m.author.username = "test_user".into();
        m
    }

    fn settings() -> PluginSettings {
        PluginSettings::new(MessageLogger::default().settings(), Default::default())
    }

    #[test]
    fn keeps_deleted_messages() {
        let mut logger = MessageLogger::default();
        let s = settings();
        let cx = Cx {
            me: Some(Id(9)),
            settings: &s,
        };
        let mut m = msg(5, "hello");
        assert_eq!(logger.message_delete(&cx, &mut m), DeleteAction::Keep);
        assert!(m.meta.deleted);
    }

    #[test]
    fn detects_ghost_pings() {
        let mut logger = MessageLogger::default();
        let s = settings();
        let my_id = Id(42);
        let cx = Cx {
            me: Some(my_id),
            settings: &s,
        };
        let mut m = msg(5, "hey @you");
        m.mentions.push(User {
            id: my_id,
            username: "me".into(),
            ..Default::default()
        });

        assert_eq!(logger.message_delete(&cx, &mut m), DeleteAction::Keep);
        assert!(m.content.starts_with("👻 [Ghost Ping]"));
    }

    #[test]
    fn defeats_anti_logger_edit_ping_wipe() {
        // Exploit scenario: Attacker sends message pinging user, then edits it to "." removing mentions, then deletes it.
        let mut logger = MessageLogger::default();
        let s = settings();
        let my_id = Id(99);
        let cx = Cx {
            me: Some(my_id),
            settings: &s,
        };

        let mut initial_msg = msg(5, "hey secret ping @victim");
        initial_msg.id = Id(100);
        initial_msg.mentions.push(User {
            id: my_id,
            username: "victim".into(),
            ..Default::default()
        });

        // 1. Gateway message_create caches the original with mention
        logger.message_create(&cx, &mut initial_msg);

        // 2. Attacker edits message to "." removing mention
        let mut edited_msg = initial_msg.clone();
        edited_msg.content = ".".into();
        edited_msg.mentions.clear();
        logger.message_update(&cx, &initial_msg, &mut edited_msg);

        // 3. Attacker deletes the edited message
        let mut deleted_msg = edited_msg.clone();
        let action = logger.message_delete(&cx, &mut deleted_msg);

        assert_eq!(action, DeleteAction::Keep);
        // The original content and ghost-ping status are recovered from cache!
        assert!(deleted_msg.content.contains("👻 [Ghost Ping]"));
        assert!(deleted_msg.content.contains("hey secret ping"));
    }

    #[test]
    fn records_edit_history() {
        let mut logger = MessageLogger::default();
        let s = settings();
        let cx = Cx {
            me: Some(Id(9)),
            settings: &s,
        };
        let old = msg(5, "teh");
        let mut new = old.clone();
        new.content = "the".into();
        logger.message_update(&cx, &old, &mut new);
        assert_eq!(new.meta.edit_history.len(), 1);
        assert_eq!(new.meta.edit_history[0].content, "teh");
    }

    #[test]
    fn respects_ignore_lists() {
        let mut logger = MessageLogger::default();
        let mut s = settings();
        s.set("ignoreUsers", SettingValue::Text("5, 6".into()));
        let cx = Cx {
            me: Some(Id(9)),
            settings: &s,
        };
        let mut m = msg(5, "hello");
        assert_eq!(logger.message_delete(&cx, &mut m), DeleteAction::Remove);

        s.set("ignoreUsers", SettingValue::Text(String::new()));
        s.set("ignoreSelf", SettingValue::Bool(true));
        let cx = Cx {
            me: Some(Id(5)),
            settings: &s,
        };
        assert_eq!(logger.message_delete(&cx, &mut m), DeleteAction::Remove);
    }
}
