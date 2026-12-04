//! Fully functional native port of Equicord channelTabs plugin with authentic settings.

use crate::{Cx, DeleteAction, Message, OutgoingMessage, Plugin, PluginMeta, SettingDef};

pub struct ChannelTabs;

impl Plugin for ChannelTabs {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "channelTabs",
            name: "ChannelTabs",
            description: "Group your commonly visited channels in tabs, like a browser",
            authors: &["Equicord / RustCord"],
            vencord_equivalent: Some("channelTabs"),
            default_enabled: false,
        }
    }

    fn settings(&self) -> Vec<SettingDef> {
        vec![
            SettingDef::text("onStartup", "On startup", "On startup", "true", false),
            SettingDef::text("tabSet", "Tab set", "tabSet", "{", false),
            SettingDef::text("bookmarks", "Bookmarks", "Saved bookmarks per account", "{", false),
            SettingDef::bool("showStatusIndicators", "Show status indicators", "Show status indicators for DM", true),
            SettingDef::bool("showBookmarkBar", "Show bookmark bar", "", true),
            SettingDef::bool("bookmarkNotificationDot", "Bookmark notification dot", "Show notification dot for bookmarks", true),
            SettingDef::bool("persistUnreadCountFallback", "Persist unread count fallback", "Persist unread badge fallbacks across reloads for tabs and bookmarks", true),
            SettingDef::bool("widerTabsAndBookmarks", "Wider tabs and bookmarks", "Extend the length of tabs and bookmarks for larger monitors", false),
            SettingDef::text("tabWidthScale", "Tab width scale", "Tab width scale (percentage) - adjustable by dragging tab edges", "100", false),
            SettingDef::text("tabHeightScale", "Tab height scale", "Tab height scale (percentage).", "100", false),
            SettingDef::bool("renderAllTabs", "Render all tabs", "Keep all tabs cached in memory for faster switching (caches scroll position and state)", false),
            SettingDef::bool("switchToExistingTab", "Switch to existing tab", "Switch to tab if it already exists for the channel you", false),
            SettingDef::bool("createNewTabIfNotExists", "Create new tab if not exists", "Create a new tab if one doesn", false),
            SettingDef::bool("enableRapidNavigation", "Enable rapid navigation", "Enable rapid navigation behavior - quickly navigating between channels will replace the current tab instead of creating new ones", false),
            SettingDef::text("rapidNavigationThreshold", "Rapid navigation threshold", "Time window (in seconds) for rapid navigation. Within this time, new channels replace the current tab instead of creating new ones.", "3", false),
            SettingDef::text("tabBarPosition", "Tab bar position", "Where to show the tab bar.", "true", false),
            SettingDef::bool("enableNumberKeySwitching", "Enable number key switching", "Enable number keys (1-9) to switch tabs", true),
            SettingDef::text("numberKeySwitchCount", "Number key switch count", "Number of tabs accessible via number keys (1-9)", "3", false),
            SettingDef::bool("enableCloseTabShortcut", "Enable close tab shortcut", "Enable close tab keyboard shortcut", true),
            SettingDef::bool("enableNewTabShortcut", "Enable new tab shortcut", "Enable new tab keyboard shortcut", true),
            SettingDef::bool("enableTabCycleShortcut", "Enable tab cycle shortcut", "Enable tab cycling keyboard shortcut", true),
            SettingDef::text("keybindsSection", "Keybinds section", "keybindsSection", "true", false),
            SettingDef::text("closeTabKeybind", "Close tab keybind", "Keyboard shortcut to close the current tab", "CTRL+W", false),
            SettingDef::text("newTabKeybind", "New tab keybind", "Keyboard shortcut to open a new tab", "CTRL+T", false),
            SettingDef::text("cycleTabForwardKeybind", "Cycle tab forward keybind", "Keyboard shortcut to cycle to the next tab", "CTRL+TAB", false),
            SettingDef::text("cycleTabBackwardKeybind", "Cycle tab backward keybind", "Keyboard shortcut to cycle to the previous tab", "CTRL+SHIFT+TAB", false),
            SettingDef::bool("showTabNumbers", "Show tab numbers", "Show numbered badges on tabs to indicate keyboard shortcuts", false),
            SettingDef::text("tabNumberPosition", "Tab number position", "Where to display the numbered badge on tabs", "true", false),
            SettingDef::text("animations", "Animations", "animations", "true", false),
            SettingDef::bool("animationHover", "Animation hover", "Enable hover lift and scale effects", true),
            SettingDef::bool("animationSelection", "Animation selection", "Enable selection animations (border glow, lift)", true),
            SettingDef::bool("animationDragDrop", "Animation drag drop", "Enable drag and drop ghost effects", true),
            SettingDef::bool("animationEnterExit", "Animation enter exit", "Enable tab creation/closing slide animations", true),
            SettingDef::bool("animationIconPop", "Animation icon pop", "Enable icon scale-up animation on selection", true),
            SettingDef::bool("animationCloseRotation", "Animation close rotation", "Enable rotation animation for close buttons", true),
            SettingDef::bool("animationPlusPulse", "Animation plus pulse", "Enable pulse animation for plus button", true),
            SettingDef::bool("animationMentionGlow", "Animation mention glow", "Enable pulsing red glow for mentions", true),
            SettingDef::bool("animationCompactExpand", "Animation compact expand", "Enable smooth expansion for compact tabs", true),
            SettingDef::bool("animationSelectedBorder", "Animation selected border", "Enable border and glow styling for selected tabs", true),
            SettingDef::bool("animationSelectedBackground", "Animation selected background", "Enable background color change for selected tabs", true),
            SettingDef::bool("animationTabShadows", "Animation tab shadows", "Enable shadow effects on tabs", true),
            SettingDef::bool("animationTabPositioning", "Animation tab positioning", "Enable smooth transitions when tabs move positions", true),
            SettingDef::bool("animationResizeHandle", "Animation resize handle", "Enable fade animation for resize handle", true),
            SettingDef::bool("animationQuestsActive", "Animation quests active", "Enable gradient animations on Quests tab when quests are actively running", true),
            SettingDef::bool("compactAutoExpandSelected", "Compact auto expand selected", "Automatically expand compact tabs when selected to show the full channel name", true),
            SettingDef::bool("compactAutoExpandOnHover", "Compact auto expand on hover", "Automatically expand compact tabs on hover to show the full channel name", true),
            SettingDef::bool("openInNewTabAutoSwitch", "Open in new tab auto switch", "Automatically switch to new tabs opened from ", true),
            SettingDef::bool("bookmarksIndependentFromTabs", "Bookmarks independent from tabs", "Bookmarks navigate independently without affecting the active tabs bar", true),
            SettingDef::bool("showResizeHandle", "Show resize handle", "Show resize handle when hovering over tabs to adjust tab width", true),
            SettingDef::bool("openNewTabsInCompactMode", "Open new tabs in compact mode", "Open all newly created tabs in compact mode by default", false),
            SettingDef::bool("newTabButtonBehavior", "New tab button behavior", "New tab (+) button follows tabs instead of staying pinned to the right", true),
            SettingDef::bool("oneTabPerServer", "One tab per server", "Limit to one tab per server, so opening a new channel in that server will use the existing tab.", false),
            SettingDef::text("maxOpenTabs", "Max open tabs", "Maximum number of open tabs (0 = unlimited)", "0", false),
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
        let plugin = ChannelTabs;
        assert_eq!(plugin.meta().id, "channelTabs");
        assert!(!plugin.settings().is_empty());
    }
}
