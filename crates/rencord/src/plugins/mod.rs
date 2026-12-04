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
mod addattachments;
mod advancedpermissions;
mod altkrispswitch;
mod alwaysanimate;
mod alwaysexpandprofiles;
mod alwaysexpandroles;
mod alwaystrust;
mod animalese;
mod anonymisefilenames;
mod arrpc_web;
mod atsomeone;
mod autodndwhileplaying_discorddesktop;
mod autojumptomessage;
mod autozipper;
mod bannerseverywhere;
mod basedecoder;
mod betteractivities;
mod betteraudioplayer_desktop;
mod betterbackreading;
mod betterbanreasons;
mod betterblockedusers;
mod bettercommands;
mod betterfolders;
mod betterforwards;
mod bettergifalttext;
mod bettergifpicker;
mod betterimageeditor;
mod betterinvites;
mod bettermutualservers;
mod betterplusreacts;
mod betterpolldetails;
mod betterrolecontext;
mod betterroledot;
mod bettersearch;
mod bettersessions;
mod bettersettings;
mod bettertimemention;
mod betteruploadbutton;
mod betteryoutubeembeds_desktop;
mod biggerstreampreview;
mod blockkeywords;
mod blockkrisp;
mod blurnsfw;
mod bypasspinprompt;
mod bypassstatus;
mod calltimer;
mod channelbadges;
mod channeltabs;
mod charactercounter;
mod cleanchannelname;
mod cleanerchannelgroups;
mod clearurls;
mod clickableroles;
mod clientsideblock;
mod clienttheme;
mod clipupload_desktop;
mod clipsenhancements_discorddesktop;
mod collapsibleui;
mod colorsighted;
mod commandpalette;
mod consolejanitor;
mod consoleshortcuts;
mod contentwarning;
mod copyemojimarkdown;
mod copyfilecontents;
mod copyprofilecolors;
mod copystatusurls;
mod copyusermention;
mod copyuserurls;
mod crashhandler;
mod cursorbuddy;
mod customcommands;
mod customfoldericons;
mod customidle;
mod customrpc;
mod customsounds;
mod customstatustimeouts;
mod customtimestamps;
mod customusercolors;
mod dearrow;
mod declutter;
mod decor;
mod devcompanion_dev;
mod directfiledownload_desktop;
mod disablecallidle;
mod disablecameras;
mod discorddevbanner;
mod dontroundmytimestamps;
mod downloadallattachments;
mod draftnavigator;
mod dragfavoriteemotes;
mod dragify;
mod duplicatecategory;
mod editusers;
mod elementhighlighter_dev;
mod equitweaks;
mod equibopstreamfixes_equibop;
mod equicordhelper;
mod equicordtoolbox;
mod equissant;
mod exitsounds;
mod experiments;
mod exportmessages;
mod expressionmanager;
mod f8break;
mod fakenitro;
mod fakeprofilethemes;
mod fastdeletechannels;
mod favemojifirst;
mod favoriteanything;
mod fileupload;
mod findreply;
mod fixcodeblockgap;
mod fixfileextensions;
mod fiximagesquality;
mod fixspotifyembeds_desktop;
mod followvoiceuser;
mod fontloader;
mod forceownercrown;
mod frequentquickswitcher;
mod friendcodes;
mod friendinvites;
mod friendtags;
mod friendshipranks;
mod fullsearchcontext;
mod fullvcpfp;
mod gameactivitytoggle;
mod ghosted;
mod gifcollections;
mod gifmaker;
mod gifpaste;
mod gifproviderswitcher;
mod githubrepos;
mod globalbadges;
mod googlethat;
mod greetstickerpicker;
mod guildpickerdumper;
mod hideattachments;
mod hidechatbuttons;
mod hidemessages;
mod hideservers;
mod hometyping;
mod hopon;
mod husk;
mod ilovespam;
mod irememberyou;
mod iconviewer;
mod idleautorestart;
mod ignoreactivities;
mod ignorecalls;
mod imagefilename;
mod imagelink;
mod imagezoom;
mod implicitrelationships;
mod inrole;
mod ingtoninator;
mod instantscreenshare;
mod invisiblechat_desktop;
mod invitedefaults;
mod irccolors;
mod jumpto;
mod jumptotop;
mod keepcurrentchannel;
mod keyboardnavigation;
mod keyboardsounds;
mod keywordnotify;
mod lastactive;
mod limitlessscreenshare;
mod loadingquotes;
mod loginwithqr;
mod markdowntables;
mod mediaplaybackspeed;
mod membercount;
mod mentionavatars;
mod messageburst;
mod messageclickactions;
mod messagecolors;
mod messagefetchtimer;
mod messagelatency;
mod messagelinkembeds;
mod messagelinktooltip;
mod messagelogger;
mod messageloggerenhanced;
mod messagenotifier;
mod messagepeek;
mod messagetranslate;
mod micloopbacktester;
mod middleclicktweaks;
mod morecommands;
mod morequickreactions;
mod morestickers_desktop;
mod moreusertags;
mod moyai;
mod musiccontrols;
mod musicrichpresence;
mod mutedserversactivitybadge;
mod mutualgroupdms;
mod neverpausepreviews;
mod newguildsettings;
mod newpluginsmanager;
mod noblockedmessages;
mod nodeeplinks_web;
mod nodevtoolswarning;
mod nof1;
mod nomaskedurlpaste;
mod nomiddleclickpaste;
mod nomosaic;
mod nonitroupsell;
mod noonboardingdelay;
mod nopendingcount;
mod noprofilethemes;
mod nopushtotalk;
mod norpc_discorddesktop;
mod noreplymention;
mod noroleheaders;
mod noserveremojis;
mod nosystembadge_discorddesktop;
mod notypinganimation;
mod nounblocktojump;
mod normalizemessagelinks;
mod notificationtitle_discorddesktop;
mod notificationvolume;
mod onepingperdm;
mod openinapp;
mod openinmpv;
mod orbolaybridge;
mod overrideforumdefaults;
mod partymode;
mod pauseinvitesforever;
mod pendingfriendrequest;
mod permissionfreewill;
mod permissionsviewer;
mod petpet;
mod pictureinpicture;
mod pindms;
mod pinicon;
mod pingnotifications;
mod plainfoldericon;
mod platformindicators;
mod polishwording;
mod previewmessage;
mod profilesets;
mod questify;
mod quickmention;
mod quickreply;
mod quickthemeswitcher_discorddesktop;
mod quoter;
mod randomvoice;
mod reacterrordecoder;
mod reactiontimestamps;
mod readallnotificationsbutton;
mod recentdmswitcher;
mod relationshipnotifier;
mod remix;
mod repeatmessages;
mod replacegooglesearch;
mod replypingcontrol;
mod replytimestamp;
mod revealallspoilers;
mod reverseimagesearch;
mod reviewdb;
mod richmagnetlinks;
mod richpresence;
mod rolecoloreverywhere;
mod rpceditor;
mod savefavoritegifs;
mod scheduledmessages;
mod screenrecorder_equibop;
mod searchfix;
mod secretringtone;
mod sedenhanced;
mod sekaistickers;
mod sendtimestamps;
mod serverinfo;
mod serverlistindicators;
mod serversearch;
mod shikicodeblocks_desktop;
mod showallmessagebuttons;
mod showbadgesinchat;
mod showconnections;
mod showhiddenchannels;
mod showhiddenthings;
mod showmeyourname;
mod showmessageembeds;
mod showresourcechannels;
mod showrolesinchat;
mod showsongname;
mod showtimeoutduration;
mod sidebarchat;
mod signature;
mod silenceusers;
mod silentmessagetoggle;
mod silenttyping;
mod snowfall;
mod songlink_desktop;
mod songspotlight_desktop;
mod sortfriendrequests;
mod splitlargemessages;
mod spotifycrack;
mod spotifysharecommands;
mod startuptimings;
mod statuspresets;
mod statuswhileactive_desktop;
mod steamstatussync;
mod stickerblocker;
mod stickerpaste;
mod stopautounread;
mod streaks;
mod streamermodeonstream;
mod streamingcodecdisabler;
mod superreactiontweaks;
mod talkinreverse;
mod textreplace;
mod themeattributes;
mod themelibrary;
mod tidalembeds;
mod timezones;
mod title;
mod toastnotifications;
mod togglevideobind;
mod toneindicators;
mod translate;
mod translateplus;
mod triviaai;
mod typingindicator;
mod typingtweaks;
mod unindent;
mod unitconverter;
mod universalmention;
mod unlimitedaccounts;
mod unlockedavatarzoom;
mod unreadbadgecount;
mod unsuppressembeds;
mod urlhighlighter;
mod usermessagespronouns;
mod uservoiceshow;
mod userpfp;
mod userplugininstaller_dev;
mod usrbg;
mod validreply;
mod validuser;
mod vcdoubleclick;
mod vcnarrator;
mod vcpanelsettings;
mod viewicons;
mod viewraw;
mod voicebuttons;
mod voicechannellog;
mod voicechatutils;
mod voicedownload;
mod voicejoinmessages;
mod voicemessagetranscriber_desktop;
mod voicemessages;
mod voicemessagesinbackground;
mod voicerejoin;
mod voicestats;
mod volumebooster;
mod waitforslot;
mod webcontextmenus_web;
mod webkeybinds_web;
mod webpwa_browser;
mod webscreenshare_browser;
mod webscreensharefixes_web;
mod webpacktarball;
mod whitelistedemojis;
mod whoreacted;
mod whoswatching;
mod wigglytext;
mod writeuppercase;
mod xsoverlay;
mod zippreview;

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
