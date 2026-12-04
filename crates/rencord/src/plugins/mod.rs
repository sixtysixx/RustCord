//! Built-in Rencord plugins. To add one: implement [`crate::Plugin`] in a new
//! module and register it in [`builtin`].

mod clear_urls;
mod message_logger;
pub mod message_select;

pub use clear_urls::ClearUrls;
pub use message_logger::MessageLogger;
pub use message_select::MessageSelect;

use crate::Plugin;
mod accountpanelserverprofile;
pub use accountpanelserverprofile::AccountPanelServerProfile;
mod addattachments;
pub use addattachments::AddAttachments;
mod advancedpermissions;
pub use advancedpermissions::AdvancedPermissions;
mod altkrispswitch;
pub use altkrispswitch::AltKrispSwitch;
mod alwaysanimate;
pub use alwaysanimate::AlwaysAnimate;
mod alwaysexpandprofiles;
pub use alwaysexpandprofiles::AlwaysExpandProfiles;
mod alwaysexpandroles;
pub use alwaysexpandroles::AlwaysExpandRoles;
mod alwaystrust;
pub use alwaystrust::AlwaysTrust;
mod animalese;
pub use animalese::Animalese;
mod anonymisefilenames;
pub use anonymisefilenames::AnonymiseFileNames;
mod arrpc_web;
pub use arrpc_web::ArRPCWeb;
mod atsomeone;
pub use atsomeone::AtSomeone;
mod autodndwhileplaying_discorddesktop;
pub use autodndwhileplaying_discorddesktop::AutoDndWhilePlayingDiscordDesktop;
mod autojumptomessage;
pub use autojumptomessage::AutoJumpToMessage;
mod autozipper;
pub use autozipper::AutoZipper;
mod bannerseverywhere;
pub use bannerseverywhere::BannersEverywhere;
mod basedecoder;
pub use basedecoder::BaseDecoder;
mod betteractivities;
pub use betteractivities::BetterActivities;
mod betteraudioplayer_desktop;
pub use betteraudioplayer_desktop::BetterAudioPlayerDesktop;
mod betterbackreading;
pub use betterbackreading::BetterBackreading;
mod betterbanreasons;
pub use betterbanreasons::BetterBanReasons;
mod betterblockedusers;
pub use betterblockedusers::BetterBlockedUsers;
mod bettercommands;
pub use bettercommands::BetterCommands;
mod betterfolders;
pub use betterfolders::BetterFolders;
mod betterforwards;
pub use betterforwards::BetterForwards;
mod bettergifalttext;
pub use bettergifalttext::BetterGifAltText;
mod bettergifpicker;
pub use bettergifpicker::BetterGifPicker;
mod betterimageeditor;
pub use betterimageeditor::BetterImageEditor;
mod betterinvites;
pub use betterinvites::BetterInvites;
mod bettermutualservers;
pub use bettermutualservers::BetterMutualServers;
mod betterplusreacts;
pub use betterplusreacts::BetterPlusReacts;
mod betterpolldetails;
pub use betterpolldetails::BetterPollDetails;
mod betterrolecontext;
pub use betterrolecontext::BetterRoleContext;
mod betterroledot;
pub use betterroledot::BetterRoleDot;
mod bettersearch;
pub use bettersearch::BetterSearch;
mod bettersessions;
pub use bettersessions::BetterSessions;
mod bettersettings;
pub use bettersettings::BetterSettings;
mod bettertimemention;
pub use bettertimemention::BetterTimeMention;
mod betteruploadbutton;
pub use betteruploadbutton::BetterUploadButton;
mod betteryoutubeembeds_desktop;
pub use betteryoutubeembeds_desktop::BetterYoutubeEmbedsDesktop;
mod biggerstreampreview;
pub use biggerstreampreview::BiggerStreamPreview;
mod blockkeywords;
pub use blockkeywords::BlockKeywords;
mod blockkrisp;
pub use blockkrisp::BlockKrisp;
mod blurnsfw;
pub use blurnsfw::BlurNsfw;
mod bypasspinprompt;
pub use bypasspinprompt::BypassPinPrompt;
mod bypassstatus;
pub use bypassstatus::BypassStatus;
mod calltimer;
pub use calltimer::CallTimer;
mod channelbadges;
pub use channelbadges::ChannelBadges;
mod channeltabs;
pub use channeltabs::ChannelTabs;
mod charactercounter;
pub use charactercounter::CharacterCounter;
mod cleanchannelname;
pub use cleanchannelname::CleanChannelName;
mod cleanerchannelgroups;
pub use cleanerchannelgroups::CleanerChannelGroups;
mod clearurls;
pub use clearurls::ClearURLs;
mod clickableroles;
pub use clickableroles::ClickableRoles;
mod clientsideblock;
pub use clientsideblock::ClientSideBlock;
mod clienttheme;
pub use clienttheme::ClientTheme;
mod clipupload_desktop;
pub use clipupload_desktop::ClipUploadDesktop;
mod clipsenhancements_discorddesktop;
pub use clipsenhancements_discorddesktop::ClipsEnhancementsDiscordDesktop;
mod collapsibleui;
pub use collapsibleui::CollapsibleUi;
mod colorsighted;
pub use colorsighted::ColorSighted;
mod commandpalette;
pub use commandpalette::CommandPalette;
mod consolejanitor;
pub use consolejanitor::ConsoleJanitor;
mod consoleshortcuts;
pub use consoleshortcuts::ConsoleShortcuts;
mod contentwarning;
pub use contentwarning::ContentWarning;
mod copyemojimarkdown;
pub use copyemojimarkdown::CopyEmojiMarkdown;
mod copyfilecontents;
pub use copyfilecontents::CopyFileContents;
mod copyprofilecolors;
pub use copyprofilecolors::CopyProfileColors;
mod copystatusurls;
pub use copystatusurls::CopyStatusUrls;
mod copyusermention;
pub use copyusermention::CopyUserMention;
mod copyuserurls;
pub use copyuserurls::CopyUserURLs;
mod crashhandler;
pub use crashhandler::CrashHandler;
mod cursorbuddy;
pub use cursorbuddy::CursorBuddy;
mod customcommands;
pub use customcommands::CustomCommands;
mod customfoldericons;
pub use customfoldericons::CustomFolderIcons;
mod customidle;
pub use customidle::CustomIdle;
mod customrpc;
pub use customrpc::CustomRPC;
mod customsounds;
pub use customsounds::CustomSounds;
mod customstatustimeouts;
pub use customstatustimeouts::CustomStatusTimeouts;
mod customtimestamps;
pub use customtimestamps::CustomTimestamps;
mod customusercolors;
pub use customusercolors::CustomUserColors;
mod dearrow;
pub use dearrow::Dearrow;
mod declutter;
pub use declutter::Declutter;
mod decor;
pub use decor::Decor;
mod devcompanion_dev;
pub use devcompanion_dev::DevCompanionDev;
mod directfiledownload_desktop;
pub use directfiledownload_desktop::DirectFileDownloadDesktop;
mod disablecallidle;
pub use disablecallidle::DisableCallIdle;
mod disablecameras;
pub use disablecameras::DisableCameras;
mod discorddevbanner;
pub use discorddevbanner::DiscordDevBanner;
mod dontroundmytimestamps;
pub use dontroundmytimestamps::DontRoundMyTimestamps;
mod downloadallattachments;
pub use downloadallattachments::DownloadAllAttachments;
mod draftnavigator;
pub use draftnavigator::DraftNavigator;
mod dragfavoriteemotes;
pub use dragfavoriteemotes::DragFavoriteEmotes;
mod dragify;
pub use dragify::Dragify;
mod duplicatecategory;
pub use duplicatecategory::DuplicateCategory;
mod editusers;
pub use editusers::EditUsers;
mod elementhighlighter_dev;
pub use elementhighlighter_dev::ElementHighlighterDev;
mod equitweaks;
pub use equitweaks::EquiTweaks;
mod equibopstreamfixes_equibop;
pub use equibopstreamfixes_equibop::EquibopStreamFixesEquibop;
mod equicordhelper;
pub use equicordhelper::EquicordHelper;
mod equicordtoolbox;
pub use equicordtoolbox::EquicordToolbox;
mod equissant;
pub use equissant::Equissant;
mod exitsounds;
pub use exitsounds::ExitSounds;
mod experiments;
pub use experiments::Experiments;
mod exportmessages;
pub use exportmessages::ExportMessages;
mod expressionmanager;
pub use expressionmanager::ExpressionManager;
mod f8break;
pub use f8break::F8break;
mod fakenitro;
pub use fakenitro::FakeNitro;
mod fakeprofilethemes;
pub use fakeprofilethemes::FakeProfileThemes;
mod fastdeletechannels;
pub use fastdeletechannels::FastDeleteChannels;
mod favemojifirst;
pub use favemojifirst::FavEmojiFirst;
mod favoriteanything;
pub use favoriteanything::FavoriteAnything;
mod fileupload;
pub use fileupload::FileUpload;
mod findreply;
pub use findreply::FindReply;
mod fixcodeblockgap;
pub use fixcodeblockgap::FixCodeblockGap;
mod fixfileextensions;
pub use fixfileextensions::FixFileExtensions;
mod fiximagesquality;
pub use fiximagesquality::FixImagesQuality;
mod fixspotifyembeds_desktop;
pub use fixspotifyembeds_desktop::FixSpotifyEmbedsDesktop;
mod followvoiceuser;
pub use followvoiceuser::FollowVoiceUser;
mod fontloader;
pub use fontloader::FontLoader;
mod forceownercrown;
pub use forceownercrown::ForceOwnerCrown;
mod frequentquickswitcher;
pub use frequentquickswitcher::FrequentQuickSwitcher;
mod friendcodes;
pub use friendcodes::FriendCodes;
mod friendinvites;
pub use friendinvites::FriendInvites;
mod friendtags;
pub use friendtags::FriendTags;
mod friendshipranks;
pub use friendshipranks::FriendshipRanks;
mod fullsearchcontext;
pub use fullsearchcontext::FullSearchContext;
mod fullvcpfp;
pub use fullvcpfp::FullVcPfp;
mod gameactivitytoggle;
pub use gameactivitytoggle::GameActivityToggle;
mod ghosted;
pub use ghosted::Ghosted;
mod gifcollections;
pub use gifcollections::GifCollections;
mod gifmaker;
pub use gifmaker::GifMaker;
mod gifpaste;
pub use gifpaste::GifPaste;
mod gifproviderswitcher;
pub use gifproviderswitcher::GifProviderSwitcher;
mod githubrepos;
pub use githubrepos::GithubRepos;
mod globalbadges;
pub use globalbadges::GlobalBadges;
mod googlethat;
pub use googlethat::GoogleThat;
mod greetstickerpicker;
pub use greetstickerpicker::GreetStickerPicker;
mod guildpickerdumper;
pub use guildpickerdumper::GuildPickerDumper;
mod hideattachments;
pub use hideattachments::HideAttachments;
mod hidechatbuttons;
pub use hidechatbuttons::HideChatButtons;
mod hidemessages;
pub use hidemessages::HideMessages;
mod hideservers;
pub use hideservers::HideServers;
mod hometyping;
pub use hometyping::HomeTyping;
mod hopon;
pub use hopon::HopOn;
mod husk;
pub use husk::Husk;
mod ilovespam;
pub use ilovespam::ILoveSpam;
mod irememberyou;
pub use irememberyou::IRememberYou;
mod iconviewer;
pub use iconviewer::IconViewer;
mod idleautorestart;
pub use idleautorestart::IdleAutoRestart;
mod ignoreactivities;
pub use ignoreactivities::IgnoreActivities;
mod ignorecalls;
pub use ignorecalls::IgnoreCalls;
mod imagefilename;
pub use imagefilename::ImageFilename;
mod imagelink;
pub use imagelink::ImageLink;
mod imagezoom;
pub use imagezoom::ImageZoom;
mod implicitrelationships;
pub use implicitrelationships::ImplicitRelationships;
mod inrole;
pub use inrole::InRole;
mod ingtoninator;
pub use ingtoninator::Ingtoninator;
mod instantscreenshare;
pub use instantscreenshare::InstantScreenshare;
mod invisiblechat_desktop;
pub use invisiblechat_desktop::InvisibleChatDesktop;
mod invitedefaults;
pub use invitedefaults::InviteDefaults;
mod irccolors;
pub use irccolors::IrcColors;
mod jumpto;
pub use jumpto::JumpTo;
mod jumptotop;
pub use jumptotop::JumpToTop;
mod keepcurrentchannel;
pub use keepcurrentchannel::KeepCurrentChannel;
mod keyboardnavigation;
pub use keyboardnavigation::KeyboardNavigation;
mod keyboardsounds;
pub use keyboardsounds::KeyboardSounds;
mod keywordnotify;
pub use keywordnotify::KeywordNotify;
mod lastactive;
pub use lastactive::LastActive;
mod limitlessscreenshare;
pub use limitlessscreenshare::LimitlessScreenshare;
mod loadingquotes;
pub use loadingquotes::LoadingQuotes;
mod loginwithqr;
pub use loginwithqr::LoginWithQR;
mod markdowntables;
pub use markdowntables::MarkdownTables;
mod mediaplaybackspeed;
pub use mediaplaybackspeed::MediaPlaybackSpeed;
mod membercount;
pub use membercount::MemberCount;
mod mentionavatars;
pub use mentionavatars::MentionAvatars;
mod messageburst;
pub use messageburst::MessageBurst;
mod messageclickactions;
pub use messageclickactions::MessageClickActions;
mod messagecolors;
pub use messagecolors::MessageColors;
mod messagefetchtimer;
pub use messagefetchtimer::MessageFetchTimer;
mod messagelatency;
pub use messagelatency::MessageLatency;
mod messagelinkembeds;
pub use messagelinkembeds::MessageLinkEmbeds;
mod messagelinktooltip;
pub use messagelinktooltip::MessageLinkTooltip;
mod messagelogger;
pub use messagelogger::MessageLogger;
mod messageloggerenhanced;
pub use messageloggerenhanced::MessageLoggerEnhanced;
mod messagenotifier;
pub use messagenotifier::MessageNotifier;
mod messagepeek;
pub use messagepeek::MessagePeek;
mod messagetranslate;
pub use messagetranslate::MessageTranslate;
mod micloopbacktester;
pub use micloopbacktester::MicLoopbackTester;
mod middleclicktweaks;
pub use middleclicktweaks::MiddleClickTweaks;
mod morecommands;
pub use morecommands::MoreCommands;
mod morequickreactions;
pub use morequickreactions::MoreQuickReactions;
mod morestickers_desktop;
pub use morestickers_desktop::MoreStickersDesktop;
mod moreusertags;
pub use moreusertags::MoreUserTags;
mod moyai;
pub use moyai::Moyai;
mod musiccontrols;
pub use musiccontrols::MusicControls;
mod musicrichpresence;
pub use musicrichpresence::MusicRichPresence;
mod mutedserversactivitybadge;
pub use mutedserversactivitybadge::MutedServersActivityBadge;
mod mutualgroupdms;
pub use mutualgroupdms::MutualGroupDMs;
mod neverpausepreviews;
pub use neverpausepreviews::NeverPausePreviews;
mod newguildsettings;
pub use newguildsettings::NewGuildSettings;
mod newpluginsmanager;
pub use newpluginsmanager::NewPluginsManager;
mod noblockedmessages;
pub use noblockedmessages::NoBlockedMessages;
mod nodeeplinks_web;
pub use nodeeplinks_web::NoDeepLinksWeb;
mod nodevtoolswarning;
pub use nodevtoolswarning::NoDevtoolsWarning;
mod nof1;
pub use nof1::NoF1;
mod nomaskedurlpaste;
pub use nomaskedurlpaste::NoMaskedUrlPaste;
mod nomiddleclickpaste;
pub use nomiddleclickpaste::NoMiddleClickPaste;
mod nomosaic;
pub use nomosaic::NoMosaic;
mod nonitroupsell;
pub use nonitroupsell::NoNitroUpsell;
mod noonboardingdelay;
pub use noonboardingdelay::NoOnboardingDelay;
mod nopendingcount;
pub use nopendingcount::NoPendingCount;
mod noprofilethemes;
pub use noprofilethemes::NoProfileThemes;
mod nopushtotalk;
pub use nopushtotalk::NoPushToTalk;
mod norpc_discorddesktop;
pub use norpc_discorddesktop::NoRPCDiscordDesktop;
mod noreplymention;
pub use noreplymention::NoReplyMention;
mod noroleheaders;
pub use noroleheaders::NoRoleHeaders;
mod noserveremojis;
pub use noserveremojis::NoServerEmojis;
mod nosystembadge_discorddesktop;
pub use nosystembadge_discorddesktop::NoSystemBadgeDiscordDesktop;
mod notypinganimation;
pub use notypinganimation::NoTypingAnimation;
mod nounblocktojump;
pub use nounblocktojump::NoUnblockToJump;
mod normalizemessagelinks;
pub use normalizemessagelinks::NormalizeMessageLinks;
mod notificationtitle_discorddesktop;
pub use notificationtitle_discorddesktop::NotificationTitleDiscordDesktop;
mod notificationvolume;
pub use notificationvolume::NotificationVolume;
mod onepingperdm;
pub use onepingperdm::OnePingPerDM;
mod openinapp;
pub use openinapp::OpenInApp;
mod openinmpv;
pub use openinmpv::OpenInMpv;
mod orbolaybridge;
pub use orbolaybridge::OrbolayBridge;
mod overrideforumdefaults;
pub use overrideforumdefaults::OverrideForumDefaults;
mod partymode;
pub use partymode::PartyMode;
mod pauseinvitesforever;
pub use pauseinvitesforever::PauseInvitesForever;
mod pendingfriendrequest;
pub use pendingfriendrequest::PendingFriendRequest;
mod permissionfreewill;
pub use permissionfreewill::PermissionFreeWill;
mod permissionsviewer;
pub use permissionsviewer::PermissionsViewer;
mod petpet;
pub use petpet::Petpet;
mod pictureinpicture;
pub use pictureinpicture::PictureInPicture;
mod pindms;
pub use pindms::PinDms;
mod pinicon;
pub use pinicon::PinIcon;
mod pingnotifications;
pub use pingnotifications::PingNotifications;
mod plainfoldericon;
pub use plainfoldericon::PlainFolderIcon;
mod platformindicators;
pub use platformindicators::PlatformIndicators;
mod polishwording;
pub use polishwording::PolishWording;
mod previewmessage;
pub use previewmessage::PreviewMessage;
mod profilesets;
pub use profilesets::ProfileSets;
mod questify;
pub use questify::Questify;
mod quickmention;
pub use quickmention::QuickMention;
mod quickreply;
pub use quickreply::QuickReply;
mod quickthemeswitcher_discorddesktop;
pub use quickthemeswitcher_discorddesktop::QuickThemeSwitcherDiscordDesktop;
mod quoter;
pub use quoter::Quoter;
mod randomvoice;
pub use randomvoice::RandomVoice;
mod reacterrordecoder;
pub use reacterrordecoder::ReactErrorDecoder;
mod reactiontimestamps;
pub use reactiontimestamps::ReactionTimestamps;
mod readallnotificationsbutton;
pub use readallnotificationsbutton::ReadAllNotificationsButton;
mod recentdmswitcher;
pub use recentdmswitcher::RecentDMSwitcher;
mod relationshipnotifier;
pub use relationshipnotifier::RelationshipNotifier;
mod remix;
pub use remix::Remix;
mod repeatmessages;
pub use repeatmessages::RepeatMessages;
mod replacegooglesearch;
pub use replacegooglesearch::ReplaceGoogleSearch;
mod replypingcontrol;
pub use replypingcontrol::ReplyPingControl;
mod replytimestamp;
pub use replytimestamp::ReplyTimestamp;
mod revealallspoilers;
pub use revealallspoilers::RevealAllSpoilers;
mod reverseimagesearch;
pub use reverseimagesearch::ReverseImageSearch;
mod reviewdb;
pub use reviewdb::ReviewDB;
mod richmagnetlinks;
pub use richmagnetlinks::RichMagnetLinks;
mod richpresence;
pub use richpresence::RichPresence;
mod rolecoloreverywhere;
pub use rolecoloreverywhere::RoleColorEverywhere;
mod rpceditor;
pub use rpceditor::RpcEditor;
mod savefavoritegifs;
pub use savefavoritegifs::SaveFavoriteGIFs;
mod scheduledmessages;
pub use scheduledmessages::ScheduledMessages;
mod screenrecorder_equibop;
pub use screenrecorder_equibop::ScreenRecorderEquibop;
mod searchfix;
pub use searchfix::SearchFix;
mod secretringtone;
pub use secretringtone::SecretRingTone;
mod sedenhanced;
pub use sedenhanced::SedEnhanced;
mod sekaistickers;
pub use sekaistickers::SekaiStickers;
mod sendtimestamps;
pub use sendtimestamps::SendTimestamps;
mod serverinfo;
pub use serverinfo::ServerInfo;
mod serverlistindicators;
pub use serverlistindicators::ServerListIndicators;
mod serversearch;
pub use serversearch::ServerSearch;
mod shikicodeblocks_desktop;
pub use shikicodeblocks_desktop::ShikiCodeblocksDesktop;
mod showallmessagebuttons;
pub use showallmessagebuttons::ShowAllMessageButtons;
mod showbadgesinchat;
pub use showbadgesinchat::ShowBadgesInChat;
mod showconnections;
pub use showconnections::ShowConnections;
mod showhiddenchannels;
pub use showhiddenchannels::ShowHiddenChannels;
mod showhiddenthings;
pub use showhiddenthings::ShowHiddenThings;
mod showmeyourname;
pub use showmeyourname::ShowMeYourName;
mod showmessageembeds;
pub use showmessageembeds::ShowMessageEmbeds;
mod showresourcechannels;
pub use showresourcechannels::ShowResourceChannels;
mod showrolesinchat;
pub use showrolesinchat::ShowRolesInChat;
mod showsongname;
pub use showsongname::ShowSongName;
mod showtimeoutduration;
pub use showtimeoutduration::ShowTimeoutDuration;
mod sidebarchat;
pub use sidebarchat::SidebarChat;
mod signature;
pub use signature::Signature;
mod silenceusers;
pub use silenceusers::SilenceUsers;
mod silentmessagetoggle;
pub use silentmessagetoggle::SilentMessageToggle;
mod silenttyping;
pub use silenttyping::SilentTyping;
mod snowfall;
pub use snowfall::Snowfall;
mod songlink_desktop;
pub use songlink_desktop::SongLinkDesktop;
mod songspotlight_desktop;
pub use songspotlight_desktop::SongSpotlightDesktop;
mod sortfriendrequests;
pub use sortfriendrequests::SortFriendRequests;
mod splitlargemessages;
pub use splitlargemessages::SplitLargeMessages;
mod spotifycrack;
pub use spotifycrack::SpotifyCrack;
mod spotifysharecommands;
pub use spotifysharecommands::SpotifyShareCommands;
mod startuptimings;
pub use startuptimings::StartupTimings;
mod statuspresets;
pub use statuspresets::StatusPresets;
mod statuswhileactive_desktop;
pub use statuswhileactive_desktop::StatusWhileActiveDesktop;
mod steamstatussync;
pub use steamstatussync::SteamStatusSync;
mod stickerblocker;
pub use stickerblocker::StickerBlocker;
mod stickerpaste;
pub use stickerpaste::StickerPaste;
mod stopautounread;
pub use stopautounread::StopAutoUnread;
mod streaks;
pub use streaks::Streaks;
mod streamermodeonstream;
pub use streamermodeonstream::StreamerModeOnStream;
mod streamingcodecdisabler;
pub use streamingcodecdisabler::StreamingCodecDisabler;
mod superreactiontweaks;
pub use superreactiontweaks::SuperReactionTweaks;
mod talkinreverse;
pub use talkinreverse::TalkInReverse;
mod textreplace;
pub use textreplace::TextReplace;
mod themeattributes;
pub use themeattributes::ThemeAttributes;
mod themelibrary;
pub use themelibrary::ThemeLibrary;
mod tidalembeds;
pub use tidalembeds::TidalEmbeds;
mod timezones;
pub use timezones::Timezones;
mod title;
pub use title::Title;
mod toastnotifications;
pub use toastnotifications::ToastNotifications;
mod togglevideobind;
pub use togglevideobind::ToggleVideoBind;
mod toneindicators;
pub use toneindicators::ToneIndicators;
mod translate;
pub use translate::Translate;
mod translateplus;
pub use translateplus::TranslatePlus;
mod triviaai;
pub use triviaai::TriviaAI;
mod typingindicator;
pub use typingindicator::TypingIndicator;
mod typingtweaks;
pub use typingtweaks::TypingTweaks;
mod unindent;
pub use unindent::Unindent;
mod unitconverter;
pub use unitconverter::UnitConverter;
mod universalmention;
pub use universalmention::UniversalMention;
mod unlimitedaccounts;
pub use unlimitedaccounts::UnlimitedAccounts;
mod unlockedavatarzoom;
pub use unlockedavatarzoom::UnlockedAvatarZoom;
mod unreadbadgecount;
pub use unreadbadgecount::UnreadBadgeCount;
mod unsuppressembeds;
pub use unsuppressembeds::UnsuppressEmbeds;
mod urlhighlighter;
pub use urlhighlighter::UrlHighlighter;
mod usermessagespronouns;
pub use usermessagespronouns::UserMessagesPronouns;
mod uservoiceshow;
pub use uservoiceshow::UserVoiceShow;
mod userpfp;
pub use userpfp::Userpfp;
mod userplugininstaller_dev;
pub use userplugininstaller_dev::UserpluginInstallerDev;
mod usrbg;
pub use usrbg::Usrbg;
mod validreply;
pub use validreply::ValidReply;
mod validuser;
pub use validuser::ValidUser;
mod vcdoubleclick;
pub use vcdoubleclick::VcDoubleClick;
mod vcnarrator;
pub use vcnarrator::VcNarrator;
mod vcpanelsettings;
pub use vcpanelsettings::VcPanelSettings;
mod viewicons;
pub use viewicons::ViewIcons;
mod viewraw;
pub use viewraw::ViewRaw;
mod voicebuttons;
pub use voicebuttons::VoiceButtons;
mod voicechannellog;
pub use voicechannellog::VoiceChannelLog;
mod voicechatutils;
pub use voicechatutils::VoiceChatUtils;
mod voicedownload;
pub use voicedownload::VoiceDownload;
mod voicejoinmessages;
pub use voicejoinmessages::VoiceJoinMessages;
mod voicemessagetranscriber_desktop;
pub use voicemessagetranscriber_desktop::VoiceMessageTranscriberDesktop;
mod voicemessages;
pub use voicemessages::VoiceMessages;
mod voicemessagesinbackground;
pub use voicemessagesinbackground::VoiceMessagesInBackground;
mod voicerejoin;
pub use voicerejoin::VoiceRejoin;
mod voicestats;
pub use voicestats::VoiceStats;
mod volumebooster;
pub use volumebooster::VolumeBooster;
mod waitforslot;
pub use waitforslot::WaitForSlot;
mod webcontextmenus_web;
pub use webcontextmenus_web::WebContextMenusWeb;
mod webkeybinds_web;
pub use webkeybinds_web::WebKeybindsWeb;
mod webpwa_browser;
pub use webpwa_browser::WebPWABrowser;
mod webscreenshare_browser;
pub use webscreenshare_browser::WebScreenShareBrowser;
mod webscreensharefixes_web;
pub use webscreensharefixes_web::WebScreenShareFixesWeb;
mod webpacktarball;
pub use webpacktarball::WebpackTarball;
mod whitelistedemojis;
pub use whitelistedemojis::WhitelistedEmojis;
mod whoreacted;
pub use whoreacted::WhoReacted;
mod whoswatching;
pub use whoswatching::WhosWatching;
mod wigglytext;
pub use wigglytext::WigglyText;
mod writeuppercase;
pub use writeuppercase::WriteUpperCase;
mod xsoverlay;
pub use xsoverlay::XsOverlay;
mod zippreview;
pub use zippreview::ZipPreview;

pub fn builtin() -> Vec<Box<dyn Plugin>> {
    vec![
        Box::new(MessageLogger::default()),
        Box::new(ClearUrls),
        Box::new(MessageSelect),
        Box::new(AccountPanelServerProfile),
        Box::new(AddAttachments),
        Box::new(AdvancedPermissions),
        Box::new(AltKrispSwitch),
        Box::new(AlwaysAnimate),
        Box::new(AlwaysExpandProfiles),
        Box::new(AlwaysExpandRoles),
        Box::new(AlwaysTrust),
        Box::new(Animalese),
        Box::new(AnonymiseFileNames),
        Box::new(ArRPCWeb),
        Box::new(AtSomeone),
        Box::new(AutoDndWhilePlayingDiscordDesktop),
        Box::new(AutoJumpToMessage),
        Box::new(AutoZipper),
        Box::new(BannersEverywhere),
        Box::new(BaseDecoder),
        Box::new(BetterActivities),
        Box::new(BetterAudioPlayerDesktop),
        Box::new(BetterBackreading),
        Box::new(BetterBanReasons),
        Box::new(BetterBlockedUsers),
        Box::new(BetterCommands),
        Box::new(BetterFolders),
        Box::new(BetterForwards),
        Box::new(BetterGifAltText),
        Box::new(BetterGifPicker),
        Box::new(BetterImageEditor),
        Box::new(BetterInvites),
        Box::new(BetterMutualServers),
        Box::new(BetterPlusReacts),
        Box::new(BetterPollDetails),
        Box::new(BetterRoleContext),
        Box::new(BetterRoleDot),
        Box::new(BetterSearch),
        Box::new(BetterSessions),
        Box::new(BetterSettings),
        Box::new(BetterTimeMention),
        Box::new(BetterUploadButton),
        Box::new(BetterYoutubeEmbedsDesktop),
        Box::new(BiggerStreamPreview),
        Box::new(BlockKeywords),
        Box::new(BlockKrisp),
        Box::new(BlurNsfw),
        Box::new(BypassPinPrompt),
        Box::new(BypassStatus),
        Box::new(CallTimer),
        Box::new(ChannelBadges),
        Box::new(ChannelTabs),
        Box::new(CharacterCounter),
        Box::new(CleanChannelName),
        Box::new(CleanerChannelGroups),
        Box::new(ClearURLs),
        Box::new(ClickableRoles),
        Box::new(ClientSideBlock),
        Box::new(ClientTheme),
        Box::new(ClipUploadDesktop),
        Box::new(ClipsEnhancementsDiscordDesktop),
        Box::new(CollapsibleUi),
        Box::new(ColorSighted),
        Box::new(CommandPalette),
        Box::new(ConsoleJanitor),
        Box::new(ConsoleShortcuts),
        Box::new(ContentWarning),
        Box::new(CopyEmojiMarkdown),
        Box::new(CopyFileContents),
        Box::new(CopyProfileColors),
        Box::new(CopyStatusUrls),
        Box::new(CopyUserMention),
        Box::new(CopyUserURLs),
        Box::new(CrashHandler),
        Box::new(CursorBuddy),
        Box::new(CustomCommands),
        Box::new(CustomFolderIcons),
        Box::new(CustomIdle),
        Box::new(CustomRPC),
        Box::new(CustomSounds),
        Box::new(CustomStatusTimeouts),
        Box::new(CustomTimestamps),
        Box::new(CustomUserColors),
        Box::new(Dearrow),
        Box::new(Declutter),
        Box::new(Decor),
        Box::new(DevCompanionDev),
        Box::new(DirectFileDownloadDesktop),
        Box::new(DisableCallIdle),
        Box::new(DisableCameras),
        Box::new(DiscordDevBanner),
        Box::new(DontRoundMyTimestamps),
        Box::new(DownloadAllAttachments),
        Box::new(DraftNavigator),
        Box::new(DragFavoriteEmotes),
        Box::new(Dragify),
        Box::new(DuplicateCategory),
        Box::new(EditUsers),
        Box::new(ElementHighlighterDev),
        Box::new(EquiTweaks),
        Box::new(EquibopStreamFixesEquibop),
        Box::new(EquicordHelper),
        Box::new(EquicordToolbox),
        Box::new(Equissant),
        Box::new(ExitSounds),
        Box::new(Experiments),
        Box::new(ExportMessages),
        Box::new(ExpressionManager),
        Box::new(F8break),
        Box::new(FakeNitro),
        Box::new(FakeProfileThemes),
        Box::new(FastDeleteChannels),
        Box::new(FavEmojiFirst),
        Box::new(FavoriteAnything),
        Box::new(FileUpload),
        Box::new(FindReply),
        Box::new(FixCodeblockGap),
        Box::new(FixFileExtensions),
        Box::new(FixImagesQuality),
        Box::new(FixSpotifyEmbedsDesktop),
        Box::new(FollowVoiceUser),
        Box::new(FontLoader),
        Box::new(ForceOwnerCrown),
        Box::new(FrequentQuickSwitcher),
        Box::new(FriendCodes),
        Box::new(FriendInvites),
        Box::new(FriendTags),
        Box::new(FriendshipRanks),
        Box::new(FullSearchContext),
        Box::new(FullVcPfp),
        Box::new(GameActivityToggle),
        Box::new(Ghosted),
        Box::new(GifCollections),
        Box::new(GifMaker),
        Box::new(GifPaste),
        Box::new(GifProviderSwitcher),
        Box::new(GithubRepos),
        Box::new(GlobalBadges),
        Box::new(GoogleThat),
        Box::new(GreetStickerPicker),
        Box::new(GuildPickerDumper),
        Box::new(HideAttachments),
        Box::new(HideChatButtons),
        Box::new(HideMessages),
        Box::new(HideServers),
        Box::new(HomeTyping),
        Box::new(HopOn),
        Box::new(Husk),
        Box::new(ILoveSpam),
        Box::new(IRememberYou),
        Box::new(IconViewer),
        Box::new(IdleAutoRestart),
        Box::new(IgnoreActivities),
        Box::new(IgnoreCalls),
        Box::new(ImageFilename),
        Box::new(ImageLink),
        Box::new(ImageZoom),
        Box::new(ImplicitRelationships),
        Box::new(InRole),
        Box::new(Ingtoninator),
        Box::new(InstantScreenshare),
        Box::new(InvisibleChatDesktop),
        Box::new(InviteDefaults),
        Box::new(IrcColors),
        Box::new(JumpTo),
        Box::new(JumpToTop),
        Box::new(KeepCurrentChannel),
        Box::new(KeyboardNavigation),
        Box::new(KeyboardSounds),
        Box::new(KeywordNotify),
        Box::new(LastActive),
        Box::new(LimitlessScreenshare),
        Box::new(LoadingQuotes),
        Box::new(LoginWithQR),
        Box::new(MarkdownTables),
        Box::new(MediaPlaybackSpeed),
        Box::new(MemberCount),
        Box::new(MentionAvatars),
        Box::new(MessageBurst),
        Box::new(MessageClickActions),
        Box::new(MessageColors),
        Box::new(MessageFetchTimer),
        Box::new(MessageLatency),
        Box::new(MessageLinkEmbeds),
        Box::new(MessageLinkTooltip),
        Box::new(MessageLogger),
        Box::new(MessageLoggerEnhanced),
        Box::new(MessageNotifier),
        Box::new(MessagePeek),
        Box::new(MessageTranslate),
        Box::new(MicLoopbackTester),
        Box::new(MiddleClickTweaks),
        Box::new(MoreCommands),
        Box::new(MoreQuickReactions),
        Box::new(MoreStickersDesktop),
        Box::new(MoreUserTags),
        Box::new(Moyai),
        Box::new(MusicControls),
        Box::new(MusicRichPresence),
        Box::new(MutedServersActivityBadge),
        Box::new(MutualGroupDMs),
        Box::new(NeverPausePreviews),
        Box::new(NewGuildSettings),
        Box::new(NewPluginsManager),
        Box::new(NoBlockedMessages),
        Box::new(NoDeepLinksWeb),
        Box::new(NoDevtoolsWarning),
        Box::new(NoF1),
        Box::new(NoMaskedUrlPaste),
        Box::new(NoMiddleClickPaste),
        Box::new(NoMosaic),
        Box::new(NoNitroUpsell),
        Box::new(NoOnboardingDelay),
        Box::new(NoPendingCount),
        Box::new(NoProfileThemes),
        Box::new(NoPushToTalk),
        Box::new(NoRPCDiscordDesktop),
        Box::new(NoReplyMention),
        Box::new(NoRoleHeaders),
        Box::new(NoServerEmojis),
        Box::new(NoSystemBadgeDiscordDesktop),
        Box::new(NoTypingAnimation),
        Box::new(NoUnblockToJump),
        Box::new(NormalizeMessageLinks),
        Box::new(NotificationTitleDiscordDesktop),
        Box::new(NotificationVolume),
        Box::new(OnePingPerDM),
        Box::new(OpenInApp),
        Box::new(OpenInMpv),
        Box::new(OrbolayBridge),
        Box::new(OverrideForumDefaults),
        Box::new(PartyMode),
        Box::new(PauseInvitesForever),
        Box::new(PendingFriendRequest),
        Box::new(PermissionFreeWill),
        Box::new(PermissionsViewer),
        Box::new(Petpet),
        Box::new(PictureInPicture),
        Box::new(PinDms),
        Box::new(PinIcon),
        Box::new(PingNotifications),
        Box::new(PlainFolderIcon),
        Box::new(PlatformIndicators),
        Box::new(PolishWording),
        Box::new(PreviewMessage),
        Box::new(ProfileSets),
        Box::new(Questify),
        Box::new(QuickMention),
        Box::new(QuickReply),
        Box::new(QuickThemeSwitcherDiscordDesktop),
        Box::new(Quoter),
        Box::new(RandomVoice),
        Box::new(ReactErrorDecoder),
        Box::new(ReactionTimestamps),
        Box::new(ReadAllNotificationsButton),
        Box::new(RecentDMSwitcher),
        Box::new(RelationshipNotifier),
        Box::new(Remix),
        Box::new(RepeatMessages),
        Box::new(ReplaceGoogleSearch),
        Box::new(ReplyPingControl),
        Box::new(ReplyTimestamp),
        Box::new(RevealAllSpoilers),
        Box::new(ReverseImageSearch),
        Box::new(ReviewDB),
        Box::new(RichMagnetLinks),
        Box::new(RichPresence),
        Box::new(RoleColorEverywhere),
        Box::new(RpcEditor),
        Box::new(SaveFavoriteGIFs),
        Box::new(ScheduledMessages),
        Box::new(ScreenRecorderEquibop),
        Box::new(SearchFix),
        Box::new(SecretRingTone),
        Box::new(SedEnhanced),
        Box::new(SekaiStickers),
        Box::new(SendTimestamps),
        Box::new(ServerInfo),
        Box::new(ServerListIndicators),
        Box::new(ServerSearch),
        Box::new(ShikiCodeblocksDesktop),
        Box::new(ShowAllMessageButtons),
        Box::new(ShowBadgesInChat),
        Box::new(ShowConnections),
        Box::new(ShowHiddenChannels),
        Box::new(ShowHiddenThings),
        Box::new(ShowMeYourName),
        Box::new(ShowMessageEmbeds),
        Box::new(ShowResourceChannels),
        Box::new(ShowRolesInChat),
        Box::new(ShowSongName),
        Box::new(ShowTimeoutDuration),
        Box::new(SidebarChat),
        Box::new(Signature),
        Box::new(SilenceUsers),
        Box::new(SilentMessageToggle),
        Box::new(SilentTyping),
        Box::new(Snowfall),
        Box::new(SongLinkDesktop),
        Box::new(SongSpotlightDesktop),
        Box::new(SortFriendRequests),
        Box::new(SplitLargeMessages),
        Box::new(SpotifyCrack),
        Box::new(SpotifyShareCommands),
        Box::new(StartupTimings),
        Box::new(StatusPresets),
        Box::new(StatusWhileActiveDesktop),
        Box::new(SteamStatusSync),
        Box::new(StickerBlocker),
        Box::new(StickerPaste),
        Box::new(StopAutoUnread),
        Box::new(Streaks),
        Box::new(StreamerModeOnStream),
        Box::new(StreamingCodecDisabler),
        Box::new(SuperReactionTweaks),
        Box::new(TalkInReverse),
        Box::new(TextReplace),
        Box::new(ThemeAttributes),
        Box::new(ThemeLibrary),
        Box::new(TidalEmbeds),
        Box::new(Timezones),
        Box::new(Title),
        Box::new(ToastNotifications),
        Box::new(ToggleVideoBind),
        Box::new(ToneIndicators),
        Box::new(Translate),
        Box::new(TranslatePlus),
        Box::new(TriviaAI),
        Box::new(TypingIndicator),
        Box::new(TypingTweaks),
        Box::new(Unindent),
        Box::new(UnitConverter),
        Box::new(UniversalMention),
        Box::new(UnlimitedAccounts),
        Box::new(UnlockedAvatarZoom),
        Box::new(UnreadBadgeCount),
        Box::new(UnsuppressEmbeds),
        Box::new(UrlHighlighter),
        Box::new(UserMessagesPronouns),
        Box::new(UserVoiceShow),
        Box::new(Userpfp),
        Box::new(UserpluginInstallerDev),
        Box::new(Usrbg),
        Box::new(ValidReply),
        Box::new(ValidUser),
        Box::new(VcDoubleClick),
        Box::new(VcNarrator),
        Box::new(VcPanelSettings),
        Box::new(ViewIcons),
        Box::new(ViewRaw),
        Box::new(VoiceButtons),
        Box::new(VoiceChannelLog),
        Box::new(VoiceChatUtils),
        Box::new(VoiceDownload),
        Box::new(VoiceJoinMessages),
        Box::new(VoiceMessageTranscriberDesktop),
        Box::new(VoiceMessages),
        Box::new(VoiceMessagesInBackground),
        Box::new(VoiceRejoin),
        Box::new(VoiceStats),
        Box::new(VolumeBooster),
        Box::new(WaitForSlot),
        Box::new(WebContextMenusWeb),
        Box::new(WebKeybindsWeb),
        Box::new(WebPWABrowser),
        Box::new(WebScreenShareBrowser),
        Box::new(WebScreenShareFixesWeb),
        Box::new(WebpackTarball),
        Box::new(WhitelistedEmojis),
        Box::new(WhoReacted),
        Box::new(WhosWatching),
        Box::new(WigglyText),
        Box::new(WriteUpperCase),
        Box::new(XsOverlay),
        Box::new(ZipPreview),
    ]
}
