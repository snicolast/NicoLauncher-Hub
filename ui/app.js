// NicoLauncher interface. Everything that touches the disk or the network is
// in the Rust side (src-tauri, crates/hub-core); this file only shows state
// and sends the user's choices.
'use strict';

const T = window.__TAURI__;
const invoke = T.core.invoke;

const STR = {
  en: {
    all_games: "All games →",
    latest: "Back to latest ↑",
    all_systems: "All",
    list_mode: "List",
    cover_mode: "Covers",
    one_change: "1 change",
    many_changes: "{n} changes",
    fold_news: "Collapse news for {name}",
    unfold_news: "Expand news for {name}",
    engine_first: "{name} is the first game to use the Nico Engine renderer.",
    first_short: "First to use the Nico Engine renderer",
    engine_count: "{n} of {total} games use the shared renderer.",
    why: "Arcade boards are getting harder to find. Even PC games from the late ’90s can be difficult to run on modern hardware.",
    method: "Nico uses static recompilation to turn the original game code into native PC applications. The aim is to preserve the gameplay, logic and timing you remember, with optional enhancements like widescreen and modern controls.",
    shared: "What started as a handful of individual recompilations is growing into Nico Engine. The long-term goal is for every game to share the same graphics, audio and input systems while keeping its own behaviour.",
    one_engine: "One engine. Many games.",
    goal: "The goal",
    map_future: "With a shared renderer, a graphics improvement made for one game could benefit the entire catalogue.",
    inside: "Inside Nico Engine",
    beyond: "Beyond preservation",
    build_stage: "What if you could build a new stage for The Lost World almost 30 years after its arcade debut?",
    editor_today: "That’s one of the ideas behind Nico Engine. Today, the editor lets us inspect the 3D models that make up a single frame while the game is running.",
    editor_future: "It’s still a development tool. One day, we’d like players to use it to build levels, modify existing environments and share their own creations.",
    editor_caption: "The Lost World · Nico Engine editor",
    enlarge: "Enlarge", film_all: 'All {n}',
    explore: "Explore {name} →",
    process: "How it works",
    copy_step: "Your copy",
    copy_text: "Start with your own arcade ROM or PC game files.",
    code_text: "Nico translates the original CPU code into C++ once.",
    build_step: "Local build",
    build_text: "NicoLauncher builds the game on your PC and keeps it up to date.",
    native_step: "Native execution",
    native_text: "The game runs directly on your PC. No emulator runs while you play.",
    always: "Free. Open source. Always.",
    free_text: "Nico is an independent, non-commercial preservation project. We distribute no game data. There are no subscriptions, ads or paid features.",
    free_support: "Everything is free. Optional donations help keep development going.",
    official: "Would you like to bring your classic 3D games back to PC? We’d love to talk about an official release built from your original code, with your team in control.",
    project_details: "Project details and principles",
    creator: "Creator of NicoLauncher and Nico Engine. Original recompilations and Windows versions.",
    contributors: "Contributors",
    projects: "Projects",
    thanks: "Thanks to everyone who tests a build, reports a bug or shares a memory of playing these games.",
    launcher_source: "Launcher source ↗",
    project_rules: "License and project rules",
    write: "New message",
    get_in_touch: "Get in touch",
    more_story: "Read more",
    less_story: "Show less",
    return_page: "Back",
    no_messages: "No messages yet.",
    nav_library: 'Library', nav_settings: 'Settings', nav_credits: 'Credits',
    refresh: 'Refresh', lib_sub: '{n} projects · {ready} ready to play',
    linux_preview: 'Linux beta',
    linux_update_input: 'Your game still runs. To update it, select {file} again in the game settings.',
    linux_help: 'Download the source and select your arcade ZIP for SR2, TLW, SWT or VC2, or your installed GOG copy for Nico SB. Build runs locally. Play uses Proton through umu-run.',
    linux_gog: 'Select SpeedBusters.exe in your original GOG installation, next to DataBin. Keep that folder in place for Play. The launcher builds Nico SB in a separate folder.',
    linux_gog_ready: 'GOG installation selected. Build checks the original files and compiles Nico SB locally. Keep the GOG folder available when playing.',
    linux_gog_selected: 'GOG installation selected',
    linux_zip: 'Select your own {file}. Only the path is saved. You can come back later without downloading the source again.',
    linux_selected: 'ZIP selected',
    linux_link: 'Add source folder shortcut to desktop',
    linux_download: 'Download source',
    linux_task: 'Downloading {name} source',
    linux_ready: 'ZIP selected. Build downloads the tools (about 209 MiB) and game dependencies, then extracts your ZIP locally.',
    linux_built: 'Play uses umu-run. The first launch may download Proton and the Steam runtime. This can take several minutes.',
    linux_missing: 'Install umu-launcher so umu-run is available in PATH or ~/.local/bin. Then press Play again.',
    linux_starting: 'Starting {name} with Proton. First launch can take several minutes.',
    linux_failed: 'The game could not run with Proton. Check the log in the game folder.',
    linux_rebuild: 'ZIP selected. Choose Rebuild game in settings to use it.',
    first_run_title: 'Welcome', about: 'About', screenshots: 'Screenshots', language_help: 'The language of the launcher.',
    credits_projects: 'Projects and credits', show_log: 'Show log', hide_log: 'Hide log',
    first_run: 'Choose the folder where projects will be installed. Each one gets a folder of its own inside it.',
    root_gone_title: 'The install folder is not there', root_gone: '{path} was not found: it was deleted or moved, or its drive is not connected. Choose the folder where projects will be installed.',
    choose_folder: 'Choose folder',
    bad_folder: '{path} has [ ] or ; in its name, and the build tools cannot work in a folder like that. Choose a folder without them (Settings, Install folder).',
    st_not_installed: 'Not installed', st_needs_input: 'Needs your own file',
    st_needs_build: 'Ready to build', st_ready: 'Ready', st_busy: 'Working...', st_playing: 'Playing now',
    do_playing: 'Playing', playing_hint: '{name} is open. Close it to play again, update or change it.',
    update_available: 'Update available', update_unfinished: 'Update not finished',
    unfinished_note: 'The last update did not finish, so {name} is still the previous version. Press Update to finish it.',
    do_install: 'Install', do_choose: 'Choose {file}', choose_title: 'Choose your own copy of {file}',
    ask_title: '{name} needs your own file',
    ask_lead: 'The game is built on this PC from your own copy of {file}. This is what happens next:',
    ask_1: 'A window opens to find {file} on your disk. Choose it.',
    ask_2: 'The launcher reads it and builds the game. It takes several minutes, and the first time it also downloads the build tools.',
    ask_3: 'When it ends, the button turns into Play.',
    ask_go: 'Choose the file', ask_later: 'Not now', ask_cancel: 'Cancel the install', install_cancelled: 'Install of {name} cancelled. What had been downloaded was removed.', do_build: 'Build', do_play: 'Play',
    do_update: 'Update',
    shortcut_done: 'Shortcut to {name} added to your desktop.',
    rename_title: 'Rename', rename_label: 'Name', rename_save: 'Save',
    rename_lead: 'Give it the name you like: the launcher shows it everywhere, and new desktop shortcuts use it. The game and its folder do not change.',
    rename_hint: 'Leave it empty to go back to {name}.', renamed: 'Now called {name}.',
    rename_text: 'Show this name instead of the logo',
    m_text_title: 'Show name instead of logo', m_logo: 'Show logo instead of name',
    m_artwork: 'Change artwork…', art_title: 'Artwork', art_save: 'Save', art_saved: 'Artwork saved.',
    art_cover: 'Cover', art_bg: 'Background', art_logo: 'Logo', art_icon: 'Icon',
    art_drag: 'Drag a preview to adjust the crop', art_preparing: 'Preparing the picture…',
    art_side: 'Sidebar', art_game: 'Game page', art_film: 'Filmstrip',
    art_pick: 'Choose an image', art_pick_hint: 'Pick a screenshot or drop a JPG, PNG or WebP here.',
    art_default: 'Default', art_yours: 'Your image', art_from_pc: 'From your PC…', art_files: 'Pictures',
    art_same_cover: 'Use as background too', art_same_bg: 'Same as the cover', art_reset: 'Restore default',
    art_logo_pick: 'Choose a logo', art_logo_hint: 'Drop a logo here. A transparent PNG works best.',
    art_icon_pick: 'Choose an icon', art_icon_hint: 'Pick a screenshot or drop a JPG, PNG, WebP or ICO here.',
    art_desk: 'Desktop shortcut', art_sizes: 'Small sizes',
    art_desk_note: 'The shortcut changes too. The game window keeps its own icon.',
    installed_title: 'All installed!', installed_body: 'You have just built {name} on your own PC, and it is ready to play. Press Play whenever you want.',
    installed_ask: 'Do you also want a shortcut on your desktop?', shortcut_yes: 'Yes, add it', shortcut_no: 'No, thanks', do_github: 'View on GitHub', do_existing: 'Use a folder I already have',
    details: 'Details', folder: 'Folder', your_file: 'Your file', source: 'Source',
    size_used: 'Size on disk', size_needed: 'Space needed', size_measuring: 'Measuring…', size_free: 'Free on {drive}', size_free_here: 'Free space',
    size_about: 'About {size}', size_kit: '+ {size} of build tools, once for every game', size_kit_only: '{size} of build tools, once for every game',
    size_kit_on: '+ {size} of build tools on {drive}, once for every game', size_short: 'Not enough space', size_status: 'About {size}',
    size_note: 'The game is built on your PC: the space is its code, your file, the HD pack and the build.',
    space_title: 'Not enough free space', space_body: 'Installing {name} takes about {need} on {drive}, and {drive} has {free} free.',
    space_hint: 'Free up some space first, or choose an install folder on another drive in Settings.', space_go: 'Install anyway', space_cancel: 'Cancel',
    kit_title: 'The build tools come first',
    kit_lead: 'Games are built on this PC from their source code. Before the first one, the launcher downloads its build tools: a compiler, CMake, Ninja and Python.',
    kit_size: 'About {size}, downloaded once and shared by every game.',
    kit_where: 'Kept in {path}, nowhere else on your PC.',
    kit_gone: 'Removed by the launcher when you uninstall your last game, or the launcher itself.',
    kit_gone_portable: 'Removed by the launcher when you uninstall your last game. Deleting the launcher\'s folder removes them too.',
    kit_go: 'Continue',
    storage: 'Storage', storage_help: 'What the installed games and the build tools take on this PC.', storage_kit: 'Build tools',
    storage_kit_sub: 'Compiler, CMake, Ninja and Python, shared by every game', storage_total: 'Total', storage_none: 'No games installed yet.',
    storage_free: '{size} free on {drive}',
    manage: 'More options', m_open_folder: 'Open game folder', m_shortcut: 'Add desktop shortcut', m_rename: 'Rename…',
    m_change_file: 'Change game file…', m_rebuild: 'Rebuild game', m_rebuild_sub: 'Builds it again from the code', m_uninstall: 'Uninstall…',
    version: 'Version', version_short: 'Version {n}', version_out: 'version {n} is out', commit_title: 'The exact code installed, on GitHub',
    link_failed: 'Could not open {url}: {error}',
    not_chosen: 'not chosen', not_found: 'not found', not_installed_yet: 'not installed',
    news: 'What is new', news_new: 'New', news_installed: 'Already installed', no_news: 'No news yet.',
    input_note: 'The launcher never downloads this file. It only reads the copy you choose from your own disk.',
    install_folder: 'Install folder',
    install_folder_help: 'Projects already installed stay where they are if you change it.',
    language: 'Language',
    license_title: 'License', license_agreement: 'License agreement', license_read: 'Read the license',
    license_credits: 'NicoLauncher is free and open source, under the MIT License with a few additional terms: keep the credit to snicolast, do not sell it, and never use it to share built games or ROMs.',
    license_intro: 'Before you start, please read and accept the license. In short:',
    license_point_free: 'The launcher is free and not for sale. You may use it, share it and change it, keeping the credit to snicolast.',
    license_point_games: 'It never downloads or shares built games or ROMs, and it must not be changed to do so. You use your own copy of each game.',
    license_point_warranty: 'It is an unofficial fan project, provided as is: no warranty, and no obligation of support or updates.',
    license_full: 'Full text', license_accept: 'I accept', license_scroll: 'Scroll to the end of the text to accept.', license_decline: 'Exit',
    credits_author: 'Creator of NicoLauncher and every recomp it lists. Contributors who helped with ports and features are credited below.',
    credits_original: 'Recomp and Windows version', credits_creator: 'Creator', credits_port: '{os} port', credits_profile: 'GitHub profile of {name}',
    credits_rules_title: 'What this launcher does not do',
    credits_rule_roms: 'It does not include, download or link to game ROMs. You use your own copy.',
    credits_rule_builds: 'It does not download or share built games. Each project is built on your PC from its source code.',
    credits_rule_affiliation: 'These are unofficial fan projects, not affiliated with the owners of the original games.',
    discord_join: 'Join the community on Discord', discord_chat: 'Come hang out on Discord', discord_chat_text: 'Chat with other players.',
    discord_before: 'Before you join the Discord', discord_for: 'For chatting with other players, about the games and anything else.',
    discord_help: 'For technical help: report a problem or suggest an improvement.', discord_help_go: 'Go to Feedback',
    discord_accept: 'I understand that Discord is not for technical help', discord_go: 'Join Discord',
    support_title: 'Buy me a coffee',
    support_text: 'The launcher and every project are free. A coffee is an optional thank-you that helps cover the tools and the hours behind them, and it unlocks nothing.',
    support_side: "Games vanish when their hardware dies. Nico exists so they don't. Help keep it going.",
    copy_log: 'Copy log', cancel: 'Cancel', close: 'Close', copied: 'Copied',
    task_running: 'running', task_ok: 'finished', task_failed: 'failed',
    task_failed_dx: 'failed · what to do is below',
    dx_retry: 'Try again',
    dx_kit_damaged_t: 'Part of the build tools is missing',
    dx_kit_damaged: 'Your antivirus most likely removed a file from the launcher\'s build tools. The launcher can download them again and carry on.',
    dx_kit_damaged_go: 'Repair tools and try again',
    dx_kit_tip: 'So it does not happen again: add {path} as an exception in your antivirus.',
    dx_kit_blocked_t: 'Your antivirus keeps removing the build tools',
    dx_kit_blocked: 'Their files disappear as soon as they are unpacked, so downloading them again does not help. Add {path} as an exception in your antivirus, then try again.',
    dx_wrong_input_t: 'That file does not work for {name}',
    dx_wrong_input: 'It needs {file}, complete. What the check found:',
    dx_wrong_input_go: 'Choose another file',
    dx_stale_build_t: 'Old compiled files got in the way',
    dx_stale_build: 'Some files left from the previous version do not fit the new code. Building from scratch fixes it: it takes a few minutes longer. Your saved games and settings are not touched.',
    dx_stale_build_go: 'Build from scratch',
    dx_disk_full_t: 'The disk is full',
    dx_disk_full: 'There is no room left on {drive}. Free some space (a game needs a few GB while it builds), then try again.',
    dx_locked_t: 'Windows blocked a file',
    dx_locked: 'Something is using a file the launcher needs. Close {name} and any window open in its folder, then try again. An antivirus checking the folder can do it too: waiting a minute often helps.',
    dx_program_files: 'Its folder is inside Program Files, where Windows protects files: an install folder somewhere else (Settings) avoids it.',
    dx_server_down_t: 'The download server is not available right now',
    dx_server_down: 'It is a temporary problem on the server\'s side: your PC and your connection are fine. Wait a few minutes and try again. What was already downloaded is kept.',
    dx_network_t: 'Could not connect to download',
    dx_network: 'The launcher could not reach GitHub. Check your internet connection: a firewall, a VPN or an antivirus that inspects web traffic can also block it.',
    task_setup: 'Installing {name}', task_build: 'Building {name}', task_update: 'Updating {name}',
    un_title: 'Uninstall {name}?',
    un_delete: 'This folder is deleted with everything in it, including your saved games and settings of the game:',
    un_rom_out: 'Your {file} is not touched: it stays where you keep it.',
    un_rom_in: 'Careful: your {file} is inside that folder and would be deleted too. Move it somewhere else first if you want to keep it.',
    un_again: 'You can install it again whenever you want.',
    un_clone: 'This folder is your own copy of the project, so the launcher does not delete it. It only stops using it:',
    un_go: 'Delete and uninstall', un_go_clone: 'Stop using it', un_done: '{name} was uninstalled.',
    ph_source: 'Downloading the source code', ph_unpack: 'Unpacking what was downloaded',
    ph_tools: 'Getting the tools to build the game (only the first time)', ph_libs: 'Downloading a few extra pieces',
    ph_retry: 'The download did not get through. Trying again on its own in a moment',
    ph_rom: 'Reading your game file', ph_recomp: 'Translating the original game for PC',
    ph_configure: 'Preparing the build', ph_compile: 'Building the game. This is the long part: it takes a few minutes',
    ph_place: 'Putting the game in its place', ph_tests: 'Checking that everything came out right',
    ph_check_update: 'Looking for the new version', ph_pc_tools: 'Installing what this PC needs to build the game',
    eng_line: 'Nico Engine · in development', eng_tags: 'On its way, one engine for every classic:',
    upd_label: 'Updates', upd_one: 'Update', upd_title: 'Updates ready', upd_all: 'Update all', upd_finish: 'Finish the update',
    upd_launcher: 'The launcher itself', upd_busy: 'Updating...',
    upd_all_skipped: 'Not updated: {names}. A game that is open cannot be updated: close it and press Update.',
    upd_all_stopped: '{name} did not update, so Update all stopped. {n} more to go: press Update all again once this one is sorted.',
    upd_all_launcher_waits: 'The launcher has not updated yet either: it waits in Updates.',
    eng_editor: 'Level editor', eng_mods: 'Mods', eng_shared: 'Shared upgrades', eng_new: 'New games', eng_how: 'How it works',
    eng_badge: 'Nico Engine', eng_first: 'First on Nico Engine', eng_on: 'On Nico Engine', eng_already: 'Already on it:',
    eng_tip: 'Runs on Nico Engine', eng_tip_parts: 'On Nico Engine: {parts}', eng_part_renderer: 'renderer',
    eng_band_all: '{name} runs on {b}, the shared core every Nico recomp is moving onto.', eng_band_all_b: 'Nico Engine',
    eng_band_parts: '{name} now uses {b}, the shared core every Nico recomp is moving onto.', eng_band_parts_b: "Nico Engine's {parts}",
    eng_band_renderer: '{name} now draws with {b}, the shared core every Nico recomp is moving onto.', eng_band_renderer_b: "Nico Engine's renderer",
    side_search: 'Search {n} games', side_pinned: 'Pinned', side_recent: 'Recently played', side_all: 'All {n} games',
    side_pin_hint: 'Pin a game from its page to keep it here.', side_none: 'No game matches', side_fold: 'Show or hide',
    side_drag: 'Drag to reorder', pin_on: 'Pin to the sidebar', pin_off: 'Unpin from the sidebar', pinned_done: '{name} is pinned to the sidebar',
    get_title: 'Get the game', get_text: '{name} is built from your own copy of {game}. It is sold on {store}.',
    get_btn: 'View on {store}', get_note: 'The launcher never downloads the game: you buy it there, then choose it here.',
    nav_home: 'Home', home_news: 'Latest news', side_games: 'Collection',
    xmas_greet: 'Merry Christmas from snicolast', season_title: 'Seasonal decorations',
    season_help: 'Snow, lights and a Santa hat, until {day}.', season_on: 'On', season_off: 'Off',
    home_more: 'Older news', home_video_watch: 'Watch on YouTube', home_video_play: 'Play here',
    video_blocked: 'This video can\'t be played inside the launcher.',
    home_empty: 'No news could be loaded. Check your connection and press Refresh.',
    today: 'Today', yesterday: 'Yesterday',
    sort_label: 'Order of the games', sort_custom: 'My order', sort_name: 'A–Z', sort_recent: 'Recently played',
    lib_drag: 'Drag a game to move it.', show_hidden: 'Show hidden ({n})',
    m_hide: 'Hide from library', m_hide_sub: 'Also from the sidebar and Home', m_unhide: 'Show in library',
    soon: 'Coming soon', soon_when: 'Coming {when}', wip_short: 'WIP', soon_state: 'Not out yet',
    soon_note: 'Not out yet: there is nothing to install or play for now. When it comes out, it will be here like the others.',
    plat_windows: 'Windows', plat_macos: 'macOS', plat_linux: 'Linux',
    platforms: 'Platforms', plat_here: 'Installs and plays here', plat_github: 'Install from GitHub', plat_soon: 'Coming soon',
    plat_and: ' and ',
    do_hide: 'Hide', do_unhide: 'Show again', chip_hidden: 'Hidden', hidden_done: '{name} is hidden. Show hidden games from the Library.', undo: 'Undo',
    all_hidden: 'All your games are hidden.',
    played_today: 'Played today', played_yesterday: 'Played yesterday', played_days: 'Played {n} days ago', played_never: 'Not played yet',
    settings_damaged: 'The settings file could not be read:',
    ach_title: 'Achievements', ach_view_all: 'View all', ach_count: '{n} of {total} unlocked', ach_unlocked_on: 'Unlocked {date}', ach_locked: 'Locked',
    ach_toast_one: '{name}: achievement unlocked, {ach}', ach_toast_many: '{name}: {n} achievements unlocked',
    act_setup: 'install', act_build: 'build', act_update: 'update',
    nav_feedback: 'Feedback', fb_sub: 'Something broken, or an idea to make a game or the launcher better? Both go on GitHub, where everyone can follow them.',
    fb_see_all: 'See problems and ideas',
    fb_bug_title: 'Report a problem', fb_bug_text: 'A game or the launcher does not work as it should: it closes, looks wrong, or an install fails.',
    fb_idea_title: 'Suggest an improvement', fb_idea_text: 'A change you would like in a game or in the launcher: a setting, a control, a new feature.',
    fb_recomp_title: 'Propose a recomp', fb_recomp_text: 'Which arcade or console game would you love to see running natively next?',
    fb_recomp_warn: 'Name the game only: no ROMs, game files or links to them.',
    fb_talk_title: 'Contact', fb_talk_text: 'Business and specific matters only: collaborations, press, licensing or legal questions.',
    fb_where_issue: 'Public, opens a report on GitHub', fb_where_idea: 'Public, opens a suggestion on GitHub', fb_where_private: 'Private, for business and specific matters',
    fb_sent_title: 'What goes with your message', fb_sent_text: 'Added for you, so nobody has to ask. You see it in the form before sending, and a problem report can still be edited on GitHub.',
    fb_launcher: 'Launcher', fb_system: 'Windows', fb_cpu: 'Processor', fb_gpu: 'Graphics', portable: 'portable',
    fb_installed: 'Installed', fb_portable: 'Portable',
    fb_rules_title: 'Before you write',
    fb_rule_roms: 'Never share ROMs, game files or links to them. Messages that do are deleted.',
    fb_rule_private: 'Problems and ideas are public on GitHub. Contact messages are private: only snicolast reads them.',
    fb_rule_one: 'One problem or idea per report, so each one can be followed and closed.',
    fb_rule_account: 'Problems and ideas need a free GitHub account. Contact is sent from here, with no account.',
    ann_title: 'Announcements', ann_new: 'New announcement', ann_new_many: '{n} new announcements', ann_label: 'Announcement',
    ann_important: 'Important', ann_of: '{i} of {n}', ann_prev: 'Previous', ann_next: 'Next',
    cl_badge: 'Updated', cl_title: 'What is new in {name}', cl_one: '1 update', cl_many: '{n} updates',
    cl_latest: 'Latest', cl_all: 'All the news', cl_title_launcher: 'What is new in NicoLauncher',
    cl_ready: 'Update available', cl_go: 'Update now', cl_later: 'Not now', updated_toast: '{name} is up to date.',
    fb_report_this: 'Report this problem', fb_report_game: 'Report a problem',
    fb_bug_lead: 'Tell what happened in your own words. The versions and the log are added for you.',
    fb_idea_lead: 'Tell what you would change, and why it would be better.',
    fb_talk_lead: 'For business and specific matters only: collaborations, press, licensing or legal questions. This is not user support: problems and ideas go on GitHub, where they are answered sooner and help everyone.',
    fb_subject: 'Subject', fb_subject_ph: 'In a few words, what it is about', fb_message: 'Message', fb_message_ph: 'Who you are, and what it is about.',
    fb_min: '{n} more characters', fb_is_idea: 'An idea?', fb_to_idea: 'Suggest an improvement',
    fb_talk_confirm: 'This is not a problem or an idea for a game or the launcher: those go on GitHub.',
    fb_recomp_lead: 'Tell which game you would like to see recompiled for PC.',
    fb_where: 'Where is it?', fb_title_label: 'Title', fb_title_ph: 'In a few words, what goes wrong',
    fb_what: 'What happened?', fb_what_ph: 'What you did, what you expected, and what happened instead.',
    fb_idea_ph: 'In a few words, your idea', fb_idea_what: 'Your idea', fb_idea_what_ph: 'What it would do, and how you would use it.',
    fb_attach: 'Added for you', fb_attach_log: 'Log of the last {action}, failed {when}',
    fb_go: 'Continue on GitHub',
    fb_go_note: 'GitHub opens in your browser with all of this filled in. Nothing is sent until you press Submit there.',
    fb_recomp_name: 'Game', fb_recomp_name_ph: 'Name of the game', fb_recomp_system: 'Original system', fb_recomp_system_ph: 'Arcade board or console, e.g. Sega Model 2',
    fb_recomp_why: 'Why this one?', fb_recomp_why_ph: 'What makes it special, and what you would like it to have on PC.',
    fb_recomp_public: 'Every proposal is looked at, but no game is promised.',
    fb_contact: 'Your contact (optional)', fb_contact_ph: 'Email, if you would rather be answered there',
    fb_private_note: 'Only snicolast reads this. It is not published anywhere.',
    fb_send: 'Send', fb_sending: 'Sending…', fb_is_bug: 'Is something not working?', fb_to_bug: 'Report a problem instead',
    fb_ok_title: 'Sent. Thank you!', fb_ok_text: 'snicolast reads every message. An answer, if there is one, shows up here in Feedback, under Your messages.',
    fb_queued_title: 'Saved, it will be sent later', fb_queued_text: 'The mailbox did not answer right now. Your message is kept, and the launcher sends it on its own when the mailbox is back.',
    fb_limited: 'Too many messages in a short time. Try again in a while: your text is still here.',
    fb_failed: 'It could not be sent: {err}',
    fb_outbox_one: '1 message is waiting to be sent.', fb_outbox_many: '{n} messages are waiting to be sent.',
    fb_unavailable: 'Contact is not available right now.',
    fb_launcher_name: 'The launcher', fb_not_installed: 'not installed',
    fbr_title: 'Your messages', fbr_text: 'What you sent from here. When snicolast answers, the answer appears here, and only you can see it.',
    fbr_replied: 'snicolast replied', fbr_sent: 'Sent', fbr_waiting: 'Waiting to send',
    fbr_head: 'snicolast replied', fbr_about: 'About your message',
    fbr_private: 'Only you can see this answer. Closing it lets snicolast know it reached you.',
    fbr_write: 'Write back', fbr_write_ph: 'Your answer. It goes to snicolast like a Contact message, and the answer shows up under Your messages.',
    fbr_send: 'Send answer', fbr_you: 'You wrote back', fbr_sent_ok: 'Sent. If snicolast answers, it shows up under Your messages.',
    fbr_toast_many: 'snicolast replied to {n} of your messages', fbr_read: 'Read',
    fbr_more: 'Show {n} more',
    fbr_days: '{n} days ago',
    // The launcher's mission, the collection, News, About and the roadmap
    brand_tag: 'A game preservation project',
    nav_about: 'About Nico', nav_roadmap: 'Roadmap', hw_other: 'Other',
    mission_over: 'Nico · Game preservation project', mission_title: 'Classic 3D games,\nkept alive.',
    mission_sub: "Arcade and PC 3D classics: the original code, recompiled into native programs and rebuilt for today's screens and controllers. You bring your own copy; the launcher builds the game on your PC.",
    stat_titles: 'titles in the collection', stat_playable: 'playable today', stat_boards: 'hardware platforms', stat_bytes: 'of game data shipped', stat_bytes_n: '0 bytes',
    home_collection: 'The collection', home_collection_sub: 'Grouped by the machine each game first ran on. Pick one to see its games.', hw_count: '{n} games', hw_count1: '1 game', hw_none: 'No games yet', hw_none_text: 'Nothing from this system is in the works right now.', hw_original: 'Original hardware', social_on: 'on YouTube', social_channel: 'Visit channel', social_latest: 'Latest video',
    social_featured: 'Featured video',
    stage_radar: 'On the radar', stage_research: 'Research', stage_recompiling: 'In development', stage_preview: 'Preview', stage_playable: 'Playable', stage_polished: 'Polished',
    hw_years: 'Years', hw_cpu: 'CPU', hw_graphics: 'Graphics',
        rm_sub: 'The games on their way from the original hardware to your PC. Once one plays well, it moves to the Library. Follow one to hear when it moves.',
    rm_radar: 'Games being looked at next. Nothing started yet.', rm_research: 'Studying the original hardware and code.',
    rm_recompiling: 'Being recompiled and brought up. Not playable yet.', rm_preview: 'Plays from start to end. Rough edges.',
    rm_empty: 'Nothing here right now.', follow: 'Follow', following: 'Following', follow_moved: '{name} moved to {stage}',
    follow_hint: 'Hear when it moves to another stage', following_hint: 'Stop following',
    tab_overview: 'Overview', tab_news: "What's new", tab_record: 'Preservation',
    about_game: 'About the game', how_plays: 'How it plays', what_adds: 'What Nico adds', at_glance: 'At a glance', made_by: 'Made by',
    g_original: 'Original', g_released: 'Released', g_genre: 'Genre', g_hardware: 'Hardware', g_stage: 'Stage',
    based_on: 'Based on {name}', all_news: 'All news', more_news: 'Plus {n} more changes.',
    rec_title: 'Preservation record', rec_method: 'Method', rec_method_v: 'Static recompilation to C++, not emulation',
    rec_engine: 'Engine', rec_engine_own: 'Its own modern core', rec_engine_moving: 'moving to Nico Engine', rec_engine_nico: 'Nico Engine',
    rec_source: 'Source code', rec_steps: 'Analysed|Recompiled|Playable|Polished',
    rec_keep: 'Preserved as it was', rec_keep_list: 'Original game logic and timing|Original stages, characters and physics|Original sound and music',
    rec_new: 'Rebuilt for today', rec_new_list: 'True widescreen, any resolution|Modern controllers|Updates through the launcher',
    rec_own: 'Built on this PC from your own copy of the game. Nico ships code only: no ROMs, no game data.',
    ab_title: 'Keep the games.\nRebuild the machine.',
    ab_sub: "Arcade boards are dying and old PC games stop running, and the games go with them. Nico turns the original code of classic 3D games, arcade and PC, into native programs, one game at a time, and keeps them running on today's hardware: widescreen, high resolution, modern controllers. Open source and free, built from the copy you own.",
    ab_how: 'How a Nico game is made',
    ab_p1: 'The original', ab_p1_t: "The game's own program, arcade or PC, from the copy you own. Nothing is downloaded from us.",
    ab_p2: 'Static recompilation', ab_p2_t: 'The original CPU code is translated once into C++. No emulator runs while you play.',
    ab_p3: 'A modern core', ab_p3_t: 'Vulkan graphics, sound, input, widescreen, ray tracing. Today each game has its own; they move onto Nico Engine as it grows.',
    ab_p4: 'A native PC game', ab_p4_t: 'The launcher builds it on your PC, keeps it updated and starts it.',
    ab_eco: 'The Nico ecosystem', ab_here: 'You are here', ab_wip: 'In development',
    ab_launcher: 'Distribution', ab_launcher_t: 'Installs, builds and updates every game. The one door for players.', ab_launcher_l: 'One-click install from your copy|News, updates and achievements|Feedback straight to the team',
    ab_engine: 'Shared core', ab_engine_t: 'The shared core being built now. Each recomp moves onto it one by one, so in the end a fix in one game reaches all of them.',
    ab_engine_on: 'Games on the engine', ab_engine_of: '{n} of {total}', ab_engine_foot: 'Own core today · moving over one at a time',
    ab_inbox: 'Administration', ab_inbox_t: 'Where feedback, bug reports and issues from every game land and get answered.', ab_inbox_l: 'Private feedback and replies|Issues from every repository|Release and news tools',
    ab_stand: 'What we stand for',
    ab_s1: 'No game data, ever', ab_s1_t: 'We ship code only. No ROMs, no images, no sound from the games.',
    ab_s2: 'Bring your own copy', ab_s2_t: 'Every game is built on your PC from the copy you own.',
    ab_s3: 'Open source', ab_s3_t: 'Every line is public on GitHub, under MIT with extra terms.',
    ab_s4: 'Free, not for sale', ab_s4_t: 'No price, no ads. Donations are optional and buy nothing.',
    ab_s5: 'Rights holders first', ab_s5_t: 'An unofficial fan project. Any request from a rights holder is honoured.',
    ab_n_games: 'games playable', ab_n_boards: 'platforms studied', ab_n_free: 'Free', ab_n_free_t: 'no price, no ads', ab_n_people: 'contributors',
    ab_rh_over: 'For rights holders and partners', ab_rh_title: 'Bring your 3D classics back, officially.',
    ab_rh_text: 'The same pipeline that runs these fan recomps can produce official, native and modern PC versions of classic 3D games from their original code, with the original publisher in charge. If you own a catalogue worth preserving, we would love to talk.',
    ab_rh_contact: 'Contact the project', ab_partners: 'Official partners',
    ab_slot_studio: 'Your studio here', ab_slot_museum: 'Museum or archive', ab_slot_hardware: 'Hardware maker',
    ab_partners_none: 'Nico has no official partners yet. Everything here is an unofficial fan project, not affiliated with or endorsed by any game company.',
  },
  es: {
    all_games: "Todos los juegos →",
    latest: "Volver al inicio ↑",
    all_systems: "Todos",
    list_mode: "Lista",
    cover_mode: "Portadas",
    one_change: "1 cambio",
    many_changes: "{n} cambios",
    fold_news: "Plegar noticias de {name}",
    unfold_news: "Desplegar noticias de {name}",
    engine_first: "{name} es el primer juego que usa el renderizador de Nico Engine.",
    first_short: "Primer juego con el renderizador de Nico Engine",
    engine_count: "{n} de {total} juegos usan el renderizador común.",
    why: "Cada vez cuesta más encontrar placas arcade. Incluso algunos juegos de PC de finales de los 90 son difíciles de ejecutar en equipos actuales.",
    method: "Nico usa la recompilación estática para convertir el código original en aplicaciones nativas de PC. El objetivo es conservar la jugabilidad, la lógica y los tiempos originales, con mejoras opcionales como la pantalla panorámica y los controles modernos.",
    shared: "Lo que empezó con unas cuantas recompilaciones independientes está dando forma a Nico Engine. La idea es que todos los juegos compartan los sistemas de gráficos, sonido y controles sin perder su comportamiento original.",
    one_engine: "Un motor. Muchos juegos.",
    goal: "Objetivo",
    map_future: "Con un renderizador común, una mejora gráfica desarrollada para un juego podría beneficiar a todo el catálogo.",
    inside: "Dentro de Nico Engine",
    beyond: "Más allá de la preservación",
    build_stage: "¿Y si pudieras crear una fase de The Lost World casi 30 años después de su estreno en los recreativos?",
    editor_today: "Es una de las ideas detrás de Nico Engine. El editor ya permite inspeccionar los modelos 3D de un fotograma mientras el juego está en marcha.",
    editor_future: "De momento es una herramienta de desarrollo. Nos gustaría que algún día los jugadores pudieran crear niveles, modificar escenarios y compartir sus creaciones.",
    editor_caption: "The Lost World · Editor de Nico Engine",
    enlarge: "Ampliar", film_all: 'Todas ({n})',
    explore: "Ver {name} →",
    process: "Cómo funciona",
    copy_step: "Tu copia",
    copy_text: "Partimos de tu ROM arcade o de los archivos de tu juego de PC.",
    code_text: "Nico traduce el código original a C++ una sola vez.",
    build_step: "Compilación local",
    build_text: "NicoLauncher compila el juego en tu PC y lo mantiene actualizado.",
    native_step: "Ejecución nativa",
    native_text: "El juego se ejecuta directamente en tu PC, sin emulador.",
    always: "Gratis. De código abierto. Siempre.",
    free_text: "Nico es un proyecto de preservación independiente y sin ánimo de lucro. No distribuimos datos de los juegos. No hay suscripciones, publicidad ni funciones de pago.",
    free_support: "Todo es gratuito. Las donaciones son voluntarias y ayudan a continuar el desarrollo.",
    official: "¿Te gustaría recuperar tus clásicos en 3D para PC? Podemos hablar de una versión oficial basada en el código original y bajo el control de tu equipo.",
    project_details: "Detalles y principios del proyecto",
    creator: "Creador de NicoLauncher y Nico Engine. Recompilaciones originales y versiones para Windows.",
    contributors: "Colaboradores",
    projects: "Proyectos",
    thanks: "Gracias a quienes prueban cada versión, avisan de fallos o comparten sus recuerdos de estos juegos.",
    launcher_source: "Código del launcher ↗",
    project_rules: "Licencia y normas del proyecto",
    write: "Nuevo mensaje",
    get_in_touch: "Ponte en contacto",
    more_story: "Leer más",
    less_story: "Mostrar menos",
    return_page: "Volver",
    no_messages: "Todavía no hay mensajes.",
    nav_library: 'Biblioteca', nav_settings: 'Ajustes', nav_credits: 'Créditos',
    refresh: 'Actualizar lista', lib_sub: '{n} proyectos · {ready} listos para jugar',
    linux_preview: 'Beta de Linux',
    linux_update_input: 'Puedes seguir jugando. Para actualizar, vuelve a seleccionar {file} en los ajustes del juego.',
    linux_help: 'Descarga el código y selecciona tu ZIP de SR2, TLW, SWT o VC2, o tu instalación de GOG para Nico SB. El juego se compila en tu equipo y se abre con Proton mediante umu-run.',
    linux_gog: 'Selecciona SpeedBusters.exe en tu instalación original de GOG, junto a la carpeta DataBin. Conserva esa instalación para jugar. Nico SB se compila en una carpeta aparte.',
    linux_gog_ready: 'Instalación de GOG seleccionada. Al compilar Nico SB se comprueban los archivos originales en tu equipo. Necesitarás la carpeta de GOG para jugar.',
    linux_gog_selected: 'Instalación de GOG seleccionada',
    linux_zip: 'Selecciona tu propio {file}. Solo se guarda la ruta. Puedes volver más tarde sin descargar el código de nuevo.',
    linux_selected: 'ZIP seleccionado',
    linux_link: 'Crear acceso a la carpeta del código en el escritorio',
    linux_download: 'Descargar código',
    linux_task: 'Descargando el código de {name}',
    linux_ready: 'ZIP seleccionado. Al compilar se descargan las herramientas (unos 209 MiB) y las dependencias del juego. Tu ZIP se extrae en local.',
    linux_built: 'Jugar usa umu-run. El primer arranque puede descargar Proton y el entorno de Steam y tardar varios minutos.',
    linux_missing: 'Instala umu-launcher para que umu-run esté en el PATH o en ~/.local/bin. Después vuelve a pulsar Jugar.',
    linux_starting: 'Iniciando {name} con Proton. La primera vez puede tardar varios minutos.',
    linux_failed: 'No se ha podido ejecutar el juego con Proton. Consulta el registro en la carpeta del juego.',
    linux_rebuild: 'ZIP seleccionado. Para usarlo, elige Recompilar el juego en los ajustes.',
    first_run_title: 'Bienvenido', about: 'Acerca de', screenshots: 'Capturas', language_help: 'El idioma del launcher.',
    credits_projects: 'Proyectos y créditos', show_log: 'Ver log', hide_log: 'Ocultar log',
    first_run: 'Elige la carpeta donde se instalarán los proyectos. Cada uno tendrá su propia carpeta dentro.',
    root_gone_title: 'La carpeta de instalación no está', root_gone: 'No se encontró {path}: se borró o se movió, o su unidad no está conectada. Elige la carpeta donde se instalarán los proyectos.',
    choose_folder: 'Elegir carpeta',
    bad_folder: '{path} tiene [ ] o ; en el nombre, y las herramientas de compilación no funcionan en una carpeta así. Elige una carpeta sin esos caracteres (Ajustes, Carpeta de instalación).',
    st_not_installed: 'No instalado', st_needs_input: 'Falta tu archivo',
    st_needs_build: 'Listo para compilar', st_ready: 'Listo', st_busy: 'Trabajando...', st_playing: 'Jugando ahora',
    do_playing: 'Jugando', playing_hint: '{name} está abierto. Ciérralo para volver a jugar, actualizarlo o cambiarlo.',
    update_available: 'Hay novedades', update_unfinished: 'Actualización a medias',
    unfinished_note: 'La última actualización no terminó, así que {name} sigue siendo la versión anterior. Pulsa Actualizar para terminarla.',
    do_install: 'Instalar', do_choose: 'Elegir {file}', choose_title: 'Elige tu propia copia de {file}',
    ask_title: '{name} necesita tu propio archivo',
    ask_lead: 'El juego se compila en este PC a partir de tu propia copia de {file}. Esto es lo que pasa ahora:',
    ask_1: 'Se abre una ventana para buscar {file} en tu disco. Elígelo.',
    ask_2: 'El launcher lo lee y compila el juego. Tarda varios minutos, y la primera vez además descarga las herramientas de compilación.',
    ask_3: 'Cuando termine, el botón pasa a ser Jugar.',
    ask_go: 'Elegir el archivo', ask_later: 'Ahora no', ask_cancel: 'Cancelar la instalación', install_cancelled: 'Instalación de {name} cancelada. Se ha borrado lo que se había descargado.', do_build: 'Compilar', do_play: 'Jugar',
    do_update: 'Actualizar',
    shortcut_done: 'Acceso directo a {name} añadido a tu escritorio.',
    rename_title: 'Renombrar', rename_label: 'Nombre', rename_save: 'Guardar',
    rename_lead: 'Ponle el nombre que quieras: el launcher lo muestra en todas partes y los accesos directos nuevos lo usan. El juego y su carpeta no cambian.',
    rename_hint: 'Déjalo vacío para volver a {name}.', renamed: 'Ahora se llama {name}.',
    rename_text: 'Mostrar este nombre en vez del logo',
    m_text_title: 'Mostrar el nombre en vez del logo', m_logo: 'Mostrar el logo en vez del nombre',
    m_artwork: 'Cambiar imágenes…', art_title: 'Imágenes', art_save: 'Guardar', art_saved: 'Imágenes guardadas.',
    art_cover: 'Portada', art_bg: 'Fondo', art_logo: 'Logo', art_icon: 'Icono',
    art_drag: 'Arrastra una vista previa para ajustar el encuadre', art_preparing: 'Preparando la imagen…',
    art_side: 'Barra lateral', art_game: 'Ficha del juego', art_film: 'Miniaturas',
    art_pick: 'Elegir imagen', art_pick_hint: 'Elige una captura o suelta aquí un JPG, PNG o WebP.',
    art_default: 'De serie', art_yours: 'Tu imagen', art_from_pc: 'Desde tu PC…', art_files: 'Imágenes',
    art_same_cover: 'Usar también como fondo', art_same_bg: 'Igual que la portada', art_reset: 'Restaurar original',
    art_logo_pick: 'Elegir logo', art_logo_hint: 'Suelta aquí el logo. Queda mejor un PNG transparente.',
    art_icon_pick: 'Elegir icono', art_icon_hint: 'Elige una captura o suelta aquí un JPG, PNG, WebP o ICO.',
    art_desk: 'Acceso directo', art_sizes: 'Tamaños pequeños',
    art_desk_note: 'El acceso directo también cambia. La ventana del juego conserva su icono.',
    installed_title: '¡Todo instalado!', installed_body: 'Acabas de montar {name} en tu propio PC, y ya está listo para jugar. Pulsa Jugar cuando quieras.',
    installed_ask: '¿Quieres también un acceso directo en el escritorio?', shortcut_yes: 'Sí, añádelo', shortcut_no: 'No, gracias', do_github: 'Ver en GitHub', do_existing: 'Usar una carpeta que ya tengo',
    details: 'Detalles', folder: 'Carpeta', your_file: 'Tu archivo', source: 'Código',
    size_used: 'Tamaño en disco', size_needed: 'Espacio necesario', size_measuring: 'Midiendo…', size_free: 'Libre en {drive}', size_free_here: 'Espacio libre',
    size_about: 'Unos {size}', size_kit: '+ {size} de herramientas de compilación, una sola vez para todos los juegos', size_kit_only: '{size} de herramientas de compilación, una sola vez para todos los juegos',
    size_kit_on: '+ {size} de herramientas de compilación en {drive}, una sola vez para todos los juegos', size_short: 'No hay espacio suficiente', size_status: 'Unos {size}',
    size_note: 'El juego se compila en tu PC: el espacio es su código, tu archivo, el pack HD y la compilación.',
    space_title: 'No hay espacio suficiente', space_body: 'Instalar {name} ocupa unos {need} en {drive}, y en {drive} quedan {free} libres.',
    space_hint: 'Libera espacio antes, o elige en Ajustes una carpeta de instalación en otra unidad.', space_go: 'Instalar igualmente', space_cancel: 'Cancelar',
    kit_title: 'Primero, las herramientas de compilación',
    kit_lead: 'Los juegos se compilan en este PC a partir de su código. Antes del primero, el launcher descarga sus herramientas de compilación: un compilador, CMake, Ninja y Python.',
    kit_size: 'Unos {size}, se descargan una sola vez y las comparten todos los juegos.',
    kit_where: 'Se guardan en {path}, en ningún otro sitio de tu PC.',
    kit_gone: 'El launcher las borra cuando desinstalas tu último juego, o el propio launcher.',
    kit_gone_portable: 'El launcher las borra cuando desinstalas tu último juego. Borrar la carpeta del launcher también las elimina.',
    kit_go: 'Continuar',
    storage: 'Almacenamiento', storage_help: 'Lo que ocupan en este PC los juegos instalados y las herramientas de compilación.', storage_kit: 'Herramientas de compilación',
    storage_kit_sub: 'Compilador, CMake, Ninja y Python, compartidas por todos los juegos', storage_total: 'Total', storage_none: 'Aún no hay juegos instalados.',
    storage_free: '{size} libres en {drive}',
    manage: 'Más opciones', m_open_folder: 'Abrir la carpeta del juego', m_shortcut: 'Crear acceso directo', m_rename: 'Renombrar…',
    m_change_file: 'Cambiar el archivo del juego…', m_rebuild: 'Recompilar el juego', m_rebuild_sub: 'Lo vuelve a compilar desde el código', m_uninstall: 'Desinstalar…',
    version: 'Versión', version_short: 'Versión {n}', version_out: 'ya está la versión {n}', commit_title: 'El código exacto instalado, en GitHub',
    link_failed: 'No se pudo abrir {url}: {error}',
    not_chosen: 'sin elegir', not_found: 'no encontrada', not_installed_yet: 'sin instalar',
    news: 'Novedades', news_new: 'Nuevo', news_installed: 'Ya instalado', no_news: 'Aún no hay novedades.',
    input_note: 'El launcher nunca descarga este archivo. Solo lee la copia que elijas de tu propio disco.',
    install_folder: 'Carpeta de instalación',
    install_folder_help: 'Los proyectos ya instalados se quedan donde están si la cambias.',
    language: 'Idioma',
    license_title: 'Licencia', license_agreement: 'Contrato de licencia', license_read: 'Leer la licencia',
    license_credits: 'NicoLauncher es gratuito y de código abierto, bajo la licencia MIT con unas cláusulas adicionales: mantener el crédito a snicolast, no venderlo y no usarlo nunca para compartir juegos compilados ni ROMs.',
    license_intro: 'Antes de empezar, lee y acepta la licencia. En resumen:',
    license_point_free: 'El launcher es gratuito y no se puede vender. Puedes usarlo, compartirlo y modificarlo, manteniendo el crédito a snicolast.',
    license_point_games: 'Nunca descarga ni comparte juegos compilados ni ROMs, y no se puede modificar para que lo haga. Usas tu propia copia de cada juego.',
    license_point_warranty: 'Es un proyecto de fans no oficial, que se ofrece tal cual: sin garantía y sin obligación de soporte ni de actualizaciones.',
    license_full: 'Texto completo (en inglés, que es el que vale)', license_accept: 'Acepto', license_scroll: 'Baja hasta el final del texto para poder aceptar.', license_decline: 'Salir',
    credits_author: 'Creador de NicoLauncher y de cada recomp de la lista. Abajo salen los colaboradores que han aportado ports y otras mejoras.',
    credits_original: 'Recomp y versión Windows', credits_creator: 'Creador', credits_port: 'Port a {os}', credits_profile: 'Perfil de GitHub de {name}',
    credits_rules_title: 'Lo que este launcher no hace',
    credits_rule_roms: 'No incluye, descarga ni enlaza ROMs de juegos. Usas tu propia copia.',
    credits_rule_builds: 'No descarga ni comparte juegos compilados. Cada proyecto se compila en tu PC desde su código fuente.',
    credits_rule_affiliation: 'Son proyectos de fans no oficiales, sin relación con los dueños de los juegos originales.',
    discord_join: 'Únete a la comunidad en Discord', discord_chat: 'Pásate por el Discord', discord_chat_text: 'Chatea con otros jugadores.',
    discord_before: 'Antes de entrar al Discord', discord_for: 'Para charlar con otros jugadores, de los juegos y de lo que surja.',
    discord_help: 'Para la ayuda técnica: informar de un fallo o proponer una mejora.', discord_help_go: 'Ir a Opiniones',
    discord_accept: 'Entiendo que el Discord no es para ayuda técnica', discord_go: 'Unirse al Discord',
    support_title: 'Invítame a un café',
    support_text: 'El launcher y todos los proyectos son gratis. El café es una forma opcional de dar las gracias que ayuda a cubrir las herramientas y las horas que llevan, y no desbloquea nada.',
    support_side: 'Los juegos desaparecen cuando muere su hardware. Nico existe para evitarlo. Ayuda a que siga.',
    copy_log: 'Copiar log', cancel: 'Cancelar', close: 'Cerrar', copied: 'Copiado',
    task_running: 'en curso', task_ok: 'terminado', task_failed: 'con errores',
    task_failed_dx: 'con errores · abajo tienes qué hacer',
    dx_retry: 'Reintentar',
    dx_kit_damaged_t: 'Faltan archivos de las herramientas de compilación',
    dx_kit_damaged: 'Lo más probable es que tu antivirus haya borrado un archivo de las herramientas del launcher. El launcher puede volver a descargarlas y seguir.',
    dx_kit_damaged_go: 'Reparar herramientas y reintentar',
    dx_kit_tip: 'Para que no vuelva a pasar: añade {path} como excepción en tu antivirus.',
    dx_kit_blocked_t: 'Tu antivirus sigue borrando las herramientas de compilación',
    dx_kit_blocked: 'Sus archivos desaparecen nada más descomprimirlos, así que descargarlas otra vez no sirve. Añade {path} como excepción en tu antivirus y vuelve a intentarlo.',
    dx_wrong_input_t: 'Ese archivo no sirve para {name}',
    dx_wrong_input: 'Hace falta {file}, completo. Esto es lo que encontró la comprobación:',
    dx_wrong_input_go: 'Elegir otro archivo',
    dx_stale_build_t: 'Archivos compilados viejos se han cruzado',
    dx_stale_build: 'Quedan archivos de la versión anterior que no encajan con el código nuevo. Compilar desde cero lo arregla: tarda unos minutos más. Tus partidas y ajustes no se tocan.',
    dx_stale_build_go: 'Compilar desde cero',
    dx_disk_full_t: 'El disco está lleno',
    dx_disk_full: 'No queda espacio en {drive}. Libera algo de sitio (un juego necesita unos GB mientras se compila) y vuelve a intentarlo.',
    dx_locked_t: 'Windows ha bloqueado un archivo',
    dx_locked: 'Algo está usando un archivo que el launcher necesita. Cierra {name} y cualquier ventana abierta en su carpeta, y vuelve a intentarlo. Un antivirus revisando la carpeta también puede hacerlo: suele bastar con esperar un minuto.',
    dx_program_files: 'Su carpeta está dentro de Archivos de programa, donde Windows protege los archivos: una carpeta de instalación en otro sitio (Ajustes) lo evita.',
    dx_server_down_t: 'El servidor de descargas no está disponible ahora',
    dx_server_down: 'Es un problema temporal del servidor: tu PC y tu conexión están bien. Espera unos minutos y vuelve a intentarlo. Lo que ya se ha descargado se conserva.',
    dx_network_t: 'No se ha podido conectar para descargar',
    dx_network: 'El launcher no ha podido llegar a GitHub. Comprueba tu conexión a internet: un cortafuegos, una VPN o un antivirus que revise el tráfico web también pueden bloquearlo.',
    task_setup: 'Instalando {name}', task_build: 'Compilando {name}', task_update: 'Actualizando {name}',
    un_title: '¿Desinstalar {name}?',
    un_delete: 'Se borra esta carpeta con todo lo que tiene dentro, también tus partidas guardadas y los ajustes del juego:',
    un_rom_out: 'Tu {file} no se toca: se queda donde lo tienes.',
    un_rom_in: 'Cuidado: tu {file} está dentro de esa carpeta y también se borraría. Muévelo antes a otro sitio si quieres conservarlo.',
    un_again: 'Puedes volver a instalarlo cuando quieras.',
    un_clone: 'Esta carpeta es tu propia copia del proyecto, así que el launcher no la borra. Solo deja de usarla:',
    un_go: 'Borrar y desinstalar', un_go_clone: 'Dejar de usarla', un_done: '{name} se ha desinstalado.',
    ph_source: 'Descargando el código fuente', ph_unpack: 'Descomprimiendo lo descargado',
    ph_tools: 'Bajando las herramientas para montar el juego (solo la primera vez)', ph_libs: 'Descargando unas piezas más',
    ph_retry: 'La descarga ha fallado. Se reintenta sola en un momento',
    ph_rom: 'Leyendo tu archivo del juego', ph_recomp: 'Traduciendo el juego original para PC',
    ph_configure: 'Preparando el montaje', ph_compile: 'Montando el juego. Es la parte larga: tarda unos minutos',
    ph_place: 'Colocando el juego en su sitio', ph_tests: 'Comprobando que todo ha salido bien',
    ph_check_update: 'Buscando la versión nueva', ph_pc_tools: 'Instalando lo que este PC necesita para montar el juego',
    eng_line: 'Nico Engine · en desarrollo', eng_tags: 'En camino, un motor para todos los clásicos:',
    upd_label: 'Actualizaciones', upd_one: 'Actualización', upd_title: 'Actualizaciones listas', upd_all: 'Actualizar todo', upd_finish: 'Terminar la actualización',
    upd_launcher: 'El propio launcher', upd_busy: 'Actualizando...',
    upd_all_skipped: 'Sin actualizar: {names}. Un juego abierto no se puede actualizar: ciérralo y pulsa Actualizar.',
    upd_all_stopped: '{name} no se actualizó y Actualizar todo se ha parado. Quedan {n}: vuelve a pulsar Actualizar todo cuando este esté arreglado.',
    upd_all_launcher_waits: 'El launcher tampoco se ha actualizado todavía: espera en Actualizaciones.',
    eng_editor: 'Editor de niveles', eng_mods: 'Mods', eng_shared: 'Mejoras compartidas', eng_new: 'Juegos nuevos', eng_how: 'Cómo funciona',
    eng_badge: 'Nico Engine', eng_first: 'El primero en Nico Engine', eng_on: 'En Nico Engine', eng_already: 'Ya en el motor:',
    eng_tip: 'Funciona con Nico Engine', eng_tip_parts: 'En Nico Engine: {parts}', eng_part_renderer: 'renderer',
    eng_band_all: '{name} funciona con {b}, el núcleo compartido al que van pasando todos los recomps de Nico.', eng_band_all_b: 'Nico Engine',
    eng_band_parts: '{name} ya usa {b}, el núcleo compartido al que van pasando todos los recomps de Nico.', eng_band_parts_b: '{parts} de Nico Engine',
    eng_band_renderer: '{name} ya dibuja con {b}, el núcleo compartido al que van pasando todos los recomps de Nico.', eng_band_renderer_b: 'el renderer de Nico Engine',
    side_search: 'Buscar en {n} juegos', side_pinned: 'Fijados', side_recent: 'Jugados hace poco', side_all: 'Los {n} juegos',
    side_pin_hint: 'Fija un juego desde su página para tenerlo aquí.', side_none: 'Ningún juego coincide', side_fold: 'Mostrar u ocultar',
    side_drag: 'Arrastra para ordenar', pin_on: 'Fijar en la barra lateral', pin_off: 'Quitar de la barra lateral', pinned_done: '{name} está fijado en la barra lateral',
    get_title: 'Consigue el juego', get_text: '{name} se construye con tu propia copia de {game}. Se vende en {store}.',
    get_btn: 'Ver en {store}', get_note: 'El launcher nunca descarga el juego: lo compras allí y luego lo eliges aquí.',
    nav_home: 'Inicio', home_news: 'Últimas noticias', side_games: 'Colección',
    xmas_greet: 'Feliz Navidad de parte de snicolast', season_title: 'Decoración de temporada',
    season_help: 'Nieve, luces y un gorro de Papá Noel, hasta el {day}.', season_on: 'Sí', season_off: 'No',
    home_more: 'Noticias anteriores', home_video_watch: 'Ver en YouTube', home_video_play: 'Reproducir aquí',
    video_blocked: 'Este vídeo no se puede ver dentro del launcher.',
    home_empty: 'No se han podido cargar las noticias. Comprueba la conexión y pulsa Actualizar lista.',
    today: 'Hoy', yesterday: 'Ayer',
    sort_label: 'Orden de los juegos', sort_custom: 'Mi orden', sort_name: 'A–Z', sort_recent: 'Jugados hace poco',
    lib_drag: 'Arrastra un juego para moverlo.', show_hidden: 'Ver ocultos ({n})',
    m_hide: 'Ocultar de la biblioteca', m_hide_sub: 'También de la barra lateral y de Inicio', m_unhide: 'Mostrar en la biblioteca',
    soon: 'Próximamente', soon_when: 'Llega {when}', wip_short: 'WIP', soon_state: 'Aún no ha salido',
    soon_note: 'Aún no ha salido: por ahora no hay nada que instalar ni jugar. Cuando salga, aparecerá aquí como los demás.',
    plat_windows: 'Windows', plat_macos: 'macOS', plat_linux: 'Linux',
    platforms: 'Plataformas', plat_here: 'Se instala y juega aquí', plat_github: 'Se instala desde GitHub', plat_soon: 'Próximamente',
    plat_and: ' y ',
    do_hide: 'Ocultar', do_unhide: 'Volver a mostrar', chip_hidden: 'Oculto', hidden_done: '{name} está oculto. Los ocultos se ven desde la Biblioteca.', undo: 'Deshacer',
    all_hidden: 'Todos tus juegos están ocultos.',
    played_today: 'Jugado hoy', played_yesterday: 'Jugado ayer', played_days: 'Jugado hace {n} días', played_never: 'Sin jugar todavía',
    settings_damaged: 'No se pudo leer el archivo de ajustes:',
    ach_title: 'Logros', ach_view_all: 'Ver todos', ach_count: '{n} de {total} desbloqueados', ach_unlocked_on: 'Desbloqueado el {date}', ach_locked: 'Bloqueado',
    ach_toast_one: '{name}: logro desbloqueado, {ach}', ach_toast_many: '{name}: {n} logros desbloqueados',
    act_setup: 'instalación', act_build: 'compilación', act_update: 'actualización',
    nav_feedback: 'Opiniones', fb_sub: '¿Algo falla, o tienes una idea para mejorar un juego o el launcher? Las dos cosas van a GitHub, donde todo el mundo puede seguirlas.',
    fb_see_all: 'Ver fallos e ideas',
    fb_bug_title: 'Informar de un fallo', fb_bug_text: 'Un juego o el launcher no funciona como debe: se cierra, se ve mal o falla una instalación.',
    fb_idea_title: 'Proponer una mejora', fb_idea_text: 'Un cambio que te gustaría en un juego o en el launcher: un ajuste, un control, algo nuevo.',
    fb_recomp_title: 'Proponer un recomp', fb_recomp_text: '¿Qué juego de recreativa o consola te gustaría ver funcionando de forma nativa?',
    fb_recomp_warn: 'Solo el nombre del juego: nada de ROMs, archivos del juego ni enlaces a ellos.',
    fb_talk_title: 'Contacto', fb_talk_text: 'Solo temas de negocio y casos concretos: colaboraciones, prensa, licencias o cuestiones legales.',
    fb_where_issue: 'Público, abre un informe en GitHub', fb_where_idea: 'Público, abre una sugerencia en GitHub', fb_where_private: 'Privado, para negocio y casos concretos',
    fb_sent_title: 'Lo que va con tu mensaje', fb_sent_text: 'Se añade solo, para que nadie tenga que preguntarlo. Lo ves en el formulario antes de enviarlo, y un informe de fallo aún se puede editar en GitHub.',
    fb_launcher: 'Launcher', fb_system: 'Windows', fb_cpu: 'Procesador', fb_gpu: 'Gráfica', portable: 'portátil',
    fb_installed: 'Instalado', fb_portable: 'Portátil',
    fb_rules_title: 'Antes de escribir',
    fb_rule_roms: 'Nunca compartas ROMs, archivos del juego ni enlaces a ellos. Los mensajes que lo hagan se borran.',
    fb_rule_private: 'Los fallos y las ideas son públicos en GitHub. Los mensajes de Contacto son privados: solo los lee snicolast.',
    fb_rule_one: 'Un fallo o una idea por informe, para poder seguir y cerrar cada uno.',
    fb_rule_account: 'Para los fallos y las ideas hace falta una cuenta gratuita de GitHub. Contacto se envía desde aquí, sin cuenta.',
    ann_title: 'Avisos', ann_new: 'Aviso nuevo', ann_new_many: '{n} avisos nuevos', ann_label: 'Aviso',
    ann_important: 'Importante', ann_of: '{i} de {n}', ann_prev: 'Anterior', ann_next: 'Siguiente',
    cl_badge: 'Actualizado', cl_title: 'Novedades de {name}', cl_one: '1 actualización', cl_many: '{n} actualizaciones',
    cl_latest: 'Última', cl_all: 'Todas las novedades', cl_title_launcher: 'Novedades de NicoLauncher',
    cl_ready: 'Actualización disponible', cl_go: 'Actualizar ahora', cl_later: 'Ahora no', updated_toast: '{name} está al día.',
    fb_report_this: 'Informar de este fallo', fb_report_game: 'Informar de un fallo',
    fb_bug_lead: 'Cuenta con tus palabras qué pasó. Las versiones y el registro se añaden solos.',
    fb_idea_lead: 'Cuenta qué cambiarías y por qué sería mejor.',
    fb_talk_lead: 'Solo para temas de negocio y casos concretos: colaboraciones, prensa, licencias o cuestiones legales. No es atención al usuario: los fallos y las ideas van a GitHub, donde se responden antes y ayudan a todo el mundo.',
    fb_subject: 'Asunto', fb_subject_ph: 'En pocas palabras, de qué se trata', fb_message: 'Mensaje', fb_message_ph: 'Quién eres y de qué se trata.',
    fb_min: 'Faltan {n} caracteres', fb_is_idea: '¿Una idea?', fb_to_idea: 'Proponer una mejora',
    fb_talk_confirm: 'No es un fallo ni una idea para un juego o el launcher: eso va a GitHub.',
    fb_recomp_lead: 'Di qué juego te gustaría ver recompilado para PC.',
    fb_where: '¿Dónde está?', fb_title_label: 'Título', fb_title_ph: 'En pocas palabras, qué falla',
    fb_what: '¿Qué pasó?', fb_what_ph: 'Qué hiciste, qué esperabas y qué pasó en cambio.',
    fb_idea_ph: 'En pocas palabras, tu idea', fb_idea_what: 'Tu idea', fb_idea_what_ph: 'Qué haría y cómo la usarías.',
    fb_attach: 'Se añade solo', fb_attach_log: 'Registro de la última {action}, falló {when}',
    fb_go: 'Seguir en GitHub',
    fb_go_note: 'GitHub se abre en tu navegador con todo esto rellenado. No se envía nada hasta que pulses Submit allí.',
    fb_recomp_name: 'Juego', fb_recomp_name_ph: 'Nombre del juego', fb_recomp_system: 'Sistema original', fb_recomp_system_ph: 'Placa de recreativa o consola, p. ej. Sega Model 2',
    fb_recomp_why: '¿Por qué este?', fb_recomp_why_ph: 'Qué lo hace especial y qué te gustaría que tuviera en PC.',
    fb_recomp_public: 'Se miran todas las propuestas, pero no se promete ningún juego.',
    fb_contact: 'Tu contacto (opcional)', fb_contact_ph: 'Email, si prefieres que te respondan ahí',
    fb_private_note: 'Solo lo lee snicolast. No se publica en ningún sitio.',
    fb_send: 'Enviar', fb_sending: 'Enviando…', fb_is_bug: '¿Algo no funciona?', fb_to_bug: 'Mejor informa de un fallo',
    fb_ok_title: 'Enviado. ¡Gracias!', fb_ok_text: 'snicolast lee todos los mensajes. Si hay respuesta, sale aquí mismo, en Opiniones, en Tus mensajes.',
    fb_queued_title: 'Guardado, se enviará más tarde', fb_queued_text: 'El buzón no ha respondido ahora mismo. Tu mensaje se guarda y el launcher lo envía solo cuando el buzón vuelva.',
    fb_limited: 'Demasiados mensajes en poco tiempo. Prueba dentro de un rato: tu texto sigue aquí.',
    fb_failed: 'No se ha podido enviar: {err}',
    fb_outbox_one: 'Hay 1 mensaje esperando para enviarse.', fb_outbox_many: 'Hay {n} mensajes esperando para enviarse.',
    fb_unavailable: 'Contacto no está disponible ahora mismo.',
    fb_launcher_name: 'El launcher', fb_not_installed: 'sin instalar',
    fbr_title: 'Tus mensajes', fbr_text: 'Lo que has enviado desde aquí. Cuando snicolast responda, la respuesta sale aquí y solo la ves tú.',
    fbr_replied: 'snicolast ha respondido', fbr_sent: 'Enviado', fbr_waiting: 'Esperando para enviarse',
    fbr_head: 'snicolast te ha respondido', fbr_about: 'Sobre tu mensaje',
    fbr_private: 'Esta respuesta solo la ves tú. Al cerrarla, snicolast sabrá que te ha llegado.',
    fbr_write: 'Contestar', fbr_write_ph: 'Tu respuesta. Le llega a snicolast como un mensaje de Contacto, y lo que te conteste sale en Tus mensajes.',
    fbr_send: 'Enviar respuesta', fbr_you: 'Tu respuesta', fbr_sent_ok: 'Enviado. Si snicolast te contesta, sale en Tus mensajes.',
    fbr_toast_many: 'snicolast ha respondido a {n} de tus mensajes', fbr_read: 'Leer',
    fbr_more: 'Ver {n} más',
    fbr_days: 'hace {n} días',
    brand_tag: 'Un proyecto de preservación',
    nav_about: 'Sobre Nico', nav_roadmap: 'Hoja de ruta', hw_other: 'Otros',
    mission_over: 'Nico · Proyecto de preservación de juegos', mission_title: 'Clásicos 3D,\nvivos.',
    mission_sub: 'Clásicos 3D de arcade y de PC: el código original, recompilado a programas nativos y rehecho para las pantallas y mandos de hoy. Tú pones tu copia; el launcher compila el juego en tu PC.',
    stat_titles: 'títulos en la colección', stat_playable: 'jugables hoy', stat_boards: 'plataformas de hardware', stat_bytes: 'de datos del juego enviados', stat_bytes_n: '0 bytes',
    home_collection: 'La colección', home_collection_sub: 'Agrupados por la máquina en la que salió cada juego. Elige una para ver sus juegos.', hw_count: '{n} juegos', hw_count1: '1 juego', hw_none: 'Sin juegos aún', hw_none_text: 'Ahora mismo no hay nada de este sistema en marcha.', hw_original: 'Hardware original', social_on: 'en YouTube', social_channel: 'Ver el canal', social_latest: 'Último vídeo',
    social_featured: 'Vídeo destacado',
    stage_radar: 'En el radar', stage_research: 'Investigación', stage_recompiling: 'En desarrollo', stage_preview: 'Preview', stage_playable: 'Jugable', stage_polished: 'Pulido',
    hw_years: 'Años', hw_cpu: 'CPU', hw_graphics: 'Gráficos',
        rm_sub: 'Los juegos en camino del hardware original a tu PC. Cuando uno ya se juega bien, pasa a la Biblioteca. Sigue uno para enterarte cuando avance.',
    rm_radar: 'Juegos que se mirarán después. Aún sin empezar.', rm_research: 'Estudiando el hardware y el código originales.',
    rm_recompiling: 'Recompilándose y poniéndose en marcha. Aún no se puede jugar.', rm_preview: 'Se juega de principio a fin. Con detalles por pulir.',
    rm_empty: 'Nada por ahora.', follow: 'Seguir', following: 'Siguiendo', follow_moved: '{name} ha pasado a {stage}',
    follow_hint: 'Entérate cuando pase a otra fase', following_hint: 'Dejar de seguir',
    tab_overview: 'Resumen', tab_news: 'Novedades', tab_record: 'Preservación',
    about_game: 'Sobre el juego', how_plays: 'Cómo se juega', what_adds: 'Lo que añade Nico', at_glance: 'De un vistazo', made_by: 'Hecho por',
    g_original: 'Original', g_released: 'Lanzamiento', g_genre: 'Género', g_hardware: 'Hardware', g_stage: 'Fase',
    based_on: 'Basado en {name}', all_news: 'Todas las noticias', more_news: 'Y {n} cambios más.',
    rec_title: 'Ficha de preservación', rec_method: 'Método', rec_method_v: 'Recompilación estática a C++, no emulación',
    rec_engine: 'Motor', rec_engine_own: 'Su propio núcleo moderno', rec_engine_moving: 'pasando a Nico Engine', rec_engine_nico: 'Nico Engine',
    rec_source: 'Código fuente', rec_steps: 'Analizado|Recompilado|Jugable|Pulido',
    rec_keep: 'Se conserva tal cual', rec_keep_list: 'La lógica y los tiempos del juego original|Las fases, personajes y físicas originales|El sonido y la música originales',
    rec_new: 'Rehecho para hoy', rec_new_list: 'Pantalla ancha real, cualquier resolución|Mandos modernos|Actualizaciones desde el launcher',
    rec_own: 'Compilado en este PC a partir de tu copia del juego. Nico solo distribuye código: ni ROMs ni datos del juego.',
    ab_title: 'Conserva los juegos.\nReconstruye la máquina.',
    ab_sub: 'Las placas arcade se mueren y los juegos de PC antiguos dejan de funcionar, y los juegos se van con ellos. Nico convierte el código original de clásicos 3D, de arcade y de PC, en programas nativos, juego a juego, y los mantiene vivos en el hardware de hoy: pantalla ancha, alta resolución, mandos modernos. Código abierto y gratis, compilado a partir de la copia que tienes.',
    ab_how: 'Cómo se hace un juego Nico',
    ab_p1: 'El original', ab_p1_t: 'El programa del propio juego, de arcade o de PC, de tu copia. No te mandamos nada de él.',
    ab_p2: 'Recompilación estática', ab_p2_t: 'El código de la CPU original se traduce una vez a C++. No hay emulador mientras juegas.',
    ab_p3: 'Un núcleo moderno', ab_p3_t: 'Gráficos Vulkan, sonido, controles, pantalla ancha, trazado de rayos. Hoy cada juego tiene el suyo; pasarán a Nico Engine a medida que crezca.',
    ab_p4: 'Un juego nativo de PC', ab_p4_t: 'El launcher lo compila en tu PC, lo mantiene al día y lo abre.',
    ab_eco: 'El ecosistema Nico', ab_here: 'Estás aquí', ab_wip: 'En desarrollo',
    ab_launcher: 'Distribución', ab_launcher_t: 'Instala, compila y actualiza cada juego. La puerta de entrada para los jugadores.', ab_launcher_l: 'Instalación en un clic desde tu copia|Noticias, actualizaciones y logros|Tus comentarios directos al equipo',
    ab_engine: 'Núcleo compartido', ab_engine_t: 'El núcleo compartido que se está construyendo. Cada recomp pasará a él uno a uno, para que un arreglo en un juego llegue a todos.',
    ab_engine_on: 'Juegos en el motor', ab_engine_of: '{n} de {total}', ab_engine_foot: 'Núcleo propio hoy · pasando de uno en uno',
    ab_inbox: 'Administración', ab_inbox_t: 'Donde llegan y se responden los comentarios, fallos e incidencias de cada juego.', ab_inbox_l: 'Comentarios privados y respuestas|Incidencias de todos los repositorios|Herramientas de versiones y noticias',
    ab_stand: 'Lo que defendemos',
    ab_s1: 'Nunca datos del juego', ab_s1_t: 'Solo distribuimos código. Ni ROMs, ni imágenes, ni sonidos de los juegos.',
    ab_s2: 'Tu propia copia', ab_s2_t: 'Cada juego se compila en tu PC a partir de la copia que tienes.',
    ab_s3: 'Código abierto', ab_s3_t: 'Cada línea es pública en GitHub, con licencia MIT y condiciones extra.',
    ab_s4: 'Gratis, no se vende', ab_s4_t: 'Sin precio ni anuncios. Las donaciones son opcionales y no dan nada a cambio.',
    ab_s5: 'Los titulares, primero', ab_s5_t: 'Un proyecto no oficial de fans. Se atiende cualquier petición de un titular de derechos.',
    ab_n_games: 'juegos jugables', ab_n_boards: 'plataformas estudiadas', ab_n_free: 'Gratis', ab_n_free_t: 'sin precio ni anuncios', ab_n_people: 'colaboradores',
    ab_rh_over: 'Para titulares de derechos y socios', ab_rh_title: 'Recupera tus clásicos 3D, oficialmente.',
    ab_rh_text: 'El mismo proceso que mueve estos recomps de fans puede dar versiones oficiales, nativas y modernas para PC de clásicos 3D a partir de su código original, con el editor original al mando. Si tienes un catálogo que merece conservarse, nos encantaría hablar.',
    ab_rh_contact: 'Contactar con el proyecto', ab_partners: 'Socios oficiales',
    ab_slot_studio: 'Tu estudio aquí', ab_slot_museum: 'Museo o archivo', ab_slot_hardware: 'Fabricante de hardware',
    ab_partners_none: 'Nico aún no tiene socios oficiales. Todo esto es un proyecto no oficial de fans, sin relación ni respaldo de ninguna empresa de videojuegos.',
  },
};

let snap = null;          // last snapshot from the Rust side
let lang = 'en';
let view = 'home';
let current = null;       // project id shown in the project view
let task = null;          // { project, name, action, done, ok, step, total, label, started }
let logOpen = false;
let timer = null;

const ICONS = {
  home: '<path d="M4 11l8-7 8 7v8a1 1 0 0 1-1 1h-4v-6h-6v6H5a1 1 0 0 1-1-1z"/>',
  list: '<path d="M3 5h18M3 12h18M3 19h18"/>',
  grid: '<rect x="3" y="3" width="7" height="7" rx="1.5"/><rect x="14" y="3" width="7" height="7" rx="1.5"/><rect x="3" y="14" width="7" height="7" rx="1.5"/><rect x="14" y="14" width="7" height="7" rx="1.5"/>',
  sliders: '<path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0"/><circle cx="16" cy="6" r="2"/><circle cx="10" cy="12" r="2"/><circle cx="18" cy="18" r="2"/>',
  heart: '<path d="M12 20s-7-4.4-7-10a4 4 0 0 1 7-2.6A4 4 0 0 1 19 10c0 5.600-7 10-7 10z"/>',
  refresh: '<path d="M20 11a8 8 0 1 0-2.3 5.700"/><path d="M20 4v7h-7"/>',
  folder: '<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  back: '<path d="M15 5l-7 7 7 7"/>',
  github: '<path d="M9 19c-4 1.300-4-2-6-2.500M15 22v-3.500a3 3 0 0 0-.8-2.300c2.800-.3 5.800-1.400 5.800-6.200a4.800 4.800 0 0 0-1.300-3.300 4.500 4.500 0 0 0-.1-3.300s-1.100-.3-3.500 1.300a12 12 0 0 0-6.200 0C6.500 1.100 5.400 1.400 5.400 1.400a4.500 4.500 0 0 0-.1 3.300A4.800 4.800 0 0 0 4 8c0 4.800 3 5.900 5.800 6.200A3 3 0 0 0 9 16.500V22"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 7.600v.200"/>',
  shield: '<path d="M12 3l8 3v6c0 5-3.500 8-8 9-4.500-1-8-4-8-9V6z"/><path d="M9 12l2 2 4-4"/>',
  coffee: '<path d="M5 9h11v5a5 5 0 0 1-5 5h-1a5 5 0 0 1-5-5z"/><path d="M16 10h1.500a2.500 2.500 0 0 1 0 5H16"/><path d="M8 3v2.500M11.500 3v2.500"/>',
  discord: '<path fill="currentColor" stroke="none" d="M20.317 4.3698a19.7913 19.7913 0 00-4.8851-1.5152.0741.0741 0 00-.0785.0371c-.211.3753-.4447.8648-.6083 1.2495-1.8447-.2762-3.68-.2762-5.4868 0-.1636-.3933-.4058-.8742-.6177-1.2495a.077.077 0 00-.0785-.037 19.7363 19.7363 0 00-4.8852 1.515.0699.0699 0 00-.0321.0277C.5334 9.0458-.319 13.5799.0992 18.0578a.0824.0824 0 00.0312.0561c2.0528 1.5076 4.0413 2.4228 5.9929 3.0294a.0777.0777 0 00.0842-.0276c.4616-.6304.8731-1.2952 1.226-1.9942a.076.076 0 00-.0416-.1057c-.6528-.2476-1.2743-.5495-1.8722-.8923a.077.077 0 01-.0076-.1277c.1258-.0943.2517-.1923.3718-.2914a.0743.0743 0 01.0776-.0105c3.9278 1.7933 8.18 1.7933 12.0614 0a.0739.0739 0 01.0785.0095c.1202.099.246.1981.3728.2924a.077.077 0 01-.0066.1276 12.2986 12.2986 0 01-1.873.8914.0766.0766 0 00-.0407.1067c.3604.698.7719 1.3628 1.225 1.9932a.076.076 0 00.0842.0286c1.961-.6067 3.9495-1.5219 6.0023-3.0294a.077.077 0 00.0313-.0552c.5004-5.177-.8382-9.6739-3.5485-13.6604a.061.061 0 00-.0312-.0286zM8.02 15.3312c-1.1825 0-2.1569-1.0857-2.1569-2.419 0-1.3332.9555-2.4189 2.157-2.4189 1.2108 0 2.1757 1.0952 2.1568 2.419 0 1.3332-.9555 2.4189-2.1569 2.4189zm7.9748 0c-1.1825 0-2.1569-1.0857-2.1569-2.419 0-1.3332.9554-2.4189 2.1569-2.4189 1.2108 0 2.1757 1.0952 2.1568 2.419 0 1.3332-.946 2.4189-2.1568 2.4189Z"/>',
  youtube: '<rect x="2.5" y="5.5" width="19" height="13" rx="4"/><path d="M10 9.200v5.600l5-2.800z" fill="currentColor" stroke="none"/>',
  play: '<path d="M7 4.500v15l13-7.500z" fill="currentColor" stroke="none"/>',
  download: '<path d="M12 4v11M7 11l5 5 5-5M5 20h14"/>',
  file: '<path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z"/><path d="M14 3v5h5"/>',
  hammer: '<path d="M14 6l4 4M3 21l9-9M12 4l8 8-3 3-8-8z"/>',
  up: '<path d="M12 20V8M7 13l5-5 5 5M5 4h14"/>',
  check: '<path d="M5 12.5l4.500 4.500L19 7"/>',
  trash: '<path d="M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3"/>',
  trophy: '<path d="M8 4h8v5a4 4 0 0 1-8 0z"/><path d="M8 6H5a3 3 0 0 0 3 4.500M16 6h3a3 3 0 0 1-3 4.500"/><path d="M12 13v4M9 20h6M10 17h4"/>',
  lock: '<rect x="5" y="11" width="14" height="9" rx="2"/><path d="M8 11V8a4 4 0 0 1 8 0v3"/>',
  mail: '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M3.500 6.500l8.500 6.500 8.500-6.500"/>',
  chat: '<path d="M4 5.5A1.500 1.500 0 0 1 5.500 4h13A1.500 1.500 0 0 1 20 5.500v9a1.500 1.500 0 0 1-1.500 1.500H10l-4.500 4v-4h0A1.500 1.500 0 0 1 4 14.500z"/><path d="M8.500 9h7M8.500 12h4"/>',
  bug: '<rect x="7" y="8" width="10" height="12" rx="5"/><path d="M9 8a3 3 0 0 1 6 0M12 12v8M3 13h4M17 13h4M4 7l3 2.500M20 7l-3 2.500M4 19l3-2.500M20 19l-3-2.500"/>',
  bulb: '<path d="M9 18h6M10 21h4"/><path d="M12 3a6 6 0 0 0-3.500 10.900c.6.5 1 1.200 1 2.100h5c0-.9.4-1.600 1-2.100A6 6 0 0 0 12 3z"/>',
  joystick: '<rect x="3" y="15" width="18" height="6" rx="2"/><path d="M12 15V9"/><circle cx="12" cy="6" r="3"/><path d="M7 18h2"/>',
  ban: '<circle cx="12" cy="12" r="8.500"/><path d="M6 6l12 12"/>',
  search: '<circle cx="11" cy="11" r="6.500"/><path d="M16 16l4.500 4.500"/>',
  megaphone: '<path d="M3.5 10.5v3a1.500 1.500 0 0 0 1.500 1.500H7l9 4.500V4.500L7 9H5a1.500 1.500 0 0 0-1.500 1.500z"/><path d="M7.500 15l1.300 4.500h2.400l-1-4"/><path d="M19 9.500a3.500 3.500 0 0 1 0 5"/>',
  chevl: '<path d="M15 6l-6 6 6 6"/>',
  chevr: '<path d="M9 6l6 6-6 6"/>',
  type: '<path d="M5 7V5h14v2M12 5v14M9 19h6"/>',
  expand: '<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/>',
  image: '<rect x="3" y="4" width="18" height="16" rx="2.5"/><circle cx="9" cy="10" r="1.8"/><path d="M21 16.5l-5.5-5.5L5 20"/>',
  move: '<path d="M12 3v18M3 12h18M12 3l-3 3M12 3l3 3M12 21l-3-3M12 21l3-3M3 12l3-3M3 12l3 3M21 12l-3-3M21 12l-3 3"/>',
  pencil: '<path d="M4 20h4L19 9a2.100 2.100 0 0 0-4-4L4 16z"/><path d="M13.500 6.500l4 4"/>',
  gear: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z"/>',
  shortcut: '<path d="M8 18v-5a4 4 0 0 1 4-4h6"/><path d="M14 5l4 4-4 4"/>',
  monitor: '<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/>',
  eye: '<path d="M2.500 12S6 5.500 12 5.500 21.500 12 21.500 12 18 18.500 12 18.500 2.500 12 2.500 12z"/><circle cx="12" cy="12" r="3"/>',
  eyeoff: '<path d="M10.600 5.600A9.700 9.700 0 0 1 12 5.500c6 0 9.500 6.500 9.500 6.500a17 17 0 0 1-2.600 3.400M6.400 6.900C3.900 8.600 2.500 12 2.500 12S6 18.500 12 18.500c1.900 0 3.500-.6 4.900-1.500"/><path d="M9.900 9.900a3 3 0 0 0 4.200 4.200M3 3l18 18"/>',
  close: '<path d="M6 6l12 12M18 6L6 18"/>',
  send: '<path d="M21 3L10.5 13.5"/><path d="M21 3l-6.500 18-4-7.500L3 9.500z"/>',
  book: '<path d="M4 5a2 2 0 0 1 2-2h13v16H6a2 2 0 0 0-2 2z"/><path d="M4 19V5M8 7h7"/>',
  map: '<path d="M9 4L3 6v14l6-2 6 2 6-2V4l-6 2z"/><path d="M9 4v14M15 6v14"/>',
  disc: '<circle cx="12" cy="12" r="9"/><circle cx="12" cy="12" r="2.5"/>',
  code: '<path d="M8 8l-4 4 4 4M16 8l4 4-4 4M13.5 5l-3 14"/>',
  box: '<path d="M21 8l-9-5-9 5 9 5 9-5z"/><path d="M3 8v8l9 5 9-5V8M12 13v8"/>',
  // The Nico Engine mark as a flat shape, for the small places; the metal
  // logo (img/nico-engine.png) is used where there is room
  nicoengine: '<svg viewBox="-18 0 668 668" fill="currentColor" stroke="none"><path d="M0 369V290C0 160 70 93 200 93h88v154h-85q-40 0-40 40v82z"/><path class="eng-flag" d="M302 93h94V15q0-14 14-14h96l110 124q9 11 9 25v205q0 13-13 13H478v-81q0-40-40-40H302z"/><path d="M0 379h163v113q0 40 40 40h235q40 0 40-40V379h152v91c0 120-70 197-200 197H200C70 667 0 590 0 470z"/><path fill-rule="evenodd" d="M236 265h72v48h30v-48h72v48h48v154h-48v43h-72v-43h-30v43h-72v-43h-49V313h49zM254 372v40h41v-40zM350 372v40h41v-40z"/></svg>',
  engine: '<circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M2 12h3M19 12h3M4.9 19.1L7 17M17 7l2.1-2.1"/>',
  inbox: '<path d="M3 13h5l1.5 3h5L16 13h5"/><path d="M5 5h14l2 8v6a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1v-6z"/>',
  scale: '<path d="M12 4v16M7 20h10M5 8h14M5 8l-3 6a3 3 0 0 0 6 0zM19 8l-3 6a3 3 0 0 0 6 0z"/>',
  bell: '<path d="M6 16V11a6 6 0 0 1 12 0v5l2 2H4z"/><path d="M10 20a2 2 0 0 0 4 0"/>',
  pin: '<path d="M9 3h6l-1 6 3.5 3.5h-11L10 9z"/><path d="M12 12.5V21"/>',
  chevd: '<path d="M6 9l6 6 6-6"/>',
  alert: '<path d="M12 3.5l9.500 16.500h-19z"/><path d="M12 10v4.500M12 17.300v.200"/>',
  hdd: '<rect x="3" y="13" width="18" height="7" rx="2"/><path d="M5 13l2.500-8h9l2.500 8M7 16.500h.2M10.500 16.500h.2"/>',
  external: '<path d="M14 4h6v6M20 4l-9 9"/><path d="M18 14v4a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h4"/>',
};
const icon = (name) => {
  const s = document.createElement('span');
  s.className = 'ico';
  s.innerHTML = `<svg viewBox="0 0 24 24">${ICONS[name]}</svg>`;
  return s;
};

const $ = (id) => document.getElementById(id);
const t = (key, vars = {}) =>
  (STR[lang][key] ?? STR.en[key] ?? key).replace(/\{(\w+)\}/g, (_, k) => vars[k] ?? '');

function el(tag, props = {}, ...children) {
  const node = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k === 'class') node.className = v;
    else if (k === 'onclick') node.addEventListener('click', v);
    else if (v !== false && v != null) node.setAttribute(k, v === true ? '' : v);
  }
  for (const c of children) if (c != null) node.append(c);
  return node;
}

// The project's own pictures come from its repository on GitHub. Until one
// loads (or with no connection) a gradient made from its id stands in.
function gradient(p) {
  let h = 0;
  for (const ch of p.id) h = (h * 31 + ch.charCodeAt(0)) % 360;
  return `linear-gradient(135deg, hsl(${h} 50% 26%), hsl(${(h + 50) % 360} 55% 12%))`;
}
function picture(src, cls) {
  const img = el('img', { src, alt: '', class: cls || '', draggable: 'false' });
  // One this window has already shown is there at once: it does not fade in
  // again each time the page is drawn anew
  if (img.complete && img.naturalWidth) img.classList.add('in');
  img.addEventListener('load', () => img.classList.add('in'));
  img.addEventListener('error', () => img.remove());
  return img;
}

// The cover or background of a project: the user's own picture (from the
// launcher's pictures folder, through the art: protocol), or else the hero
// from its repository. `focus` is the part of the picture kept in sight when a
// frame cuts it.
const artUrl = (file) => T.core.convertFileSrc(file, 'art');
const artSrc = (p, kind) => (p[kind] ? artUrl(p[kind].file) : p.hero);
const artFocus = (p, kind) => (p[kind] ? `${p[kind].focus[0]}% ${p[kind].focus[1]}%` : '');
function artPicture(p, kind, cls) {
  const src = artSrc(p, kind);
  if (!src) return null;
  const img = picture(src, cls);
  img.style.objectPosition = artFocus(p, kind);
  return img;
}

// The game's icon, square: the user's own (cut where they chose), else the
// one the registry names, else its cover
// An icon with see-through parts (the games' own, or one the user picked
// made so) is shown as it is: nothing behind it, its own corners
const iconClear = (p, a = p.icon) => (a ? !!a.clear : !!p.hub_icon);
function iconPicture(p, a = p.icon) {
  if (!a && !p.hub_icon) return artPicture(p, 'cover');
  const img = picture(a ? artUrl(a.file) : p.hub_icon);
  if (a) img.style.objectPosition = `${a.focus[0]}% ${a.focus[1]}%`;
  return img;
}

// How a game is named in big (game page, Home, its card, its popups): a
// logo (the user's own, or one its registry entry names), or its name as
// lettering. Lettering when the user chose it, when there is no logo, and
// when the logo does not load (no connection)
const logoSrc = (p) => (p.logo_art ? artUrl(p.logo_art.file) : p.logo);
const showsLogo = (p) => !!logoSrc(p) && !p.text_title;
function gameMark(p, cls, textCls) {
  if (!showsLogo(p)) return titleText(p, textCls);
  const img = el('img', { src: logoSrc(p), alt: '', class: cls || '', draggable: 'false' });
  // Its proportions, for the places that size every logo to the same area
  img.addEventListener('load', () => { img.style.setProperty('--ar', (img.naturalWidth / img.naturalHeight || 2).toFixed(3)); img.classList.add('in'); });
  img.addEventListener('error', () => img.replaceWith(titleText(p, textCls)));
  return img;
}
// The name as a title: the user's own name (or the registry's), large and
// condensed, over a short accent line. "Main: Sub" or "Main - Sub" sets the
// second part as a smaller line under the first. A long name is set smaller
// and may take two lines
function titleText(p, cls) {
  const m = /^(.+?)\s*(?::|\s[-–—])\s+(.+)$/.exec(p.name);
  const main = m ? m[1] : p.name;
  const size = main.length <= 12 ? 'l' : main.length <= 20 ? 'm' : 's';
  return el('div', { class: `wordmark ${size} ${cls || ''}`, role: 'img', 'aria-label': p.name },
    el('span', { class: 'wm-main' }, main),
    m ? el('span', { class: 'wm-sub' }, m[2]) : null);
}

// A message in the corner: something went wrong, or (good) something the
// user asked for is done
// A web page in the user's browser. A failure says so instead of leaving the
// click without any effect
function openLink(url) {
  T.opener.openUrl(url).catch((e) => toast(t('link_failed', { url, error: e })));
}

// The newest video plays first in a player over the launcher, from
// youtube-nocookie.com; YouTube itself (and its comments) is one click away,
// in the user's browser. Closing the player stops the video. A video whose
// owner does not let it play elsewhere says so, with the same way out.
const YT_EMBED = 'https://www.youtube-nocookie.com';

// The video's picture, the largest YouTube has: a size it lacks comes back as
// a 120x90 grey stand-in (or an error), and then the next one is tried
function videoPicture(video) {
  const sizes = [...(video.thumbnails || [])];
  const img = el('img', { alt: '', draggable: 'false' });
  const next = () => { if (sizes.length) img.src = sizes.shift(); else img.remove(); };
  img.addEventListener('load', () => { if (img.naturalWidth <= 120) next(); });
  img.addEventListener('error', next);
  next();
  return img;
}
let videoClose = null;
function watchVideo(video) {
  const id = video.id || (/[?&]v=([\w-]{11})/.exec(video.url) || [])[1];
  if (!id || !/^[\w-]{11}$/.test(id)) { openLink(video.url); return; }
  if (videoClose) videoClose();
  const params = new URLSearchParams({ autoplay: '1', rel: '0', playsinline: '1', enablejsapi: '1', hl: lang });
  if (/^https?:/.test(location.origin)) params.set('origin', location.origin);
  const frame = el('iframe', {
    src: `${YT_EMBED}/embed/${id}?${params}`, title: video.title,
    allow: 'autoplay; encrypted-media; picture-in-picture; fullscreen', allowfullscreen: '',
    referrerpolicy: 'strict-origin-when-cross-origin',
  });
  const screen = el('div', { class: 'vp-frame' }, frame);
  const onYouTube = () => { close(); openLink(video.url); };
  const blocked = () => {
    if (screen.classList.contains('blocked')) return;
    screen.classList.add('blocked');
    screen.replaceChildren(videoPicture(video), el('div', { class: 'vp-blocked' },
      el('p', {}, t('video_blocked')),
      el('button', { class: 'btn primary', onclick: onYouTube }, icon('external'), t('home_video_watch'))));
  };
  // The player talks back only once told someone listens: what YouTube's own
  // script does, without loading it
  let heard = false, pings = 0, pinger = null;
  const onMessage = (e) => {
    if (e.origin !== YT_EMBED || e.source !== frame.contentWindow) return;
    let data; try { data = JSON.parse(e.data); } catch { return; }
    heard = true;
    if (data && data.event === 'onError') blocked();
  };
  window.addEventListener('message', onMessage);
  frame.addEventListener('load', () => {
    clearInterval(pinger);
    const ping = () => {
      if (heard || ++pings > 40 || !frame.contentWindow) { clearInterval(pinger); return; }
      frame.contentWindow.postMessage(JSON.stringify({ event: 'listening', id: 1, channel: 'widget' }), YT_EMBED);
    };
    pinger = setInterval(ping, 250);
    ping();
  });
  const node = el('div', { class: 'modal video-modal', role: 'dialog', 'aria-modal': 'true', 'aria-label': video.title },
    el('div', { class: 'vp-box' },
      el('div', { class: 'vp-head' },
        el('div', { class: 'vp-title' }, el('strong', {}, video.title),
          el('span', { class: 'dim small' }, [video.date && dayLabel(video.date), 'YouTube'].filter(Boolean).join(' · '))),
        el('button', { class: 'btn ghost small', onclick: onYouTube }, icon('external'), t('home_video_watch')),
        el('button', { class: 'vp-close', title: t('close'), 'aria-label': t('close'), onclick: () => close() }, icon('close'))),
      screen));
  node.addEventListener('click', (e) => { if (e.target === node) close(); });
  function close() {
    if (videoClose !== close) return;
    videoClose = null;
    clearInterval(pinger);
    window.removeEventListener('message', onMessage);
    node.remove();   // the frame goes with it, and the sound stops
  }
  videoClose = close;
  document.body.append(node);
}

function toast(text, good, action) {
  const node = el('div', { class: 'toast' + (good ? ' good' : ''), onclick: () => node.remove() }, text,
    action ? el('button', { class: 'toast-action', onclick: action.go }, action.label) : null);
  $('toasts').append(node);
  setTimeout(() => node.remove(), 9000);
}

async function call(cmd, args) {
  try {
    return await invoke(cmd, args);
  } catch (e) {
    toast(String(e));
    return undefined;
  }
}

async function update(cmd, args) {
  const s = await call(cmd, args);
  // Folders came or went: what the disk holds is measured again
  if (s && DISK_MOVES.includes(cmd)) diskAt = 0;
  if (s) { snap = s; render(); watchRunning(); }
  return s;
}

// CMake reads [ ] as wildcards and ; as a list separator: nothing builds in a
// folder with them (the engine refuses it too, with the same check)
const badFolder = (path) => /[[\];]/.test(path || '');

async function pickInstallRoot() {
  const path = await T.dialog.open({ directory: true, multiple: false });
  if (!path) return false;
  if (badFolder(path)) { toast(t('bad_folder', { path })); return false; }
  return !!(await update('set_install_root', { path }));
}

function newTask(p, action) {
  task = { project: p.id, name: p.name, action, done: false, ok: false, step: 0, total: 0, label: '', started: Date.now() };
  $('dock-log').textContent = '';
  clearInterval(timer);
  timer = setInterval(renderDock, 1000);
}

// Room on disk: measured by the engine when a page that shows it opens (a
// game's folder holds thousands of files), then kept for a minute
let disk = null, diskAt = 0, diskAsking = null;
const DISK_MOVES = ['uninstall', 'set_install_root', 'set_project_dir'];
function measureDisk(force) {
  if (diskAsking) return diskAsking;
  if (!force && Date.now() - diskAt < 60000) return Promise.resolve(disk);
  diskAt = Date.now();
  diskAsking = invoke('disk_usage').then((d) => { disk = d; diskAt = Date.now(); render(); return d; })
    .catch(() => disk).finally(() => { diskAsking = null; });
  return diskAsking;
}
const diskOf = (id) => (disk ? disk.projects.find((x) => x.id === id) : null);

// "2.4 GB", "580 MB" (as Windows counts them: 1 GB = 1024 MB)
function bytes(n) {
  const mb = n / 1048576;
  if (mb < 1000) return `${Math.max(1, Math.round(mb)).toLocaleString(lang)} MB`;
  const gb = mb / 1024;
  return `${gb.toLocaleString(lang, { maximumFractionDigits: gb < 10 ? 1 : 0 })} GB`;
}

// What installing a game for the first time takes: the game itself (when
// the registry says), and the build kit while it is not there. `here` is
// what lands on the game's drive, `kit` what lands on the kit's other drive
function installNeeds(p) {
  const d = diskOf(p.id);
  if (!d || p.state !== 'not_installed') return null;
  const kit = disk.kit_missing || 0;
  const game = d.needs || 0;
  return { game, kit, here: game + (d.with_kit ? kit : 0), apart: d.with_kit ? 0 : kit, total: game + kit, d };
}

// Before a first install: when a drive is short of what it takes, say so
// and let the user decide (the estimate is only an estimate)
async function roomToInstall(p) {
  const d = await measureDisk(true);
  if (!d) return true;
  const n = installNeeds(p);
  if (!n) return true;
  const short = [];
  if (n.here && n.d.free != null && n.d.free < n.here) short.push({ need: n.here, drive: n.d.drive, free: n.d.free });
  if (n.apart && d.kit_free != null && d.kit_free < n.apart) short.push({ need: n.apart, drive: d.kit_drive, free: d.kit_free });
  if (!short.length) return true;
  return ask({
    title: t('space_title'),
    body: [...short.map((x) => el('p', {}, t('space_body', { name: p.name, need: bytes(x.need), drive: x.drive || '', free: bytes(x.free) }))),
      el('p', { class: 'dim' }, t('space_hint'))],
    go: [t('space_go')], later: t('space_cancel'),
  });
}

// Before the first game: what the build tools are, what they take, where
// they go and when they go away again, so nobody finds 580 MB they did not
// expect. Only while the kit is not there.
async function kitNotice() {
  if (snap.linux_preview) return true;
  const d = disk || (await measureDisk());
  if (!d || !d.kit_missing || d.kit_used) return true;
  return ask({
    title: t('kit_title'),
    body: [el('p', { class: 'dim' }, t('kit_lead')),
      el('ul', { class: 'rules kit' },
        el('li', {}, icon('box'), el('span', {}, t('kit_size', { size: bytes(d.kit_missing) }))),
        el('li', {}, icon('folder'), el('span', {}, t('kit_where', { path: snap.kit_dir }))),
        el('li', {}, icon('trash'), el('span', {}, t(snap.portable ? 'kit_gone_portable' : 'kit_gone'))))],
    go: [t('kit_go')], later: t('cancel'),
  });
}

// True when the task started
async function startTask(p, action, fix) {
  if (snap.linux_preview && action === 'update' && !p.can_rebuild) {
    toast(t('linux_update_input', { file: p.input_label }));
    return false;
  }
  if (action === 'setup' && !snap.install_root && !p.dir) {
    if (!(await pickInstallRoot())) return false;
    p = snap.projects.find((x) => x.id === p.id) || p;
  }
  if (action === 'setup' && p.state === 'not_installed' && !(await kitNotice())) return false;
  if (action === 'setup' && p.state === 'not_installed' && !(await roomToInstall(p))) return false;
  if (badFolder(p.dir)) { toast(t('bad_folder', { path: p.dir })); return false; }
  newTask(p, action);
  task.own = true;
  task.fresh = action === 'setup' && p.state === 'not_installed';
  // Not playable before this task: if it ends playable, the install is over
  task.wasReady = p.state === 'ready';
  // The version before an update: what is newer afterwards is shown
  if (action === 'update') task.fromVersion = Math.max(0, ...p.news.map((e) => e.number));
  task.wasPending = !!p.rebuild_pending;
  const started = await call('start_task', { id: p.id, action, fix: fix || null });
  if (started === undefined) { task = null; clearInterval(timer); }
  await update('snapshot');
  return started !== undefined;
}

// The file dialog for a project's own file: titled with what is asked for and
// showing that kind of file first ("swtrilgy.zip (Rev. A)" -> .zip)
async function addShortcut(p) {
  if ((await call('desktop_shortcut', { id: p.id })) !== undefined) toast(t('shortcut_done', { name: p.name }), true);
}

// The user's own name for a project, kept in their settings only
async function rename(p) {
  const input = el('input', { type: 'text', value: p.name, placeholder: p.default_name, maxlength: 40, spellcheck: 'false' });
  // A game with a logo shows another name in it: the new name can show in
  // its place
  const lettering = logoSrc(p) ? el('input', { type: 'checkbox', checked: !!p.text_title }) : null;
  const asked = ask({
    title: t('rename_title'),
    body: [
      el('p', { class: 'dim' }, t('rename_lead')),
      field(t('rename_label'), input),
      el('p', { class: 'dim small rename-hint' }, t('rename_hint', { name: p.default_name })),
      lettering ? el('label', { class: 'check rename-text' }, lettering, el('span', {}, t('rename_text'))) : null,
    ],
    go: [t('rename_save')], later: t('cancel'),
  });
  input.addEventListener('keydown', (e) => {
    if (e.key !== 'Enter') return;
    e.preventDefault();
    input.closest('.modal-box').querySelector('.modal-actions .btn.primary').click();
  });
  input.focus();
  input.select();
  if (!(await asked)) return;
  await saveName(p, input.value);
  if (lettering && lettering.checked !== !!p.text_title) await setTextTitle(p, lettering.checked);
}

function setTextTitle(p, on) {
  return update('set_project_text_title', { id: p.id, on });
}

async function saveName(p, name) {
  const s = await update('set_project_name', { id: p.id, name });
  const now = s && s.projects.find((x) => x.id === p.id);
  if (now && now.name !== p.name) toast(t('renamed', { name: now.name }), true);
}

// ------------------------------------------------------------ artwork
// The user's own cover and background for a project. A picture picked here is
// copied into the launcher's pictures folder at once, so it can be shown; the
// settings change only on Save, and Cancel deletes what was copied. The two
// are linked while they show the same picture: then the background follows
// the cover, until the background is given a picture of its own.
const ART_EXTENSIONS = ['jpg', 'jpeg', 'png', 'webp', 'ico'];
let artDrop = null;   // the open dialog's handler for a file dropped on the window

function artwork(p) {
  // A picture: its file, its focus, and in the dialog only, the screenshot it
  // was made from (by index), to mark it in the strip
  const copy = (a) => (a ? { file: a.file, focus: [...a.focus], clear: !!a.clear, screen: a.screen } : null);
  const same = (a, b) => (!a && !b) || (!!a && !!b && a.file === b.file && a.focus[0] === b.focus[0] && a.focus[1] === b.focus[1]);
  const draft = { cover: copy(p.cover), background: copy(p.background), logo: copy(p.logo_art), icon: copy(p.icon) };
  // The picture of the user's own, besides the screenshots, for each tab: the
  // one they had, or the last one they picked from their PC
  const own = { cover: copy(p.cover), background: copy(p.background), logo: copy(p.logo_art), icon: copy(p.icon) };
  let linked = same(p.cover, p.background);
  let tab = 'cover';
  let working = false;
  let problem = null;
  const box = el('div', { class: 'modal art-modal', role: 'dialog', 'aria-modal': 'true', 'aria-labelledby': 'aw-title' });
  const hero = $('p-hero');
  const resize = new ResizeObserver(() => {
    if (hero.clientHeight) box.style.setProperty('--aw-ratio', hero.clientWidth / hero.clientHeight);
    checkFrames();
  });
  resize.observe(hero);

  // A null draft uses the game's built-in artwork.
  const shown = (kind) => (kind === 'background' && linked ? draft.cover : draft[kind]);
  const set = (kind, art) => {
    if (kind === 'background' && linked) { linked = false; }
    draft[kind] = art;
  };

  async function prepare(args, done) {
    working = true; problem = null; draw();
    try {
      const art = await invoke('prepare_art', { id: p.id, kind: tab, ...args });
      done({ file: art.file, focus: art.focus, clear: !!art.clear });
    } catch (e) {
      problem = String(e);
    }
    working = false; draw();
  }
  const pickScreen = (i) => {
    if (tab !== 'icon' && p.screens[i] === p.hero) { set(tab, null); problem = null; draw(); return; }
    const kind = tab;
    prepare({ screen: i }, (art) => set(kind, { ...art, screen: i }));
  };
  const pickFile = (path) => {
    const kind = tab;
    prepare({ path }, (art) => { set(kind, art); own[kind] = copy(art); });
  };
  const choose = async () => {
    if (working) return;
    working = true;
    const title = t(tab === 'logo' ? 'art_logo_pick' : tab === 'icon' ? 'art_icon_pick' : 'art_pick');
    try {
      const path = await T.dialog.open({ directory: false, multiple: false, title,
        filters: [{ name: t('art_files'), extensions: ART_EXTENSIONS }] });
      working = false;
      if (path) pickFile(path);
    } catch (e) {
      working = false; problem = String(e); draw();
    }
  };
  const close = (saved) => {
    if (working && !saved) return;
    resize.disconnect();
    closeAsk = null; artDrop = null; box.remove();
    manageButton.focus({ preventScroll: true });
    if (!saved) call('discard_art');
  };
  const save = async () => {
    if (working) return;
    const strip = (a) => (a ? { file: a.file, focus: a.focus, clear: !!a.clear } : null);
    const cover = strip(draft.cover);
    const background = linked ? cover : strip(draft.background);
    const logo = strip(draft.logo);
    const icon = strip(draft.icon);
    working = true; draw();
    try {
      snap = await invoke('set_project_art', { id: p.id, cover, background, logo, icon });
      if (!same(background, p.background)) heroSlide = 0;
      close(true);
      render();
      toast(t('art_saved'), true);
    } catch (e) {
      working = false; problem = String(e); draw();
    }
  };

  // One focus is shared across previews, including the narrow Home cover.
  // A default screenshot only needs a local copy if its focus actually changes.
  const heroIndex = p.hero ? p.screens.indexOf(p.hero) : -1;
  function overflow(img) {
    if (!img.naturalWidth || getComputedStyle(img).objectFit !== 'cover') return [0, 0];
    const r = img.getBoundingClientRect();
    const scale = Math.max(r.width / img.naturalWidth, r.height / img.naturalHeight);
    return [img.naturalWidth * scale - r.width, img.naturalHeight * scale - r.height];
  }
  function checkFrames() {
    // Home shows a single news image at its natural ratio up to 24vh.
    const news = box.querySelector('.aw-news img');
    if (news?.naturalHeight) {
      const width = hero.clientWidth * 0.51 - 2 * parseFloat(getComputedStyle(hero).paddingLeft);
      const ratio = Math.max(news.naturalWidth / news.naturalHeight, width / (innerHeight * 0.24));
      news.parentElement.style.setProperty('--aw-news-ratio', ratio);
    }
    let any = false;
    for (const frame of box.querySelectorAll('.aw-frame')) {
      const image = frame.querySelector('.aw-focus');
      const movable = !!image && !working && overflow(image).some((v) => v > 2);
      frame.classList.toggle('movable', movable);
      any ||= movable;
    }
    const hint = box.querySelector('.aw-hint');
    if (hint) hint.hidden = !any;
  }
  function dragFocus(e) {
    const frame = e.target.closest('.aw-frame.movable');
    if (!frame || working || e.button !== 0 || !e.isPrimary) return;
    const over = overflow(frame.querySelector('.aw-focus'));
    const kind = tab === 'background' && linked ? 'cover' : tab;
    const start = draft[kind]?.focus || [50, 50];
    let focus = start;
    e.preventDefault();
    frame.setPointerCapture(e.pointerId);
    frame.classList.add('dragging');
    const move = (ev) => {
      const d = [ev.clientX - e.clientX, ev.clientY - e.clientY];
      focus = start.map((v, i) => over[i] > 2 ? Math.round(Math.min(100, Math.max(0, v - d[i] * 100 / over[i]))) : v);
      for (const img of box.querySelectorAll('.aw-focus')) img.style.objectPosition = focus[0] + '% ' + focus[1] + '%';
    };
    const up = () => {
      frame.classList.remove('dragging');
      frame.removeEventListener('pointermove', move);
      if (!frame.isConnected || focus.every((v, i) => v === start[i])) return;
      if (draft[kind]) draft[kind].focus = focus;
      else prepare({ screen: heroIndex }, (art) => set(kind, { ...art, screen: heroIndex, focus }));
    };
    frame.addEventListener('pointermove', move);
    frame.addEventListener('lostpointercapture', up, { once: true });
  }
  box.addEventListener('pointerdown', dragFocus);

  function draw() {
    const logoTab = tab === 'logo', iconTab = tab === 'icon';
    const a = shown(tab);
    const pv = { ...p, cover: draft.cover, background: shown('background'), icon: draft.icon, logo_art: draft.logo,
      text_title: draft.logo && draft.logo.file !== p.logo_art?.file ? false : p.text_title };
    const image = (kind) => {
      const img = kind === 'icon' ? iconPicture(pv) : artPicture(pv, kind);
      if (img && kind === tab && (a || (!iconTab && heroIndex >= 0))) {
        img.classList.add('aw-focus');
        img.addEventListener('load', checkFrames);
      }
      return img;
    };
    const label = (key) => el('div', { class: 'aw-label' }, t(key));
    const frame = (cls, ...parts) => el('div', { class: 'aw-frame ' + cls, style: 'background-image:' + gradient(p) }, ...parts);
    const library = () => frame('aw-card', image('cover'),
      el('div', { class: 'card-top' }, gameMark(pv, 'card-logo', 'card-title')));
    const collection = () => frame('cover-link', image('cover'), gameMark(pv, 'cover-logo', 'cover-title'));
    const banner = () => frame('aw-hero', image('background'), el('div', { class: 'hero-scrim' }),
      el('div', { class: 'aw-banner-logo' }, gameMark(pv, '', 'page-title')));
    const sidebar = () => el('div', { class: 'aw-side' },
      el('span', { class: 'side-art side-icon' + (iconClear(pv) ? ' clear' : '') }, image('icon')),
      el('span', { class: 'side-name' }, shortName(p)), el('span', { class: 'dot ' + p.state }));
    let main, also;
    if (tab === 'cover') {
      main = [label('nav_library'), library()];
      also = [label('home_collection'), collection(), label('list_mode'),
        el('div', { class: 'aw-list' }, frame('aw-list-art', image('cover')), el('b', { title: libraryName(p) }, libraryName(p)))];
    } else if (tab === 'background') {
      main = [label('art_game'), banner()];
      also = [label('art_film'), el('div', { class: 'aw-film' }, ...filmFrames(pv).slice(0, 3).map((src, i) =>
        frame('aw-list-art', i === 0 && artSrc(pv, 'background') ? image('background') : picture(src)))),
        label('home_news'), frame('aw-news', image('background'))];
    } else if (logoTab) {
      main = [label('nav_library'), library()];
      also = [label('art_game'), banner(), label('home_collection'), collection()];
    } else {
      const clear = iconClear(pv);
      const under = (cls) => clear ? { class: cls + ' clear' } : { class: cls, style: 'background-image:' + gradient(p) };
      main = [label('art_icon'), el('div', { class: 'aw-icon-stage' },
        el('div', under('aw-frame aw-icon-big'), image('icon')),
        el('div', { class: 'aw-icon-sizes' }, label('art_sizes'), el('div', { class: 'aw-icon-row' },
          ...[64, 48, 32, 16].map((n) => el('span', under('aw-icon-s s' + n), image('icon'))))))];
      also = [label('art_side'), sidebar(), label('art_desk'),
        el('div', { class: 'aw-desk' }, el('div', under('aw-desk-icon'), image('icon'),
          el('span', { class: 'aw-desk-arrow' }, icon('shortcut'))), el('span', {}, p.name)),
        el('p', { class: 'dim small' }, t('art_desk_note'))];
    }

    const reset = () => { set(tab, null); problem = null; draw(); };
    const thumb = (child, name, selected, action, badge = '') =>
      el('button', { class: 'aw-thumb' + (iconTab ? ' aw-icon-thumb' : logoTab ? ' aw-logo-thumb' : ''),
        'aria-pressed': String(selected), 'aria-label': name, title: name, disabled: working, onclick: action },
        child, badge ? el('span', { class: 'aw-badge' }, badge) : null);
    const thumbs = logoTab ? [] : p.screens.map((url, i) => {
      const original = !iconTab && i === heroIndex;
      const name = original ? t('art_default') : t('screenshots') + ' ' + (i + 1);
      return thumb(picture(url), name, (original && !a) || a?.screen === i, () => pickScreen(i), original ? name : '');
    });
    if (iconTab || logoTab || heroIndex < 0) {
      const original = logoTab ? gameMark({ ...p, logo_art: null }, '', 'aw-thumb-title')
        : iconTab ? iconPicture({ ...pv, icon: null }) : p.hero ? picture(p.hero) : null;
      thumbs.unshift(thumb(original, t('art_default'), !a, reset, t('art_default')));
    }
    const mine = tab === 'background' && linked ? own.cover : own[tab];
    if (mine) thumbs.push(thumb(picture(artUrl(mine.file)), t('art_yours'), a?.screen == null && a?.file === mine.file,
      () => { set(tab, copy(mine)); problem = null; draw(); }, t('art_yours')));

    const check = el('input', { type: 'checkbox', checked: linked, disabled: working });
    check.onchange = () => {
      linked = check.checked;
      if (!linked) draft.background = copy(draft.cover);
      draw();
    };
    const tabButton = (kind, key) => el('button', { class: 'plain', role: 'tab', 'aria-selected': String(tab === kind),
      disabled: working, onclick: () => { tab = kind; problem = null; draw(); } }, t(key));
    const active = box.contains(document.activeElement) ? document.activeElement : null;
    const focusKey = active?.getAttribute('aria-label');
    const scroll = box.querySelector('.aw-scroll')?.scrollTop || 0;
    box.replaceChildren(el('div', { class: 'modal-box aw-box' },
      el('div', { class: 'aw-head' },
        el('h2', { id: 'aw-title' }, gameIcon(pv), t('art_title'), el('span', { class: 'aw-of' }, p.name)),
        el('div', { class: 'aw-seg', role: 'tablist', 'aria-label': t('art_title') },
          tabButton('cover', 'art_cover'), tabButton('background', 'art_bg'), tabButton('logo', 'art_logo'), tabButton('icon', 'art_icon'))),
      el('div', { class: 'aw-scroll' },
        el('div', { class: 'aw-stage ' + tab }, el('div', { class: 'aw-main' }, ...main), el('div', { class: 'aw-also' }, ...also)),
        el('div', { class: 'aw-status', role: 'status' },
          problem ? el('span', { class: 'aw-problem' }, icon('ban'), problem)
            : working ? el('span', {}, el('span', { class: 'spinner' }), t('art_preparing'))
            : logoTab ? null : el('span', { class: 'aw-hint', hidden: true }, icon('move'), t('art_drag'))),
        el('div', { class: 'aw-src' },
          el('div', { class: 'aw-strip' }, ...thumbs),
          el('button', { class: 'btn aw-own', disabled: working, onclick: choose }, icon('folder'), t('art_from_pc'))),
        el('p', { class: 'dim small' }, t(logoTab ? 'art_logo_hint' : iconTab ? 'art_icon_hint' : 'art_pick_hint'))),
      el('div', { class: 'modal-actions aw-actions' },
        el('button', { class: 'btn ghost', disabled: !a || working, onclick: reset }, icon('refresh'), t('art_reset')),
        logoTab || iconTab ? null : el('label', { class: 'aw-check' }, check, t(tab === 'cover' ? 'art_same_cover' : 'art_same_bg')),
        el('span', { class: 'aw-gap' }),
        el('button', { class: 'btn ghost', disabled: working, onclick: () => close(false) }, t('cancel')),
        el('button', { class: 'btn primary', disabled: working, onclick: save }, t('art_save')))));
    const strip = box.querySelector('.aw-strip');
    const selected = strip.querySelector('[aria-pressed=true]');
    if (selected) strip.scrollLeft = selected.offsetLeft - (strip.clientWidth - selected.offsetWidth) / 2;
    box.querySelector('.aw-scroll').scrollTop = active?.role === 'tab' ? 0 : scroll;
    if (working) box.focus({ preventScroll: true });
    else {
      const target = active === box ? selected : focusKey && thumbs.find((b) => b.title === focusKey);
      (target || (active?.tagName === 'INPUT' ? check : box.querySelector('[aria-selected=true]'))).focus({ preventScroll: true });
    }
    checkFrames();
  }
  box.tabIndex = -1;
  box.onkeydown = (e) => {
    if (e.target.role === 'tab' && ['ArrowLeft', 'ArrowRight'].includes(e.key)) {
      const tabs = [...box.querySelectorAll('[role=tab]')];
      e.preventDefault();
      tabs[(tabs.indexOf(e.target) + (e.key === 'ArrowRight' ? 1 : -1) + tabs.length) % tabs.length].click();
    }
    if (e.key === 'Tab') {
      const enabled = [...box.querySelectorAll('button:enabled, input:enabled')];
      const index = enabled.indexOf(e.target);
      if (index < 0 || (e.shiftKey ? index === 0 : index === enabled.length - 1)) {
        e.preventDefault();
        enabled[e.shiftKey ? enabled.length - 1 : 0]?.focus();
      }
    }
  };
  artDrop = (path) => { if (!working) pickFile(path); };
  closeAsk = () => close(false);
  document.body.append(box);
  draw();
}

// A picture dropped on the window goes to the artwork dialog, when it is open
T.event.listen('tauri://drag-enter', () => { if (artDrop) document.querySelector('.art-modal')?.classList.add('drop'); });
T.event.listen('tauri://drag-leave', () => document.querySelector('.art-modal')?.classList.remove('drop'));
T.event.listen('tauri://drag-drop', (e) => {
  document.querySelector('.art-modal')?.classList.remove('drop');
  const path = e.payload && e.payload.paths && e.payload.paths[0];
  if (artDrop && path) artDrop(path);
});

// The sidebar's "...": a small box beside the game with only its name in it.
// Enter or the tick keeps it; Escape or a click elsewhere leaves it as it was.
let renaming = null;
function quickRename(p, anchor) {
  if (closeAsk) closeAsk();
  const input = el('input', { type: 'text', value: p.name, placeholder: p.default_name, maxlength: 40, spellcheck: 'false', 'aria-label': t('rename_label') });
  const ok = el('button', { class: 'rename-ok', title: t('rename_save'), 'aria-label': t('rename_save') }, icon('check'));
  const box = el('div', { class: 'rename-pop', role: 'dialog' }, icon('pencil'), input, ok);
  // On big screens the page is zoomed: the place is worked out in the
  // window's pixels and turned into the box's own
  const row = anchor.closest('.side-row');
  const r = row.getBoundingClientRect();
  const z = r.width / row.offsetWidth || 1;
  box.style.left = `${(r.right + 8) / z}px`;
  box.style.top = `${(r.top + r.height / 2) / z}px`;
  const away = (e) => { if (!box.contains(e.target)) close(); };
  const close = () => {
    closeAsk = null;
    renaming = null;
    box.remove();
    document.removeEventListener('mousedown', away, true);
    render();
  };
  const keep = () => { const name = input.value; close(); saveName(p, name); };
  ok.addEventListener('click', keep);
  input.addEventListener('keydown', (e) => { if (e.key === 'Enter') { e.preventDefault(); keep(); } });
  document.addEventListener('mousedown', away, true);
  closeAsk = close;
  renaming = p.id;
  document.body.append(box);
  render();
  input.focus();
  input.select();
}

async function celebrate(p) {
  const yes = await ask({
    title: t('installed_title'),
    body: [el('p', {}, t('installed_body', { name: p.name })), el('p', { class: 'dim' }, t('installed_ask'))],
    go: [t('shortcut_yes')], later: t('shortcut_no'),
  });
  if (yes) addShortcut(p);
}

// A question over the whole window. Resolves to true when the user goes on;
// Escape and the quiet button resolve to false.
let closeAsk = null;
function ask({ title, body, go, later, danger }) {
  return new Promise((resolve) => {
    const done = (yes) => { closeAsk = null; box.remove(); resolve(yes); };
    const yes = el('button', { class: 'btn ' + (danger ? 'danger' : 'primary'), onclick: () => done(true) }, ...go);
    const no = el('button', { class: 'btn ghost', onclick: () => done(false) }, later);
    const box = el('div', { class: 'modal', role: 'dialog', 'aria-modal': 'true' },
      el('div', { class: 'modal-box' }, el('h2', {}, title), ...body, el('div', { class: 'modal-actions' }, no, yes)));
    closeAsk = () => done(false);
    document.body.append(box);
    // What deletes is never one Enter away
    (danger ? no : yes).focus();
  });
}

// Every way to the Discord asks first: it is a place to chat, and technical
// help is in Feedback. Join waits for the box to be ticked. It may open over
// another window (the title bar is always at hand), which stays as it was
const DISCORD = 'https://discord.gg/JNVZjSd4Yr';
let discordBox = null;
function askDiscord() {
  if (discordBox) return;
  const before = closeAsk;
  const close = () => { closeAsk = before; discordBox.remove(); discordBox = null; };
  const toFeedback = () => { close(); show('feedback'); if (inboxOpen) { inboxOpen = false; renderFeedback(); } };
  const join = el('button', { class: 'btn discord', disabled: true, onclick: () => { close(); openLink(DISCORD); } }, icon('discord'), t('discord_go'));
  const accept = el('input', { type: 'checkbox' });
  accept.addEventListener('change', () => { join.disabled = !accept.checked; });
  discordBox = el('div', { class: 'modal discord-modal', role: 'dialog', 'aria-modal': 'true', 'aria-labelledby': 'discord-title', onclick: (e) => { if (e.target === discordBox) close(); } },
    el('div', { class: 'modal-box' }, el('h2', { id: 'discord-title' }, t('discord_before')),
      el('div', { class: 'discord-ways' },
        el('div', { class: 'way chat' }, icon('discord'), el('b', {}, 'Discord'), el('p', {}, t('discord_for'))),
        el('div', { class: 'way' }, icon('chat'), el('b', {}, t('nav_feedback')), el('p', {}, t('discord_help')),
          el('button', { class: 'plain', onclick: toFeedback }, t('discord_help_go'), icon('chevr')))),
      el('label', { class: 'check' }, accept, el('span', {}, t('discord_accept'))),
      el('div', { class: 'modal-actions' }, el('button', { class: 'btn ghost', onclick: close }, t('cancel')), join)));
  closeAsk = close;
  document.body.append(discordBox);
  accept.focus();
}

// The license over the whole window. On first run it cannot be skipped: the
// user accepts it or the launcher closes. From Credits it is only read.
let licenseBox = null;
async function showLicense(mustAccept) {
  if (licenseBox) licenseBox.remove();
  const text = (await call('license_text')) || '';
  const close = () => { licenseBox.remove(); licenseBox = null; };
  const actions = mustAccept
    ? [el('button', { class: 'btn ghost', onclick: () => invoke('quit') }, t('license_decline')),
       el('button', { class: 'btn primary', disabled: true, onclick: async () => { if (await update('accept_license')) close(); } }, t('license_accept'))]
    : [el('button', { class: 'btn primary', onclick: close }, t('close'))];
  licenseBox = el('div', { class: 'modal license', role: 'dialog', 'aria-modal': 'true' },
    el('div', { class: 'modal-box' },
      el('h2', {}, t('license_agreement')),
      mustAccept ? el('p', { class: 'dim' }, t('license_intro')) : null,
      el('ul', { class: 'rules' }, ...['free', 'games', 'warranty'].map((k) =>
        el('li', {}, icon('shield'), el('span', {}, t('license_point_' + k))))),
      el('h3', {}, t('license_full')),
      el('pre', { class: 'license-text', tabindex: '0' }, text),
      mustAccept ? el('p', { class: 'dim small license-hint' }, t('license_scroll')) : null,
      el('div', { class: 'modal-actions' }, ...actions)));
  licenseBox.dataset.must = mustAccept ? '1' : '';
  document.body.append(licenseBox);
  const pre = licenseBox.querySelector('.license-text');
  const accept = licenseBox.querySelector('.modal-actions .btn.primary');
  if (mustAccept) {
    // "I accept" lights up once the text has been scrolled to its end (or
    // when it fits whole and there is nothing to scroll)
    const read = () => {
      if (pre.scrollTop + pre.clientHeight < pre.scrollHeight - 8) return;
      accept.disabled = false;
      const hint = licenseBox.querySelector('.license-hint');
      if (hint) hint.remove();
    };
    pre.addEventListener('scroll', read);
    read();
    pre.focus();
  } else accept.focus();
}

// Before the file dialog of an install: what the file is for and what
// happens after it, so the dialog does not come out of nowhere
function explainInput(p, fresh) {
  const file = { file: p.input_label };
  if (snap.linux_preview) return ask({
    title: t('ask_title', { name: p.name }),
    body: [el('p', { class: 'dim' }, t(p.id === 'speedbusters' ? 'linux_gog' : 'linux_zip', file))],
    go: [icon('file'), t('ask_go')],
    later: t('ask_later'),
  });
  return ask({
    title: t('ask_title', { name: p.name }),
    body: [
      el('p', { class: 'dim' }, t('ask_lead', file)),
      el('ol', {}, el('li', {}, t('ask_1', file)), el('li', {}, t('ask_2')), el('li', {}, t('ask_3'))),
      el('div', { class: 'note' }, icon('shield'), t('input_note')),
    ],
    go: [icon('file'), t('ask_go')],
    later: t(fresh ? 'ask_cancel' : 'ask_later'),
  });
}

// Uninstall: says exactly which folder goes and what happens to the user's
// own file before anything is deleted
async function uninstall(p) {
  const file = { file: p.input_label };
  const inside = !!p.input && p.input.toLowerCase().startsWith(p.dir.toLowerCase().replace(/[\\/]*$/, '\\'));
  const body = [el('p', { class: 'dim' }, t(p.is_clone ? 'un_clone' : 'un_delete')), el('p', { class: 'path' }, p.dir)];
  if (!p.is_clone) {
    if (p.input_label) body.push(el('div', { class: 'note' + (inside ? ' warn' : '') }, icon('shield'), t(inside ? 'un_rom_in' : 'un_rom_out', file)));
    body.push(el('p', { class: 'dim' }, t('un_again')));
  }
  const yes = await ask({
    title: t('un_title', { name: p.name }),
    body,
    go: [icon('trash'), t(p.is_clone ? 'un_go_clone' : 'un_go')],
    later: t('cancel'),
    danger: !p.is_clone,
  });
  if (!yes) return;
  if (await update('uninstall', { id: p.id })) toast(t('un_done', { name: p.name }), true);
  else await update('snapshot');
}

// Backing out of an install before the user's file was chosen: what was
// downloaded for it is taken off the disk again, so nothing is left half done.
// Only for an install this window has just started; the launcher's own rules
// for deleting (never somebody's own clone, never another folder) still hold.
async function abandon(p) {
  try {
    snap = await invoke('uninstall', { id: p.id });
    render();
    toast(t('install_cancelled', { name: p.name }), true);
  } catch (e) { await update('snapshot'); }
}

async function chooseInput(p, thenBuild, fresh, again) {
  if (snap.linux_preview) fresh = false; // Keep the source on cancel.
  if (thenBuild && !again && !(await explainInput(p, fresh))) { if (fresh) await abandon(p); return; }
  const ext = (/\.([a-z0-9]+)\b/i.exec(p.input_label || '') || [])[1];
  const filters = ext ? [{ name: p.input_label, extensions: [ext.toLowerCase()] }, { name: '*', extensions: ['*'] }] : undefined;
  const path = await T.dialog.open({ directory: false, multiple: false, title: t('choose_title', { file: p.input_label }), filters });
  if (!path) { if (fresh) await abandon(p); return; }
  const s = await update('set_input', { id: p.id, path });
  if (snap.linux_preview) {
    if (s) toast(t(p.id === 'speedbusters' ? 'linux_gog_selected' : p.state === 'ready' ? 'linux_rebuild' : 'linux_selected'), true);
    return;
  }
  if (s && thenBuild) {
    const now = s.projects.find((x) => x.id === p.id);
    if (now && now.state === 'needs_build') startTask(now, 'setup');
  }
}

async function chooseExisting(p) {
  const path = await T.dialog.open({ directory: true, multiple: false });
  if (path && badFolder(path)) toast(t('bad_folder', { path }));
  else if (path) update('set_project_dir', { id: p.id, path });
}

function primaryButton(p, large) {
  if (snap.linux_preview && !p.linux_supported) {
    return el('button', { class: 'btn' + (large ? ' lg' : ''), disabled: true, title: t('linux_help') },
      t('do_install'));
  }
  const busy = !!snap.busy;
  const make = (ic, label, fn, cls = 'primary') =>
    el('button', { class: `btn ${cls}${large ? ' lg' : ''}`, disabled: busy, onclick: (e) => { e.stopPropagation(); fn(); } }, icon(ic), label);
  switch (p.state) {
    case 'not_installed': return make('download', t(snap.linux_preview ? 'linux_download' : 'do_install'), () => startTask(p, 'setup'));
    case 'needs_input': return make('file', t('do_choose', { file: p.input_label }), () => chooseInput(p, true));
    case 'needs_build': return make('hammer', t('do_build'), () => startTask(p, snap.linux_preview ? 'build' : 'setup'));
    default:
      // Already open: a second copy would only fight the first for the
      // settings and saves
      if (p.running) {
        const b = make('play', t('do_playing'), () => {}, 'play playing');
        b.disabled = true;
        b.title = t('playing_hint', { name: p.name });
        return b;
      }
      return make('play', t('do_play'), async () => {
        if (snap.linux_preview && !p.umu_available) {
          const current = await update('snapshot');
          if (!current?.projects.find((x) => x.id === p.id)?.umu_available) {
            toast(t('linux_missing'));
            return;
          }
        }
        if ((await call('launch', { id: p.id })) !== undefined) {
          if (snap.linux_preview) toast(t('linux_starting', { name: p.name }), true);
          update('snapshot');
        }
      }, 'play');
  }
}

// Something new is waiting for an installed project: news it does not have,
// or the rebuild of an update that was cancelled or failed
const hasUpdate = (p) => p.can_update && (p.new_entries.length > 0 || p.rebuild_pending);
const updateChip = (p) => (p.new_entries.length ? el('span', { class: 'chip new' }, t('update_available'))
  : hasUpdate(p) ? el('span', { class: 'chip new' }, t('update_unfinished')) : null);

function stateLine(p) {
  const working = snap.busy === p.id;
  if (!working && p.running) return [el('span', { class: 'dot playing' }), t('st_playing')];
  return [el('span', { class: 'dot ' + (working ? 'busy' : p.state) }), working ? t('st_busy') : t('st_' + p.state)];
}

// The installed version: the number of the newest news entry the installed
// copy has (each entry is a version), its date, and the commit it was made
// from. "Version 14 · 14 Nov 2026"
function dateLabel(title) {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(dayKey(title || ''));
  return m ? new Date(+m[1], +m[2] - 1, +m[3]).toLocaleDateString(lang, { day: 'numeric', month: 'short', year: 'numeric' }) : (title || '');
}

function versionText(p) {
  const v = p.version;
  if (!v) return '';
  const parts = [];
  if (v.number != null) parts.push(t('version_short', { n: v.number }));
  if (v.title) parts.push(dateLabel(v.title));
  return parts.join(' · ');
}

// The Details row: the version, a link to its commit, and the number waiting
// on GitHub when there is a newer one
function versionDetail(p) {
  const v = p.version;
  const dd = el('dd', {}, versionText(p));
  if (v.commit) {
    if (dd.textContent) dd.append(' · ');
    dd.append(el('a', { class: 'commit', href: '#', title: t('commit_title'),
      onclick: (e) => { e.preventDefault(); openLink(`${p.url}/commit/${v.commit}`); } }, v.commit.slice(0, 7)));
  }
  const newest = Math.max(0, ...p.new_entries.map((e) => e.number));
  if (newest > (v.number ?? 0)) dd.append(el('span', { class: 'version-out' }, ' · ' + t('version_out', { n: newest })));
  return dd;
}

// Home: everything that is new, from the launcher itself and from every
// project, as one page to read. A date is shown once, with what each
// project brought that day under it.
// A news title is usually its date, written by hand: 2026-11-12 in some
// projects, "12 November 2026" in others. As YYYY-MM-DD, or '' when the title
// is something else
const MONTHS = ['jan', 'feb', 'mar', 'apr', 'may', 'jun', 'jul', 'aug', 'sep', 'oct', 'nov', 'dec'];
function dayKey(title) {
  const text = title.trim();
  if (/^\d{4}-\d{2}-\d{2}$/.test(text)) return text;
  const two = (n) => String(n).padStart(2, '0');
  let m = /^(\d{1,2})(?:st|nd|rd|th)?\s+([A-Za-z]+)\.?,?\s+(\d{4})$/.exec(text);
  if (m) m = [m[1], m[2], m[3]];
  else if ((m = /^([A-Za-z]+)\.?\s+(\d{1,2})(?:st|nd|rd|th)?,?\s+(\d{4})$/.exec(text))) m = [m[2], m[1], m[3]];
  if (!m) return '';
  const month = MONTHS.indexOf(m[1].slice(0, 3).toLowerCase());
  return month < 0 || +m[0] < 1 || +m[0] > 31 ? '' : `${m[2]}-${two(month + 1)}-${two(m[0])}`;
}

// The date of a news title, or null when the title is something else; and
// how many days ago it was
function dayOf(title) {
  const m = /^(\d{4})-(\d{2})-(\d{2})$/.exec(dayKey(title));
  return m ? new Date(+m[1], +m[2] - 1, +m[3]) : null;
}
function daysAgo(day) {
  const now = new Date();
  return Math.round((new Date(now.getFullYear(), now.getMonth(), now.getDate()) - day) / 86400000);
}
const capital = (text) => text.charAt(0).toUpperCase() + text.slice(1);

function dayLabel(title) {
  const day = dayOf(title);
  if (!day) return title;
  const ago = daysAgo(day);
  if (ago === 0) return t('today');
  if (ago === 1) return t('yesterday');
  const opts = { weekday: 'long', day: 'numeric', month: 'long' };
  if (day.getFullYear() !== new Date().getFullYear()) opts.year = 'numeric';
  return capital(day.toLocaleDateString(lang, opts));
}

// The heading of a day of news: a calendar leaf (month and day) on the
// timeline, and beside it the weekday (or Today, Yesterday) and the date, so
// one day stands apart from the next at a glance. A title that is not a date
// gets a plain mark on the timeline and the title as it is
function dayHead(title, ...extra) {
  const day = dayOf(title);
  if (!day) return el('h3', { class: 'day' }, el('span', { class: 'day-cal blank', 'aria-hidden': 'true' }), el('span', { class: 'day-text' }, el('span', { class: 'day-name' }, title), ...extra));
  const ago = daysAgo(day);
  const opts = { day: 'numeric', month: 'long' };
  if (day.getFullYear() !== new Date().getFullYear()) opts.year = 'numeric';
  return el('h3', { class: 'day' + (ago <= 1 ? ' recent' : '') },
    el('span', { class: 'day-cal', 'aria-hidden': 'true' },
      el('i', {}, day.toLocaleDateString(lang, { month: 'short' }).replace('.', '')),
      el('b', {}, String(day.getDate()))),
    el('span', { class: 'day-text' },
      el('span', { class: 'day-name' }, ago === 0 ? t('today') : ago === 1 ? t('yesterday') : capital(day.toLocaleDateString(lang, { weekday: 'long' }))),
      el('span', { class: 'day-date' }, capital(day.toLocaleDateString(lang, opts))),
      ...extra));
}

// A picture that fills `box`, changed only when it is another one: the page
// is drawn again at every change of state, and the picture must not blink
// The new picture fades in over the one before it, which then goes away.
function backdrop(box, src, focus) {
  const key = (src || '') + (src && focus ? ' ' + focus : '');
  if (box.dataset.src === key) return false;
  box.dataset.src = key;
  const old = [...box.children];
  if (src) {
    const img = picture(src);
    img.style.objectPosition = focus || '';
    box.append(img);
  }
  setTimeout(() => old.forEach((n) => n.remove()), src ? 1100 : 0);
  return true;
}

// The games the user did not hide, in their order: what Home, the sidebar and
// the Library list
const listed = () => (snap ? snap.projects.filter((p) => !p.hidden) : []);
// Projects on the way (the registry's coming_soon): after the others, greyed
// out, with a page of their own and nothing to install or play. The ones only
// "on the radar" (nothing started yet) show on the Roadmap alone
const comingSoon = () => (snap && snap.coming_soon) || [];
const teasers = () => comingSoon().filter((s) => s.stage !== 'radar');
const findTeaser = (id) => comingSoon().find((s) => s.id === id);
const isSoon = (p) => comingSoon().includes(p);
const soonText = (s) => (s.when ? t('soon_when', { when: s.when }) : t('soon'));
const soonBadge = (s, cls = '') => el('span', { class: 'soon-badge ' + cls }, icon('lock'), soonText(s));
// A game's page; before there is a folder to install into, the Library
// (where that is asked for)
const openGame = (p, tab) => (!snap.linux_preview && !snap.install_root && !p.dir && !isSoon(p) ? show('library') : openProject(p.id, tab));

// ------------------------------------------------------------ the collection
// Where a game is on its way from the original hardware to the user's PC: the
// colour of its dot, and how much of the five-step meter is lit
const STAGES = { radar: ['res', 0], research: ['res', 1], recompiling: ['work', 2], preview: ['prev', 3], playable: ['play', 4], polished: ['play', 5] };
const stageOf = (p) => (STAGES[p.stage] ? p.stage : isSoon(p) ? 'research' : 'playable');
const stageTag = (stage, cls = '') => el('span', { class: `stage-tag ${STAGES[stage][0]} ${cls}` }, el('i'), t('stage_' + stage));
// A game that is out but still early says so wherever it is listed
const previewFlag = (p, cls) => (!isSoon(p) && stageOf(p) === 'preview' ? el('span', { class: cls + ' prev' }, t('stage_preview')) : null);
// A game already on Nico Engine: an orange plate wherever it is listed, with
// the parts of the engine it uses (from the registry's "engine") in its tip
const onEngine = (p) => !isSoon(p) && !!p.nico_engine;
const engineParts = (p) => ((p.engine && p.engine.parts) || []).map((x) => (STR.en['eng_part_' + x] ? t('eng_part_' + x) : x));
const engineTip = (p) => (engineParts(p).length ? t('eng_tip_parts', { parts: engineParts(p).join(', ') }) : t('eng_tip'));
// The metal Nico Engine logo, for the places with room for it
const engineLogo = () => el('img', { class: 'eng-logo', src: 'img/nico-engine.png', alt: '', draggable: 'false' });
const engineChip = (p, cls) => (onEngine(p) ? el('span', { class: cls, title: engineTip(p) }, icon('nicoengine'), t('eng_badge')) : null);
const stageMeter = (stage) => el('div', { class: 'meter ' + STAGES[stage][0] },
  ...[1, 2, 3, 4, 5].map((i) => el('i', { class: i <= STAGES[stage][1] ? 'on' : '' })));

// The machine a game first ran on, from the registry's list of them. Each has
// a colour of its own; one the list does not name is shown by its id
const hwList = () => (snap && snap.hardware) || [];
const hwOf = (p) => hwList().find((h) => h.id === p.hardware) || null;
const hwName = (p) => (hwOf(p) ? hwOf(p).name : p.hardware || '');
const hwClass = (id) => { const i = hwList().findIndex((h) => h.id === id); return i < 0 ? 'hwx' : 'hw' + (i % 4); };
const hwChip = (p, cls = '') => (p.hardware ? el('span', { class: `hw ${hwClass(p.hardware)} ${cls}` }, hwName(p)) : null);
// The machines in use, in the registry's order (one it does not list after
// those, and the games with none last)
function byHardware(list) {
  const groups = [];
  for (const p of list) {
    const key = p.hardware || '';
    let g = groups.find((x) => x.key === key);
    if (!g) groups.push(g = { key, hw: key ? hwOf(p) : null, items: [] });
    g.items.push(p);
  }
  const rank = (g) => { if (!g.key) return 1e9; const i = hwList().findIndex((h) => h.id === g.key); return i < 0 ? 1e6 : i; };
  return groups.sort((a, b) => rank(a) - rank(b));
}
// Home shows every machine the registry lists, also one with no games yet
function withEmpty(groups) {
  if (!groups.some((g) => g.key)) return groups;
  const all = hwList().map((hw) => groups.find((g) => g.key === hw.id) || { key: hw.id, hw, items: [] });
  return [...all, ...groups.filter((g) => !all.includes(g))];
}
const groupName = (g) => (g.hw ? g.hw.name : g.key || t('hw_other'));

// The year the original came out and its kind of game: from "About the game",
// or else from the registry's tags
const yearOf = (p) => (/\b(?:19|20)\d{2}\b/.exec(p.about?.released || '') || [])[0] || p.tags.find((x) => /^(19|20)\d{2}$/.test(x)) || '';
const PLAIN_TAGS = /^(vulkan|widescreen|(19|20)\d{2})$/i;
const genreOf = (p) => p.about?.genre || p.tags.find((x) => !PLAIN_TAGS.test(x) && x !== hwName(p) && !/^sega model/i.test(x)) || '';

// ------------------------------------------------------------ news
// Everything that is new, from the launcher itself and from every game, as
// one list: by day, newest first (a title that is not a date goes last);
// within a day the launcher's own news go first, then the games in their order
function newsItems() {
  const items = [];
  for (const e of snap.launcher_news || []) items.push({ ...e, day: dayKey(e.title), order: -1, from: null });
  listed().forEach((p, order) => {
    const fresh = new Set(p.new_entries.map((e) => e.number));
    for (const e of p.latest_news || []) items.push({ ...e, day: dayKey(e.title), order, from: p, isNew: fresh.has(e.number) });
  });
  items.sort((a, b) => (a.day < b.day ? 1 : a.day > b.day ? -1 : a.order - b.order || b.number - a.number));
  return items;
}

// A line that is only about one system starts with its name in brackets, after
// the version if it has one ("Launcher 0.4.33: [Linux] ..."): shown as a tag
function newsLine(line) {
  const m = /^(Launcher [\d.]+: )?\[(Windows|macOS|Linux)\] /.exec(line);
  if (!m) return [line];
  return [m[1] || '', el('span', { class: 'news-os' }, m[2]), ' ' + line.slice(m[0].length)];
}

const rendererGames = () => snap.projects.filter((p) => onEngine(p) && p.engine?.parts?.includes('renderer'));
function rendererStatus() {
  const games = rendererGames();
  const first = games.find((p) => p.engine.first);
  return first && games.length === 1
    ? t('engine_first', { name: first.name })
    : t('engine_count', { n: games.length, total: snap.projects.length });
}

// Use natural content heights. Both layouts keep the same widths, so moving the
// collection cannot change the measurement that selected the layout.
function fitHome() {
  const page = $('view-home');
  if (page.hidden) return;
  const news = $('feed-scroll');
  const height = news.offsetTop + $('home-feed').offsetHeight +
    ($('home-more').hidden ? 0 : $('home-more').offsetHeight);
  const intro = $('feature').offsetHeight;
  page.classList.toggle('wide-collection', height <= intro && page.clientHeight >= intro + $('home-machines').closest('.collection').offsetHeight);
}
const homeObserver = new ResizeObserver(fitHome);
for (const id of ['feature', 'view-home', 'home-feed', 'home-more']) homeObserver.observe($(id));

// The registry's seasonal look (docs/registry.md): on its days, in the user's
// own time, unless they turned it off in Settings
function seasonNow() {
  const s = snap && snap.season;
  if (!s) return null;
  const d = new Date();
  const today = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  return today >= s.from && today <= s.until ? s : null;
}
const decorated = () => (snap && !snap.season_off ? seasonNow() : null);

// The game the season brings forward, when it is in the list
function seasonGame() {
  const f = decorated() && decorated().feature;
  const p = f && snap.projects.find((x) => x.id === f.project && !x.hidden);
  return p ? { p, f } : null;
}
const seasonTag = (p) => {
  const g = seasonGame();
  return g && g.p.id === p.id && g.f.tag ? el('span', { class: 'season-tag' }, g.f.tag) : null;
};

const HAT = '<svg viewBox="0 0 120 100" aria-hidden="true"><defs><linearGradient id="hat-red" x1="0" y1="0" x2="1" y2="1">' +
  '<stop offset="0" stop-color="#f05a64"/><stop offset="1" stop-color="#b3202c"/></linearGradient></defs>' +
  '<path d="M14 74C26 36 56 10 88 16c16 3 24 18 18 34-6-10-16-14-24-8 10 10 16 22 18 32Z" fill="url(#hat-red)"/>' +
  '<path d="M60 22c12 8 22 22 28 38" stroke="#8e1822" stroke-width="3" fill="none" opacity=".35"/>' +
  '<circle cx="108" cy="52" r="10" fill="#f4f8ff"/><circle cx="105" cy="49" r="4" fill="#fff"/>' +
  '<rect x="6" y="68" width="100" height="20" rx="10" fill="#f4f8ff"/><rect x="10" y="71" width="92" height="5" rx="2.5" fill="#fff" opacity=".9"/></svg>';

// A string of lights under the title bar: drawn once, wide enough for any
// screen, and cut by the window. Each bulb has a dim body that stays and a
// lit part (glow and bright body) whose opacity the patterns animate
function lightsSvg() {
  const step = 44, colours = ['#e0434f', '#36b36a', '#f5c451', '#5aa8ff'];
  let wire = 'M0 2', bulbs = '';
  const glows = colours.map((c, n) => `<radialGradient id="glow-${n}"><stop offset="0" stop-color="${c}" stop-opacity=".75"/><stop offset="1" stop-color="${c}" stop-opacity="0"/></radialGradient>`).join('');
  for (let i = 0; i * step < 3840; i++) {
    const x = i * step, g = i % 4, c = colours[g];
    wire += ` Q${x + step / 2} 13 ${x + step} 2`;
    bulbs += `<g style="--i:${i};--g:${g};--p:${i % 2};--r:${Math.random().toFixed(2)}" transform="translate(${x + step / 2} 7.5) rotate(${i % 2 ? 8 : -8})">` +
      '<rect x="-2.2" y="-1" width="4.4" height="3.4" rx="1" fill="#3a4150"/>' +
      `<ellipse cx="0" cy="7" rx="3.6" ry="5.4" fill="${c}" opacity=".3"/>` +
      `<g class="lit"><circle cx="0" cy="7" r="11" fill="url(#glow-${g})"/><ellipse cx="0" cy="7" rx="3.6" ry="5.4" fill="${c}"/>` +
      '<ellipse cx="-1.2" cy="5.2" rx="1" ry="1.8" fill="#fff" opacity=".55"/></g></g>';
  }
  return `<svg width="3840" height="30" aria-hidden="true"><defs>${glows}</defs><path d="${wire}" fill="none" stroke="#2b313c" stroke-width="1.4"/>${bulbs}</svg>`;
}

// The lights' patterns, like a tree's controller, each for a while in turn
// (style.css: .season-lights[data-pattern])
const LIGHT_PATTERNS = [['chase', 10], ['colours', 10], ['twinkle', 12], ['wave', 10], ['steady', 6], ['alternate', 8], ['flash', 4], ['steady', 4]];
let lightStep = -1, lightTimer = 0;
function nextLights() {
  const box = $('season-lights');
  if (!box) { lightTimer = 0; return; }
  lightStep = (lightStep + 1) % LIGHT_PATTERNS.length;
  const [pattern, seconds] = LIGHT_PATTERNS[lightStep];
  box.dataset.pattern = pattern;
  lightTimer = setTimeout(nextLights, seconds * 1000);
}

// Snowflakes: few, small, and only moved by the compositor. They stop with
// the other animations when the window is behind a game (html.idle), and are
// not drawn at all while a game is open
function snowflakes() {
  const box = el('div', { class: 'season-snow', id: 'season-snow', 'aria-hidden': 'true' });
  for (let i = 0; i < 70; i++) {
    const size = 1.6 + Math.random() * 3.4;
    const fall = 9 + Math.random() * 12;
    box.append(el('i', { style: `left:${(Math.random() * 100).toFixed(2)}%;width:${size.toFixed(1)}px;height:${size.toFixed(1)}px;` +
      `opacity:${(0.25 + Math.random() * 0.55).toFixed(2)};--drift:${(Math.random() * 80 - 40).toFixed(0)}px;` +
      `animation-duration:${fall.toFixed(1)}s;animation-delay:${(-Math.random() * fall).toFixed(1)}s` + (size > 4 ? ';filter:blur(.6px)' : '') }));
  }
  return box;
}

const placeHat = () => {
  const hat = $('season-hat'), logo = document.querySelector('.side .brand-logo');
  if (!hat || !logo) return;
  const w = logo.offsetWidth * 0.42;
  Object.assign(hat.style, { width: w + 'px', left: logo.offsetLeft - logo.offsetWidth * 0.08 + 'px', top: logo.offsetTop - w * 0.4 + 'px' });
};
new ResizeObserver(placeHat).observe(document.querySelector('.side .brand-logo'));

function renderSeason() {
  const s = decorated();
  const root = document.documentElement;
  root.classList.toggle('xmas', !!s);
  root.classList.toggle('game-open', snap.projects.some((p) => p.running));
  if (!s) {
    for (const id of ['season-lights', 'season-hat', 'season-snow']) if ($(id)) $(id).remove();
    clearTimeout(lightTimer);
    lightTimer = 0;
  } else if (!$('season-lights')) {
    document.querySelector('.titlebar').append(Object.assign(el('div', { class: 'season-lights', id: 'season-lights' }), { innerHTML: lightsSvg() }));
    document.querySelector('.side .brand').append(Object.assign(el('span', { class: 'season-hat', id: 'season-hat' }), { innerHTML: HAT }));
    document.body.append(snowflakes());
    placeHat();
    if (!lightTimer) nextLights();
  }
  $('xmas-greet').textContent = t('xmas_greet');
}

function gameIcon(p) {
  return el('span', { class: 'game-icon', style: iconClear(p) ? '' : 'background-image:' + gradient(p) }, iconPicture(p));
}

// A fresh Linux profile can have no cached video while the channel feed
// is unavailable. Keep this pick out of the cache so a refresh always wins.
const featuredSR2 = {
  id: '40t6ClPYXCk',
  title: 'Sega Rally 2 now has 2-player split screen (and 59 updates since launch)',
  date: '2026-12-16',
  url: 'https://www.youtube.com/watch?v=40t6ClPYXCk',
  thumbnails: ['maxresdefault', 'hq720', 'mqdefault'].map(size => `https://i.ytimg.com/vi/40t6ClPYXCk/${size}.jpg`),
};

function renderHomeVideo() {
  const card = $('home-video');
  const video = snap.latest_video || (snap.linux_preview ? featuredSR2 : null);
  card.hidden = !video;
  if (!video) { card.onclick = null; return; }
  const featured = video === featuredSR2;
  const key = JSON.stringify([video.url, video.title, video.date, featured, lang]);
  card.onclick = () => watchVideo(video);
  if (card.dataset.video === key) return;
  card.dataset.video = key;
  card.title = t('home_video_play');
  card.replaceChildren(
    el('span', { class: 'video-art' }, videoPicture(video),
      featured ? el('span', { class: 'video-featured' }, t('social_featured')) : null,
      el('span', { class: 'video-play' }, icon('play'))),
    el('span', { class: 'video-text' },
      featured ? null : el('span', { class: 'video-over' }, t('social_latest')),
      el('strong', { title: video.title }, video.title),
      el('span', { class: 'small' }, [video.date && dayLabel(video.date), 'YouTube'].filter(Boolean).join(' · '))));
}

function renderHome() {
  const games = listed();
  $('engine-story').replaceChildren(engineLogo(), el('span', {}, el('b', {}, 'Nico Engine'),
    el('small', {}, rendererStatus())), icon('chevr'));
  // The season's game takes the engine's place while it lasts
  const feature = seasonGame();
  $('engine-story').hidden = !!feature;
  $('season-feature').hidden = !feature;
  if (feature) {
    const { p, f } = feature;
    $('season-feature').onclick = () => openGame(p);
    $('season-feature').onkeydown = (e) => { if (e.key === 'Enter' && e.target === e.currentTarget) openGame(p); };
    $('season-feature').replaceChildren(gameIcon(p), el('span', {}, el('b', {}, f.title), el('small', {}, f.text)), primaryButton(p));
  }
  $('xmas-greet').hidden = !decorated();

  renderHomeVideo();

  // The collection: a tile for each machine, its games in a window of their own
  // (Without any machine named in the registry: the games themselves)
  const groups = withEmpty(byHardware([...games, ...teasers()]));
  const bare = groups.length === 1 && !groups[0].key;
  $('home-machines').classList.toggle('bare', bare);
  $('home-machines').style.setProperty('--systems', Math.max(1, Math.min(groups.length, 4)));
  $('home-machines').replaceChildren(...(bare ? groups[0].items.map(gameCard) : groups.map(machineTile)));
  renderNews();

}

// A machine's tile: its name, how many games it has and its monogram, in
// its colour (grey while it has none). The whole tile opens the machine's window
function machineTile(g) {
  const n = g.items.length;
  const empty = !n;
  const soon = !empty && g.items.every(isSoon);
  const label = empty ? t('hw_none') : soon ? t('soon') : t(n === 1 ? 'hw_count1' : 'hw_count', { n });
  return el('button', { class: 'machine ' + hwClass(g.key) + (soon ? ' soon' : '') + (empty ? ' empty' : ''), title: groupName(g), onclick: () => openMachine(g) },
    el('span', { class: 'machine-mono', 'aria-hidden': 'true' }, hwMonogram(g)),
    el('span', { class: 'machine-label' }, el('strong', {}, groupName(g)), el('small', {}, label)));
}
// "M3" for Sega Model 3, "PC" for PC, the initials of any other name; the
// registry's "short" when it has one
function hwMonogram(g) {
  if (g.hw && g.hw.short) return g.hw.short.slice(0, 3);
  const name = groupName(g).trim();
  const num = /(\S+)\s+(\d+)$/.exec(name);
  if (num) return num[1][0].toUpperCase() + num[2];
  if (name.length <= 3) return name.toUpperCase();
  return name.split(/\s+/).map((w) => w[0]).join('').slice(0, 3).toUpperCase();
}

// A machine's window: what it was, and its games as cards. Opening a game
// closes it
let machineClose = null;
function openMachine(g) {
  if (machineClose) machineClose();
  const h = g.hw;
  const facts = h ? [['hw_years', h.years], ['hw_cpu', h.cpu], ['hw_graphics', h.graphics]].filter((f) => f[1]) : [];
  const close = () => {
    node.classList.add('leaving');
    setTimeout(() => node.remove(), 180);
    machineClose = null;
  };
  const cards = g.items.map(gameCard);
  const node = el('div', { class: 'modal machine-modal', role: 'dialog', 'aria-modal': 'true', 'aria-label': groupName(g) },
    // As wide as its cards need, so one game does not sit in an empty window
    el('div', { class: `modal-box machine-box ${cards.length ? '' : 'empty '}${g.key ? hwClass(g.key) : 'hwx'}`, style: `--w:${Math.min(1040, Math.max(680, cards.length * 246 + 64))}px` },
      el('button', { class: 'machine-x', 'aria-label': t('close'), onclick: close }, icon('close')),
      el('div', { class: 'machine-head' },
        el('div', {},
          el('span', { class: 'hw ' + (g.key ? hwClass(g.key) : 'hwx') }, t('hw_original')),
          el('h2', {}, groupName(g)),
          h && h.blurb ? el('p', {}, h.blurb) : null),
        facts.length ? el('dl', {}, ...facts.flatMap(([k, v]) => [el('dt', {}, t(k)), el('dd', {}, v)])) : null),
      ...(cards.length ? [
        el('div', { class: 'machine-games' }, ...cards),
        el('div', { class: 'stage-legend' }, ...['research', 'recompiling', 'preview', 'playable', 'polished'].map((s) => stageTag(s))),
      ] : [el('p', { class: 'machine-none' }, el('strong', {}, t('hw_none')), t('hw_none_text'))])));
  // A click on a game: the window goes and the game's page opens
  for (const c of cards) c.addEventListener('click', close);
  node.addEventListener('click', (e) => { if (e.target === node) close(); });
  document.body.append(node);
  machineClose = close;
}

// A game card, in a machine's window on Home: its picture, year, kind and stage
function gameCard(p) {
  const stage = stageOf(p);
  const soon = isSoon(p);
  const year = yearOf(p);
  const node = el('div', { class: 'gcard' + (soon ? ' soon' : '') + (showsLogo(p) ? '' : ' titled'), tabindex: '0', onclick: () => openGame(p) },
    el('div', { class: 'gcard-art', style: `background-image:${gradient(p)}` }, artPicture(p, 'cover')),
    el('div', { class: 'gcard-top' }, soon ? soonBadge(p) : updateChip(p) || engineChip(p, 'chip eng-chip') || el('span'), year ? el('span', { class: 'gcard-year' }, year) : null),
    el('div', { class: 'gcard-in' },
      gameMark(p, 'gcard-logo', 'gcard-title'),
      el('div', { class: 'gcard-meta' }, el('span', {}, genreOf(p)), stageTag(stage)),
      stageMeter(stage)));
  node.addEventListener('keydown', (e) => { if (e.key === 'Enter') openGame(p); });
  return node;
}

// The sidebar: a search over every game, the games the user pinned (in their
// own order, moved by dragging) and the ones played last. The whole
// collection is in the Library, so the sidebar stays as short with forty
// games as with four. Each part folds away. A game has a "..." on hover: a
// quick rename
const allGames = () => [...listed(), ...teasers()];
// Until the user pins, unpins or moves one, the installed games are pinned
// (or, before any is, the first few of the collection)
function pinnedIds() {
  if (snap.pinned) return snap.pinned;
  const games = listed();
  const mine = games.filter((p) => p.state !== 'not_installed');
  return (mine.length ? mine : games.slice(0, 6)).map((p) => p.id);
}
const isPinned = (g) => pinnedIds().includes(g.id);
async function setPinned(g, on) {
  const ids = pinnedIds().filter((id) => id !== g.id);
  if (on) ids.push(g.id);
  const s = await update('set_pinned', { ids });
  if (s && on) toast(t('pinned_done', { name: g.name }), true);
}

let sideQuery = '';
let sideDrag = null;      // a pinned game being moved
let sideDragged = false;  // a move just ended: the click that follows is not one

function sideRow(p, movable) {
  if (isSoon(p)) {
    const node = el('div', { class: 'side-row soon', 'data-id': p.id },
      el('button', { class: 'side-game soon' + (view === 'project' && current === p.id ? ' on' : ''), title: `${p.name} · ${soonText(p)}`, onclick: () => { if (!sideDragged) openProject(p.id); } },
        el('span', { class: 'side-art side-icon', style: `background-image:${gradient(p)}` }, iconPicture(p)),
        el('span', { class: 'side-name' }, p.name),
        el('span', { class: 'side-soon' }, t('wip_short'))));
    if (movable) node.addEventListener('pointerdown', (e) => startSideDrag(e, node));
    return node;
  }
  const more = el('button', { class: 'side-more', title: t('m_rename'), 'aria-label': t('m_rename') }, el('span'), el('span'), el('span'));
  more.addEventListener('click', (e) => { e.stopPropagation(); quickRename(p, more); });
  more.addEventListener('pointerdown', (e) => e.stopPropagation());
  const node = el('div', { class: 'side-row' + (renaming === p.id ? ' renaming' : ''), 'data-id': p.id },
    el('button', { class: 'side-game' + (view === 'project' && current === p.id ? ' on' : ''), title: p.name, onclick: () => { if (!sideDragged) openGame(p); } },
      iconClear(p) ? el('span', { class: 'side-art side-icon clear' }, iconPicture(p))
        : el('span', { class: 'side-art side-icon', style: `background-image:${gradient(p)}` }, iconPicture(p)),
      el('span', { class: 'side-name' }, p.name.replace(/ Native$/, '')),
      onEngine(p) ? el('span', { class: 'side-eng', title: engineTip(p) }, icon('nicoengine')) : null,
      previewFlag(p, 'side-soon'),
      seasonTag(p),
      el('span', { class: 'dot ' + (snap.busy === p.id ? 'busy' : p.running ? 'playing' : hasUpdate(p) ? 'fresh' : p.state) })),
    more);
  if (movable) node.addEventListener('pointerdown', (e) => startSideDrag(e, node));
  return node;
}

function sidePart(key, title, count, rows, extra) {
  const open = !(snap.side_closed || []).includes(key);
  const toggle = () => {
    const closed = (snap.side_closed || []).filter((k) => k !== key);
    if (open) closed.push(key);
    update('set_side_closed', { ids: closed });
  };
  return el('section', { class: 'side-part' + (open ? '' : ' closed'), 'data-part': key },
    el('button', { class: 'side-head', 'aria-expanded': String(open), title: t('side_fold'), onclick: toggle },
      el('span', {}, title), count != null ? el('small', {}, String(count)) : null, icon('chevd')),
    open ? el('div', { class: 'side-list' + (extra ? ' ' + extra : '') }, ...rows) : null);
}

function renderSide() {
  if (sideDrag) return;   // the rows stay as they are under the pointer
  const games = allGames();
  const search = $('side-search');
  search.placeholder = t('side_search', { n: games.length });
  search.setAttribute('aria-label', search.placeholder);
  const parts = [];
  const q = sideQuery.trim().toLowerCase();
  if (q) {
    // Searching: every game whose name (or the original's) has the words
    const hits = games.filter((g) => [g.name, g.default_name, g.about?.original].some((x) => x && x.toLowerCase().includes(q)));
    parts.push(el('div', { class: 'side-list hits' }, ...(hits.length ? hits.map((g) => sideRow(g, false)) : [el('p', { class: 'side-empty' }, t('side_none'))])));
  } else {
    const pinned = pinnedIds().map((id) => games.find((g) => g.id === id)).filter(Boolean);
    parts.push(sidePart('pinned', t('side_pinned'), pinned.length,
      pinned.length ? pinned.map((g) => sideRow(g, pinned.length > 1)) : [el('p', { class: 'side-empty' }, t('side_pin_hint'))], pinned.length > 1 ? 'movable' : ''));
    const recent = listed().filter((p) => p.last_played && !pinned.includes(p)).sort((a, b) => b.last_played - a.last_played).slice(0, 4);
    if (recent.length) parts.push(sidePart('recent', t('side_recent'), null, recent.map((g) => sideRow(g, false))));
  }
  parts.push(el('button', { class: 'side-all' + (view === 'library' ? ' on' : ''), onclick: () => show('library') },
    el('b', {}, t('side_all', { n: games.length })), el('span', {}, t('nav_library'), icon('chevr'))));
  $('side-games').replaceChildren(...parts);
}

// A pinned game is moved up or down with the pointer (not the browser's drag
// and drop: the window takes that for dropping files); letting go keeps the
// order
function startSideDrag(e, node) {
  if (e.button !== 0) return;
  const list = node.parentElement;
  const startY = e.clientY;
  const zoom = node.getBoundingClientRect().height / node.offsetHeight || 1;
  let moved = false;
  const rows = () => [...list.children];
  const move = (ev) => {
    const dy = ev.clientY - startY;
    if (!moved) {
      if (Math.abs(dy) < 5) return;
      moved = true;
      sideDrag = { node };
      node.classList.add('dragging');
      list.classList.add('sorting');
      try { node.setPointerCapture(e.pointerId); } catch {}
    }
    // Where the pointer is among the others: the row goes there
    const others = rows().filter((r) => r !== node);
    const y = ev.clientY;
    let before = null;
    for (const r of others) { const b = r.getBoundingClientRect(); if (y < b.top + b.height / 2) { before = r; break; } }
    const at = (r) => r.getBoundingClientRect().top;
    const was = new Map(others.map((r) => [r, at(r)]));
    if (before !== node.nextSibling) {
      const base = at(node);
      list.insertBefore(node, before);
      node.dataset.shift = String((Number(node.dataset.shift) || 0) + (at(node) - base));
      for (const r of others) {
        const d = was.get(r) - at(r);
        if (d) r.animate([{ transform: `translateY(${d / zoom}px)` }, { transform: 'none' }], { duration: 180, easing: 'cubic-bezier(.2, .8, .2, 1)' });
      }
    }
    node.style.transform = `translateY(${(dy - (Number(node.dataset.shift) || 0)) / zoom}px)`;
  };
  const up = () => {
    window.removeEventListener('pointermove', move);
    window.removeEventListener('pointerup', up);
    window.removeEventListener('pointercancel', up);
    if (!moved) return;
    node.classList.remove('dragging');
    list.classList.remove('sorting');
    node.style.transform = '';
    delete node.dataset.shift;
    sideDrag = null;
    sideDragged = true;
    setTimeout(() => { sideDragged = false; }, 0);
    // The ones on screen in their new order; pinned games that are hidden
    // keep their place at the end
    const shown = rows().map((r) => r.dataset.id);
    update('set_pinned', { ids: [...shown, ...pinnedIds().filter((id) => !shown.includes(id))] });
  };
  window.addEventListener('pointermove', move);
  window.addEventListener('pointerup', up);
  window.addEventListener('pointercancel', up);
}

$('side-search').addEventListener('input', (e) => { sideQuery = e.target.value; renderSide(); });
$('side-search').addEventListener('keydown', (e) => {
  if (e.key === 'Escape') { e.target.value = sideQuery = ''; renderSide(); e.target.blur(); }
  if (e.key === 'Enter') $('side-games').querySelector('.hits .side-game')?.click();
});

// ------------------------------------------------------------ news on Home
// Every update of every game and of the launcher, by day
// Only the newest day with news (today, or else the last one before it); each
// "Show earlier news" adds a few days more
const HOME_DAYS = 1, HOME_DAYS_MORE = 3;
let homeDays = HOME_DAYS;
// Session only. Keep folds across redraws, but show new releases on the same day.
const foldedNews = new Set();
function renderNews() {
  const items = newsItems();
  const days = [];
  for (const e of items) {
    let day = days[days.length - 1];
    const key = e.day || e.title;
    if (!day || day.key !== key) {
      if (days.length === homeDays + 1) break;
      days.push(day = { key, title: e.title, blocks: [] });
    }
    let block = day.blocks.find((b) => b.from === e.from);
    if (!block) day.blocks.push(block = { from: e.from, version: e.number, lines: [], had: [], isNew: false });
    // What the waiting update brings is kept apart from what the installed
    // copy already has, so a day half installed does not look all new
    // (entries come newest first, so the new ones are always met first)
    (block.isNew && !e.isNew ? block.had : block.lines).push(...e.lines);
    block.isNew = block.isNew || !!e.isNew;
  }
  // One day more than shown was gathered, to know whether there are earlier ones
  const earlier = days.length > homeDays;
  if (earlier) days.pop();
  $('home-more').hidden = !earlier;
  $('home-reset').hidden = homeDays === HOME_DAYS;
  const count = (b) => b.lines.length + b.had.length;
  const badge = (p) => p ? gameIcon(p) : el('span', { class: 'mark', 'aria-hidden': 'true' });
  const block = (b, day, single, id) => {
    const p = b.from;
    const name = p ? p.name : 'NicoLauncher';
    const key = JSON.stringify([day, p?.id, b.version]);
    const update = p && b.isNew && hasUpdate(p);
    const installed = p && p.state === 'ready' && !b.isNew && p.news.some((e) => e.number === b.version);
    const from = el(p ? 'button' : 'strong', p ? { class: 'plain', onclick: () => openGame(p, 'news') } : {},
      badge(p), name, p && onEngine(p) ? icon('nicoengine') : null,
      p ? el('small', {}, t('version_short', { n: b.version })) : null);
    const body = el('div', { class: 'feed-body', id },
      el('ul', {}, ...b.lines.map((l) => el('li', {}, ...newsLine(l)))),
      b.had.length ? el('div', { class: 'feed-had' }, icon('check'), t('news_installed')) : null,
      b.had.length ? el('ul', { class: 'had' }, ...b.had.map((l) => el('li', {}, ...newsLine(l)))) : null,
      single && p && artSrc(p, 'background') ? el('button', { class: 'news-art', 'aria-label': p.name,
        onclick: () => openGame(p) }, artPicture(p, 'background')) : null);
    const toggle = el('button', { class: 'plain feed-toggle', 'aria-controls': id,
      onclick: () => setOpen(body.hidden) }, icon('chevd'));
    function setOpen(open) {
      if (open) foldedNews.delete(key); else foldedNews.add(key);
      body.hidden = !open;
      toggle.setAttribute('aria-expanded', String(open));
      toggle.title = t(open ? 'fold_news' : 'unfold_news', { name });
      toggle.setAttribute('aria-label', toggle.title);
    }
    setOpen(!foldedNews.has(key));
    const row = el('div', { class: 'feed-block' },
      el('div', { class: 'feed-from' }, from,
        update ? el('button', { class: 'plain', disabled: !!snap.busy || p.running || !!updAll,
          onclick: () => askUpdate(p) }, icon('download'), t('do_update'))
          : installed ? el('small', { class: 'feed-installed' }, icon('check'), t('st_ready')) : null,
        toggle), body);
    return { row, reveal: () => setOpen(true) };
  };
  const group = (d, dayIndex) => {
    const n = d.blocks.reduce((sum, b) => sum + count(b), 0);
    const rows = d.blocks.map((b, i) => block(b, d.key, n === 1 && days.length === 1, `feed-body-${dayIndex}-${i}`));
    const title = dayHead(d.title, el('small', {}, t(n === 1 ? 'one_change' : 'many_changes', { n })));
    if (rows.length > 1) title.append(el('span', { class: 'jump-links' }, ...d.blocks.map((b, i) =>
      el('button', { class: 'plain', title: b.from?.name || 'NicoLauncher', onclick: () => {
        const { row, reveal } = rows[i];
        reveal();
        row.style.scrollMarginTop = title.offsetHeight + 'px';
        row.scrollIntoView({ block: 'start' });
      } }, badge(b.from), String(count(b))))));
    return el('div', { class: 'news-date entry', tabindex: '-1' }, title, ...rows.map(({ row }) => row));
  };
  $('home-feed').replaceChildren(...(days.length ? days.map(group) : [el('p', { class: 'dim' }, t('home_empty'))]));
  fitHome();
}

// ------------------------------------------------------------ About Nico
// What the project is and how a game is made: the words are the launcher's
// own; the numbers come from the registry
let showGoal = false;
function renderEngineMap() {
  const active = rendererGames();
  const first = active.find((p) => p.engine.first);
  const games = [...snap.projects].sort((a, b) => Number(b === first) - Number(a === first));
  for (const id of ['map-now', 'map-goal']) {
    const selected = (id === 'map-goal') === showGoal;
    $(id).classList.toggle('on', selected);
    $(id).setAttribute('aria-pressed', String(selected));
  }
  $('engine-map').replaceChildren(el('div', { class: 'map-games' }, ...games.map((p) =>
    el('button', { class: 'plain' + (showGoal || active.includes(p) ? ' connected' : ''),
      title: p.name, onclick: () => openGame(p) }, gameIcon(p), el('span', {}, p.name)))),
    el('div', { class: 'map-hub' }, engineLogo(), 'Nico Engine'));
  $('map-caption').textContent = showGoal ? t('map_future') : rendererStatus();
}
function renderAbout() {
  const [top, bottom] = t('ab_title').split('\n');
  $('ab-title').replaceChildren(top, el('br'), el('em', {}, bottom));
  renderEngineMap();
  const game = listed().find((p) => p.id === 'lostworld');
  $('explore-game').hidden = !game;
  if (game) {
    $('explore-game').textContent = t('explore', { name: game.name });
    $('explore-game').onclick = () => openGame(game);
  }
  const step = (ic, name, desc) => el('div', { class: 'step' }, icon(ic), el('b', {}, t(name)), el('p', {}, t(desc)));
  $('ab-pipe').replaceChildren(step('folder', 'copy_step', 'copy_text'), step('refresh', 'ab_p2', 'code_text'),
    step('gear', 'build_step', 'build_text'), step('play', 'native_step', 'native_text'));
  const list = (key) => el('ul', {}, ...t(key).split('|').map((x) => el('li', {}, x)));
  const prod = (glow, ic, name, role, badge, ...body) => el('div', { class: 'ab-prod', style: '--glow:' + glow }, badge,
    el('div', { class: 'tile' + (typeof ic === 'string' ? '' : ' logo') }, typeof ic === 'string' ? icon(ic) : ic), el('h3', {}, name), el('div', { class: 'role' }, t(role)), ...body);
  const onEngine = snap.projects.filter((p) => p.nico_engine).length;
  $('ab-eco').replaceChildren(
    prod('#4f8cff', el('img', { src: 'img/mark.png', alt: '', draggable: 'false' }), 'Nico Launcher', 'ab_launcher', el('span', { class: 'here' }, t('ab_here')), el('p', {}, t('ab_launcher_t')), list('ab_launcher_l')),
    prod('#ff7a3d', engineLogo(), 'Nico Engine', 'ab_engine', el('span', { class: 'here wip' }, t('ab_wip')), el('p', {}, t('ab_engine_t')),
      el('div', { class: 'ab-mig' },
        el('div', { class: 'ab-mig-h' }, el('span', {}, t('ab_engine_on')), el('b', {}, t('ab_engine_of', { n: onEngine, total: snap.projects.length }))),
        el('div', { class: 'ab-mig-row' }, ...snap.projects.map((p) => el('span', { class: p.nico_engine ? 'on' : '', title: p.name }, p.name.replace(/^Nico /, '').replace(/ Native$/, '')))),
        el('div', { class: 'ab-mig-foot' }, t('ab_engine_foot')))),
    prod('#ffc37a', 'inbox', 'Nico Inbox', 'ab_inbox', null, el('p', {}, t('ab_inbox_t')), list('ab_inbox_l')));
  const rule = (ic, n) => el('div', { class: 'ab-p' }, icon(ic), el('b', {}, t(`ab_s${n}`)), el('span', {}, t(`ab_s${n}_t`)));
  $('ab-prin').replaceChildren(rule('ban', 1), rule('disc', 2), rule('code', 3), rule('heart', 4), rule('scale', 5));
  const people = new Set([AUTHOR.github, ...snap.projects.flatMap((p) => (p.credits || []).map((c) => c.github))]);
  const boards = new Set([...snap.projects, ...teasers()].map((p) => p.hardware).filter(Boolean)).size;
  const num = (n, key) => el('div', {}, el('b', {}, String(n)), el('span', {}, t(key)));
  $('ab-numbers').replaceChildren(...[num(snap.projects.length, 'ab_n_games'), boards ? num(boards, 'ab_n_boards') : null,
    num(t('ab_n_free'), 'ab_n_free_t'), num(people.size, 'ab_n_people'), num(t('stat_bytes_n'), 'stat_bytes')].filter(Boolean));
}

// ------------------------------------------------------------ the Roadmap
// Every game by stage, from the ones being looked at to the ones to play. A
// game still to come can be followed: the launcher says when it moves
const RM_COLS = ['radar', 'research', 'recompiling', 'preview'];
function renderRoadmap() {
  const all = [...snap.projects, ...comingSoon()];
  $('rm-cols').replaceChildren(...RM_COLS.map((col) => {
    const games = all.filter((p) => stageOf(p) === col);
    return el('div', { class: 'rm-col' },
      el('h3', {}, stageTag(col), el('small', {}, String(games.length))),
      el('p', {}, t('rm_' + col)),
      ...(games.length ? games.map(roadCard) : [el('div', { class: 'rm-empty' }, t('rm_empty'))]));
  }));
}
function roadCard(p) {
  const soon = isSoon(p);
  const stage = stageOf(p);
  const following = soon && snap.follow && snap.follow[p.id] != null;
  const when = soon ? p.updated : p.latest_news && p.latest_news[0] && p.latest_news[0].title;
  const follow = soon ? el('button', { class: 'follow' + (following ? ' on' : ''), title: t(following ? 'following_hint' : 'follow_hint'),
    onclick: (e) => { e.stopPropagation(); update('set_follow', { id: p.id, follow: !following }); } },
    icon(following ? 'check' : 'bell'), t(following ? 'following' : 'follow')) : null;
  const line = [yearOf(p), genreOf(p)].filter(Boolean).join(' · ');
  const art = el('div', { class: 'rm-art', style: `background-image:${gradient(p)}` }, artPicture(p, 'cover'), hwChip(p));
  const node = el('div', { class: 'rm-card' + (soon ? ' soon' : ''), tabindex: '0', onclick: () => openGame(p) },
    art,
    el('div', { class: 'rm-in' },
      el('b', {}, p.name),
      line ? el('span', { class: 'y' }, line) : null,
      stage === 'polished' ? el('div', {}, stageTag('polished', 'small')) : null,
      soon && p.note ? el('div', { class: 'note' }, p.note) : null,
      soon && p.progress != null ? el('div', { class: 'rm-bar' }, el('i', { style: `width:${p.progress}%` })) : null,
      when || follow ? el('div', { class: 'foot' }, el('span', {}, when ? dayLabel(when) : ''), follow) : null));
  node.addEventListener('keydown', (e) => { if (e.key === 'Enter' && e.target === node) openGame(p); });
  return node;
}

// A followed game that moved to another stage since it was last seen: said
// once, then that stage is the one remembered
const followSaid = new Set();
function noticeFollow() {
  for (const [id, seen] of Object.entries(snap.follow || {})) {
    const p = snap.projects.find((x) => x.id === id) || findTeaser(id);
    if (!p) continue;
    const now = stageOf(p);
    if (now === seen || followSaid.has(id + now)) continue;
    followSaid.add(id + now);
    toast(t('follow_moved', { name: p.name, stage: t('stage_' + now) }), true);
    // Out of the way of the stage it reached: a released game is not followed
    update('set_follow', { id, follow: isSoon(p) });
  }
}

let showHidden = false;
let librarySystem = null;
let listMode = false;
function renderFilters(groups) {
  if (!groups.some((g) => g.key === librarySystem)) librarySystem = null;
  const option = (text, key) => el('button', { class: 'plain', 'aria-pressed': String(librarySystem === key),
    onclick: () => { librarySystem = key; renderLibrary(); } }, text);
  const mode = (list) => el('button', { class: 'plain', 'aria-pressed': String(list === listMode),
    title: t(list ? 'list_mode' : 'cover_mode'), 'aria-label': t(list ? 'list_mode' : 'cover_mode'),
    onclick: () => { listMode = list; renderLibrary(); } }, icon(list ? 'list' : 'grid'));
  $('filters').replaceChildren(option(t('all_systems'), null), ...groups.map((g) => option(groupName(g), g.key)),
    el('span', { class: 'mode' }, mode(false), mode(true)));
  $('cards').classList.toggle('list-mode', listMode);
}

const libraryName = (p) => p.name !== p.default_name ? p.name : p.about?.original || p.name;

function renderLibrary() {
  if (dragging) return;   // the cards stay as they are under the pointer
  $('first-run').hidden = !!snap.install_root;
  $('first-run-title').textContent = snap.missing_root ? t('root_gone_title') : t('first_run_title');
  $('first-run-text').textContent = snap.missing_root ? t('root_gone', { path: snap.missing_root }) : t('first_run');
  if (snap.linux_preview) {
    $('first-run-title').textContent = t('linux_preview');
    if (!snap.missing_root) $('first-run-text').textContent = t('linux_help');
  }
  const hidden = snap.projects.filter((p) => p.hidden).length;
  if (!hidden) showHidden = false;
  const available = showHidden ? snap.projects : listed();
  renderFilters(byHardware([...available, ...teasers()]));
  const matches = (p) => librarySystem == null || (p.hardware || '') === librarySystem;
  const games = available.filter(matches);
  const ready = snap.projects.filter((p) => p.state === 'ready').length;
  // The user's own order is changed by dragging: said once, under the title
  const movable = librarySystem == null && snap.sort === 'custom' && games.length > 1 && !!snap.install_root;
  $('lib-sub').textContent = t('lib_sub', { n: snap.projects.length, ready }) + (movable ? ' · ' + t('lib_drag') : '');

  // How they are listed, and the way back to the hidden ones
  $('lib-tools').replaceChildren(
    hidden ? el('button', { class: 'btn ghost toggle' + (showHidden ? ' on' : ''), 'aria-pressed': String(showHidden), onclick: () => { showHidden = !showHidden; render(); } },
      icon(showHidden ? 'eye' : 'eyeoff'), t('show_hidden', { n: hidden })) : '',
    el('div', { class: 'seg', role: 'radiogroup', 'aria-label': t('sort_label') }, ...['custom', 'name', 'recent'].map((sort) =>
      el('button', { type: 'button', role: 'radio', 'aria-checked': String(snap.sort === sort), class: snap.sort === sort ? 'on' : '',
        onclick: () => { if (snap.sort !== sort) update('set_library_sort', { sort }); } }, t('sort_' + sort)))));

  const cards = $('cards');
  cards.classList.toggle('movable', movable);
  if (!available.length && librarySystem == null) {
    fillCards(movable, [el('div', { class: 'empty-lib' }, el('p', { class: 'dim' }, t('all_hidden')),
      el('button', { class: 'btn ghost', onclick: () => { showHidden = true; render(); } }, icon('eye'), t('show_hidden', { n: hidden })))]);
    return;
  }
  const nodes = [];
  for (const p of games) {
    const art = el('div', { class: 'art', style: `background-image:${gradient(p)}` });
    const cover = artPicture(p, 'cover');
    if (cover) art.append(cover);
    // Hide (or show again) right on the card, when the pointer is on it
    const eye = el('button', { class: 'card-eye', title: t(p.hidden ? 'do_unhide' : 'do_hide'), 'aria-label': t(p.hidden ? 'do_unhide' : 'do_hide') },
      icon(p.hidden ? 'eye' : 'eyeoff'));
    eye.addEventListener('click', (e) => { e.stopPropagation(); setHidden(p, !p.hidden); });
    eye.addEventListener('pointerdown', (e) => e.stopPropagation());
    const top = el('div', { class: 'card-top' },
      gameMark(p, 'card-logo', 'card-title'),
      el('div', { class: 'card-flags' }, p.hidden ? el('span', { class: 'chip' }, t('chip_hidden')) : null, engineChip(p, 'chip eng-chip'), previewFlag(p, 'chip stage-chip'), updateChip(p), platStrip(p), eye));
    // Until there is a folder to install into, the projects are only shown:
    // the welcome box above is the one thing to do. A project that already
    // has a folder of its own stays in use. A card has no button of its own:
    // it opens the project's page, where everything is done
    const locked = !snap.linux_preview && !snap.install_root && !p.dir;
    const card = locked
      ? { class: 'card locked', 'aria-disabled': 'true', title: t('first_run') }
      : { class: 'card', tabindex: '0', onclick: () => { if (!dragged) openProject(p.id); } };
    // The name in big at the top already: not again at the bottom
    if (!showsLogo(p)) card.class += ' titled';
    if (p.hidden) card.class += ' hidden-game';
    if (onEngine(p)) card.class += ' eng-card';
    const node = el('div', card,
      art, top,
      el('div', { class: 'card-foot' },
        el('div', {}, el('h3', { title: libraryName(p) }, libraryName(p)), el('div', { class: 'state' }, ...stateLine(p)),
          snap.sort === 'recent' ? el('div', { class: 'played dim small' }, playedText(p)) : null),
        achBadge(p)));
    node.dataset.id = p.id;
    if (!locked) {
      const shortcut = hasUpdate(p)
        ? el('button', { class: 'btn attn', disabled: !!snap.busy || p.running || !!updAll,
            onclick: (e) => { e.stopPropagation(); askUpdate(snap.projects.find(item => item.id === p.id) || p); } }, icon('download'), t('do_update'))
        : primaryButton(p, false);
      shortcut.addEventListener('pointerdown', (e) => e.stopPropagation());
      shortcut.addEventListener('click', (e) => e.stopPropagation());
      node.querySelector('.card-foot').append(shortcut);
    }
    if (!locked) node.addEventListener('keydown', (e) => { if (e.target !== node) return; if (e.key === 'Enter') openProject(p.id); else if (movable && e.ctrlKey && /^Arrow(Left|Right|Up|Down)$/.test(e.key)) { e.preventDefault(); nudge(p.id, /Left|Up/.test(e.key) ? -1 : 1); } });
    if (movable && !locked) node.addEventListener('pointerdown', (e) => startDrag(e, node));
    nodes.push(node);
  }
  // Then the ones to come: their page only, nothing to move or hide
  for (const s of teasers().filter(matches)) {
    const art = el('div', { class: 'art', style: `background-image:${gradient(s)}` });
    const cover = artPicture(s, 'cover');
    if (cover) art.append(cover);
    const node = el('div', { class: 'card soon' + (showsLogo(s) ? '' : ' titled'), tabindex: '0', title: soonText(s), onclick: () => openProject(s.id) },
      art,
      el('div', { class: 'card-top' }, gameMark(s, 'card-logo', 'card-title'), el('div', { class: 'card-flags' }, soonBadge(s))),
      el('div', { class: 'card-foot' },
        el('div', {}, el('h3', {}, s.about?.original || s.name), el('div', { class: 'state' }, el('span', { class: 'dot' }), t('soon_state')))));
    node.addEventListener('keydown', (e) => { if (e.key === 'Enter') openProject(s.id); });
    nodes.push(node);
  }
  fillCards(movable, nodes);
}

// The cards are put on screen again only when something on them changed:
// coming back to the window looks at the disk again, and cards made anew for
// nothing would flash. `cards.drawn` is what they were made from; dragging
// moves them by hand, so after a drag they are always made anew
function fillCards(movable, nodes) {
  const cards = $('cards');
  const drawn = movable + '|' + nodes.map((n) => n.outerHTML).join('');
  if (cards.drawn !== drawn) {
    cards.drawn = drawn;
    cards.replaceChildren(...nodes);
  }
  fitLibrary();
}

// Every game in sight without scrolling: three covers in a row, or as many
// more as it takes for the last row to fit in the window. Covers are never
// narrower than COVER_MIN: with more games than that leaves room for, the
// page scrolls. A list only gets lower rows
const COVER_MIN = 170;
function fitLibrary() {
  const page = $('view-library'), cards = $('cards');
  if (dragging || !page.clientHeight) return;
  const fits = () => page.scrollHeight <= page.clientHeight + 1;
  cards.classList.remove('tight');
  if (listMode) { cards.classList.toggle('tight', !fits()); return; }
  const gap = parseFloat(getComputedStyle(cards).columnGap) || 0;
  const most = Math.max(1, Math.floor((cards.clientWidth + gap) / (COVER_MIN + gap)));
  for (let cols = Math.min(3, most); cols <= most; cols++) {
    cards.style.setProperty('--cols', cols);
    cards.classList.toggle('tight', (cards.clientWidth + gap) / cols - gap < 200);
    if (fits()) break;
  }
}
new ResizeObserver(fitLibrary).observe($('view-library'));

function playedText(p) {
  if (!p.last_played) return t('played_never');
  const d = new Date(p.last_played * 1000);
  const ago = daysAgo(new Date(d.getFullYear(), d.getMonth(), d.getDate()));
  return ago <= 0 ? t('played_today') : ago === 1 ? t('played_yesterday') : t('played_days', { n: ago });
}

// Hidden: out of the library, the sidebar and Home. Undone from the toast,
// the card (with "Show hidden") or the game's gear menu
async function setHidden(p, hidden) {
  const s = await update('set_project_hidden', { id: p.id, hidden });
  if (s && hidden) toast(t('hidden_done', { name: p.name }), true, { label: t('undo'), go: () => update('set_project_hidden', { id: p.id, hidden: false }) });
}

// ------------------------------------------------------------ the user's order
// In "My order" a card is moved by dragging it (with the pointer, not the
// browser's drag and drop: the window takes that for dropping files). The
// others slide out of its way; letting go keeps the order. Ctrl+arrows move
// the focused card. Hidden games keep their place among the others.
let dragged = false;    // a drag just ended: the click that follows is not a click
let dragging = null;
const fullOrder = (shownIds) => {
  // The ids on screen in their new order, with the ones not on screen (hidden)
  // put back after the game they followed
  const out = [...shownIds];
  snap.projects.forEach((p, i) => {
    if (out.includes(p.id)) return;
    const before = snap.projects.slice(0, i).reverse().find((x) => out.includes(x.id));
    out.splice(before ? out.indexOf(before.id) + 1 : 0, 0, p.id);
  });
  return out;
};
const saveOrder = (ids) => update('set_library_order', { ids: fullOrder(ids) });

function nudge(id, by) {
  const ids = [...$('cards').children].map((n) => n.dataset.id).filter(Boolean);
  const at = ids.indexOf(id);
  const to = at + by;
  if (at < 0 || to < 0 || to >= ids.length) return;
  ids.splice(to, 0, ids.splice(at, 1)[0]);
  saveOrder(ids).then(() => $('cards').querySelector(`[data-id="${id}"]`)?.focus());
}

// Where each card is now, to slide them from there to their new place
function slide(cards, move) {
  const at = (c) => c.getBoundingClientRect();
  const before = new Map(cards.map((c) => [c, at(c)]));
  move();
  for (const c of cards) {
    if (c === dragging?.node) continue;
    c.getAnimations().forEach((x) => x.cancel());
    const a = before.get(c), b = at(c);
    if (!a || (a.left === b.left && a.top === b.top)) continue;
    c.animate([{ transform: `translate(${a.left - b.left}px, ${a.top - b.top}px)` }, { transform: 'none' }], { duration: 220, easing: 'cubic-bezier(.2, .8, .2, 1)' });
  }
}

function startDrag(e, node) {
  if (e.button !== 0) return;
  const start = { x: e.clientX, y: e.clientY };
  let moved = false;
  const box = $('cards');
  const zoom = node.getBoundingClientRect().width / node.offsetWidth || 1;
  // Where a card's slot is on screen: from the layout, not from where it is
  // drawn now (the others are still sliding, the dragged one follows the pointer)
  const slot = (c) => {
    const r = box.getBoundingClientRect();
    return { left: r.left + c.offsetLeft * zoom, top: r.top + c.offsetTop * zoom, w: c.offsetWidth * zoom, h: c.offsetHeight * zoom };
  };
  let grab = null;
  const follow = (ev) => {
    const home = slot(node);
    node.style.transform = `translate(${(ev.clientX - grab.x - home.left) / zoom}px, ${(ev.clientY - grab.y - home.top) / zoom}px) scale(1.03)`;
  };
  const move = (ev) => {
    if (!moved) {
      if (Math.hypot(ev.clientX - start.x, ev.clientY - start.y) < 6) return;
      moved = true;
      const home = slot(node);
      grab = { x: start.x - home.left, y: start.y - home.top };
      dragging = { node };
      node.classList.add('dragging');
      box.classList.add('sorting');
    }
    // Over another card's slot: it takes that card's place
    const cards = [...box.children];
    const over = cards.find((c) => {
      if (c === node || c.classList.contains('soon')) return false;
      const r = slot(c);
      return ev.clientX > r.left && ev.clientX < r.left + r.w && ev.clientY > r.top && ev.clientY < r.top + r.h;
    });
    if (over) {
      const after = cards.indexOf(over) > cards.indexOf(node);
      slide(cards, () => over[after ? 'after' : 'before'](node));
    }
    follow(ev);
  };
  const up = () => {
    document.removeEventListener('pointermove', move);
    document.removeEventListener('pointerup', up);
    document.removeEventListener('pointercancel', up);
    if (!moved) return;
    // Back into its slot, then the order is kept
    const from = node.style.transform;
    node.style.transform = '';
    node.animate([{ transform: from }, { transform: 'none' }], { duration: 200, easing: 'cubic-bezier(.2, .8, .2, 1)' });
    node.classList.remove('dragging');
    $('cards').classList.remove('sorting');
    dragging = null;
    $('cards').drawn = null;
    dragged = true;
    setTimeout(() => { dragged = false; }, 0);
    const ids = [...$('cards').children].map((n) => n.dataset.id).filter(Boolean);
    if (ids.join() !== listedIds().join()) saveOrder(ids);
  };
  const listedIds = () => (showHidden ? snap.projects : listed()).map((p) => p.id);
  document.addEventListener('pointermove', move);
  document.addEventListener('pointerup', up);
  document.addEventListener('pointercancel', up);
}

const PROJECT_NEWS = 3;
let projectNewsAll = false;
let shownProject = null;  // so the hero pictures are not reloaded on every render
// The tab open on a game's page: Overview, What's new or Preservation
let projectTab = 'overview';
function setProjectTab(tab) {
  projectTab = tab;
  renderProject();
  scrollProjectTop();
  markProjectMore();
}
// The page fits the window; what is longer scrolls in its own panel or
// column, and opens at its top
function scrollProjectTop() {
  for (const n of document.querySelectorAll('#view-project, #view-project .body, #view-project .body > div')) n.scrollTop = 0;
}

// A game's page: its picture and what to do with it on top, and under it in
// tabs what the game is, its news, and the record of how it was preserved
let imageList = [];
function openImage(src, frames = [src]) {
  imageList = frames;
  showImage(src);
  $('lightbox').hidden = false;
}
// The picture in the viewer, with the way to the one before and after it
function showImage(src) {
  $('lightbox-img').src = src;
  const n = imageList.length;
  for (const id of ['lightbox-prev', 'lightbox-next', 'lightbox-count']) $(id).hidden = n < 2;
  $('lightbox-prev').setAttribute('aria-label', t('ann_prev'));
  $('lightbox-next').setAttribute('aria-label', t('ann_next'));
  $('lightbox-count').textContent = t('ann_of', { i: imageList.indexOf(src) + 1, n });
}
function stepImage(step) {
  const i = imageList.indexOf($('lightbox-img').getAttribute('src'));
  showImage(imageList[(i + step + imageList.length) % imageList.length]);
}

let heroSlide = 0;
function filmFrames(g) {
  const background = artSrc(g, 'background');
  return [background, ...g.screens.filter((src) => src !== background)].filter(Boolean);
}
// The screenshots in a showcase at the right of the header: the chosen one
// big, with arrows, and up to three small ones under it to pick from. The
// header's own picture stays the game's background, softened behind it
function renderFilm(g) {
  const film = $('film');
  const cover = artSrc(g, 'background');
  const frames = filmFrames(g);
  const n = frames.length;
  if (heroSlide >= n) heroSlide = 0;
  backdrop($('p-bg'), frames[0], frames[0] === cover ? artFocus(g, 'background') : '50% 50%');
  const show = n > 1;
  film.hidden = !show;
  $('p-hero').classList.toggle('showcase', show);
  if (!show) { film.dataset.frames = ''; return; }
  const shot = (i) => (i === 0 && cover ? artPicture(g, 'background') : picture(frames[i]));
  const select = (i) => {
    heroSlide = (i + n) % n;
    const big = film.querySelector('.film-big');
    if (big.dataset.i !== String(heroSlide)) {
      big.dataset.i = heroSlide;
      big.querySelector('.film-shot').replaceChildren(shot(heroSlide));
    }
    film.querySelector('.film-count').replaceChildren(el('b', {}, String(heroSlide + 1)), ' / ' + n);
    // Three small ones at most, a window that follows the chosen one
    const first = Math.max(0, Math.min(heroSlide - 1, n - 3));
    const thumbs = film.querySelector('.film-thumbs');
    const key = first + ' ' + heroSlide;
    if (thumbs.dataset.key === key) return;
    thumbs.dataset.key = key;
    thumbs.replaceChildren(...frames.slice(first, first + 3).map((src, k) => {
      const i = first + k;
      return el('button', { 'aria-label': t('screenshots') + ' ' + (i + 1), 'aria-pressed': String(i === heroSlide), onclick: () => select(i) }, shot(i));
    }), el('button', { class: 'film-all', title: t('enlarge'), onclick: () => openImage(frames[heroSlide], frames) },
      icon('expand'), el('span', {}, t('film_all', { n }))));
  };
  const key = JSON.stringify([lang, frames, artFocus(g, 'background')]);
  if (film.dataset.frames !== key) {
    film.dataset.frames = key;
    const arrow = (step, name) => el('button', { class: 'film-arrow', 'aria-label': t(step < 0 ? 'ann_prev' : 'ann_next'),
      onclick: (e) => { e.stopPropagation(); select(heroSlide + step); } }, icon(name));
    const big = el('div', { class: 'film-big', role: 'button', tabindex: '0', title: t('enlarge'), 'aria-label': t('enlarge'),
      onclick: () => openImage(frames[heroSlide], frames) },
      el('div', { class: 'film-shot' }),
      el('div', { class: 'film-bar' }, arrow(-1, 'chevl'), el('span', { class: 'film-count' }), arrow(1, 'chevr')));
    big.addEventListener('keydown', (e) => {
      if (e.target === big && (e.key === 'Enter' || e.key === ' ')) { e.preventDefault(); openImage(frames[heroSlide], frames); }
    });
    film.replaceChildren(big, el('div', { class: 'film-thumbs' }));
  }
  select(heroSlide);
}

function renderProject() {
  const p = snap.projects.find((x) => x.id === current);
  const soon = !p && findTeaser(current);
  if (!p && !soon) { show('library'); return; }
  const g = p || soon;
  $('view-project').classList.toggle('soon-page', !!soon);
  $('back-label').textContent = t('nav_' + cameFrom);
  if (shownProject !== g.id) {
    shownProject = g.id;
    heroSlide = 0;
    projectNewsAll = false;
    if (!openTab) projectTab = 'overview';
    openTab = null;
    $('p-bg').style.backgroundImage = gradient(g);
    scrollProjectTop();
    if (p) achSeen = markAchievementsSeen(p);
  }
  if (soon) projectTab = 'overview';
  renderFilm(g);
  // The logo or the name in big, drawn again only when that changes
  const mark = showsLogo(g) ? 'logo ' + logoSrc(g) : 'text ' + g.name;
  if ($('p-logo').dataset.mark !== mark) {
    $('p-logo').dataset.mark = mark;
    $('p-logo').replaceChildren(gameMark(g, '', 'page-title'));
  }
  $('p-name').textContent = g.name;
  $('p-name').hidden = !!$('p-logo').children.length;
  const about = g.about || {};
  const stage = stageOf(g);
  $('p-badges').replaceChildren(...[hwChip(g), el('span', { class: 'hw hw-stage ' + STAGES[stage][0] }, el('i'), t('stage_' + stage)), engineChip(g, 'hw hw-eng')].filter(Boolean));
  renderEngineBand(g);
  // "Based on Sega Rally 2 · 1998 · Arcade · Rally racing"
  $('p-orig').hidden = !about.original;
  $('p-orig').replaceChildren(...(about.original ? [
    ...t('based_on', { name: '\u0000' }).split('\u0000').flatMap((part, i) => (i ? [el('b', {}, about.original), part] : [part])),
    ...[about.released, about.genre].filter(Boolean).map((x) => ' · ' + x)] : []));
  $('game-heading').textContent = about.original || g.name;
  $('p-tagline').textContent = about.hook || g.tagline;
  // The tags say less than "Based on ..." and the plates above: shown only
  // when the game has no "about" yet
  $('p-tags').replaceChildren(...(about.original ? [] : g.tags.map((tag) => el('span', { class: 'chip' }, tag))),
    p && p.hidden ? el('button', { class: 'chip hidden-chip', title: t('m_unhide'), onclick: () => setHidden(p, false) }, icon('eyeoff'), t('chip_hidden')) : '');

  // The tabs; a game still to come has only what it is
  $('p-tabs').parentElement.hidden = !!soon;
  $('p-tabs').hidden = !!soon;
  for (const b of $('p-tabs').children) {
    b.classList.toggle('on', b.dataset.tab === projectTab);
    b.onclick = () => setProjectTab(b.dataset.tab);
  }
  const waiting = p ? new Set(p.new_entries.map((e) => e.title)).size : 0;
  $('p-tab-new').textContent = waiting ? String(waiting) : '';
  $('p-tab-overview').hidden = projectTab !== 'overview';
  $('p-tab-news').hidden = projectTab !== 'news';
  $('p-tab-record').hidden = projectTab !== 'record';

  renderOverview(g, !!soon);
  if (soon) { renderTeaser(soon); placeOverview(); return; }
  renderRecord(p);

  const busy = !!snap.busy;
  // Beside the state, the number only; the date and commit are in Details
  const vn = p.version?.number;
  measureDisk();
  // Not installed yet: how much it takes, next to Install
  const need = snap.linux_preview ? null : installNeeds(p);
  const short = need && ((need.here && need.d.free != null && need.d.free < need.here) || (need.apart && disk.kit_free != null && disk.kit_free < need.apart));
  $('p-status').replaceChildren(...stateLine(p), ...(vn != null ? [el('span', { class: 'sep' }, '·'), el('span', { class: 'nowrap' }, t('version_short', { n: vn }))] : []),
    ...(need && need.game ? [el('span', { class: 'sep' }, '·'), el('span', { class: 'nowrap' + (short ? ' size-short' : ''), title: short ? t('size_short') : '' },
      short ? icon('alert') : null, t('size_status', { size: bytes(need.total) }))] : []));

  const btn = (ic, label, fn, cls = '') => el('button', { class: 'btn ' + cls, disabled: busy, onclick: fn }, ic ? icon(ic) : null, label);
  const actions = [primaryButton(p, true)];
  if (p.can_update) {
    const up = btn('up', t('do_update'), () => askUpdate(p), 'lg' + (hasUpdate(p) ? ' attn' : ' idle'));
    if (p.running) { up.disabled = true; up.title = t('playing_hint', { name: p.name }); }
    actions.push(up);
  }
  // Everything else one does with a game is in the menu behind the gear
  manageButton.title = t('manage');
  manageButton.setAttribute('aria-label', t('manage'));
  actions.push(pinButton(p), manageButton);
  $('p-actions').replaceChildren(...actions);
  if (manageMenu) {
    if (manageMenu.project === p.id) fillManageMenu(p); else closeManageMenu();
  }
  // Play would start the old version until the update is finished
  const linuxGame = snap.linux_preview && p.linux_supported;
  $('p-note').hidden = !p.rebuild_pending && !linuxGame;
  if (linuxGame && !p.rebuild_pending) {
    const gog = p.id === 'speedbusters';
    const hint = p.state === 'not_installed' ? 'linux_help'
      : p.state === 'needs_input' ? (gog ? 'linux_gog' : 'linux_zip')
      : p.state !== 'ready' ? (gog ? 'linux_gog_ready' : 'linux_ready')
      : p.can_update && !p.can_rebuild ? 'linux_update_input'
      : p.umu_available ? 'linux_built' : 'linux_missing';
    $('p-note').replaceChildren(icon('info'), t(hint, { file: p.input_label }));
  } else {
    $('p-note').replaceChildren(...(p.rebuild_pending ? [icon('up'), t('unfinished_note', { name: p.name })] : []));
  }

  // Details are facts only; the one link is the code on GitHub
  $('details-title').textContent = t('details') + ' · ' + p.name;
  const installed = p.state !== 'not_installed';
  const details = $('p-details');
  details.replaceChildren(
    el('dt', {}, t('folder')), el('dd', {}, installed ? p.dir : t('not_installed_yet')),
    el('dt', {}, t('source')), el('dd', {}, el('a', { class: 'source', href: '#', title: t('do_github'),
      onclick: (e) => { e.preventDefault(); openLink(p.url); } }, p.url.replace('https://', ''), icon('external'))));
  if (installed && p.version) details.append(el('dt', {}, t('version')), versionDetail(p));
  details.append(...sizeDetails(p, installed));
  if (p.input_label) {
    details.append(el('dt', {}, t('your_file')), el('dd', {}, p.input || `${p.input_label} · ${t('not_chosen')}`));
    details.append(el('div', { class: 'note' }, icon('shield'), t('input_note')));
  }

  // Who made it: the author, then the contributors
  $('p-made').replaceChildren(
    el('div', {}, el('b', {}, AUTHOR.github), ' · ', t('credits_original')),
    ...(p.credits || []).map((c) => el('div', {}, el('b', {}, c.github), ' · ',
      c.role === 'port' && c.os && PLATFORMS.includes(c.os) ? t('credits_port', { os: t('plat_' + c.os) }) : c.role)));

  $('p-news-title').textContent = t('news');
  const news = $('p-news');
  const entry = (e) => el('div', { class: 'entry' + (e.isNew ? ' new' : '') },
    dayHead(e.title, e.isNew ? el('span', { class: 'chip new' }, t('news_new')) : null),
    el('div', { class: 'day-body' },
      el('ul', {}, ...e.lines.map((l) => el('li', {}, ...newsLine(l)))),
      e.had.length ? el('div', { class: 'feed-had' }, el('span', { class: 'feed-had-label' }, icon('check'), t('news_installed'))) : null,
      e.had.length ? el('ul', { class: 'had' }, ...e.had.map((l) => el('li', {}, ...newsLine(l)))) : null));
  // Entries with the same title (several on one date) show as one day. On a
  // day that mixes both, what the waiting update brings goes first and what
  // is already installed below it, dimmed (as in the news on Home)
  const groups = [];
  for (const e of [...p.new_entries.map((n) => ({ ...n, isNew: true })), ...p.news.slice(0, 10).map((n) => ({ ...n, isNew: false }))]) {
    let g = groups.find((x) => x.title === e.title);
    if (!g) groups.push(g = { title: e.title, isNew: false, lines: [], had: [] });
    (g.isNew && !e.isNew ? g.had : g.lines).push(...e.lines);
    g.isNew = g.isNew || e.isNew;
  }
  // The three latest show (and everything not installed yet); the rest
  // waits behind a button, so the tab does not open as a wall of text
  const shown = projectNewsAll ? groups.length : Math.max(PROJECT_NEWS, groups.filter((g) => g.isNew).length);
  const rows = groups.slice(0, shown).map(entry);
  if (groups.length > shown) rows.push(el('button', { class: 'btn ghost small news-more', onclick: () => { projectNewsAll = true; renderProject(); } }, t('home_more')));
  news.replaceChildren(...(rows.length ? rows : [el('p', { class: 'dim' }, t('no_news'))]));
  news.classList.toggle('timeline', rows.length > 0);

  // The newest of it on the Overview, with the way to the rest
  const last = groups[0] || (p.latest_news[0] && { ...p.latest_news[0], had: [] });
  $('p-latest-block').hidden = !last;
  if (last) {
    const lines = [...last.lines, ...last.had];
    $('p-latest-title').textContent = t('home_news');
    $('p-latest').replaceChildren(
      el('div', { class: 'when' }, dayLabel(last.title)),
      el('p', {}, ...newsLine(lines[0] || ''), lines.length > 1 ? ' ' + t('more_news', { n: lines.length - 1 }) : ''),
      el('button', { class: 'link-btn', onclick: () => setProjectTab('news') }, t('all_news') + ' →'));
  }
  renderAchievements(p);
  placeOverview();
}

// The Overview in three columns that fit under the header: what the game is,
// At a glance, then the box to get a PC game and the latest news. The third
// goes when it has nothing in it
function placeOverview() {
  $('p-col-more').hidden = $('p-get-block').hidden && $('p-latest-block').hidden;
  requestAnimationFrame(markProjectMore);
}
// A column or panel with more below fades out at its foot, until scrolled
// to the end
function markProjectMore() { markMore('#view-project .body.one, #view-project .body > div'); }
function markMore(selector) {
  for (const n of document.querySelectorAll(selector)) n.classList.toggle('more', n.scrollTop + n.clientHeight < n.scrollHeight - 4);
}
const markFeedbackMore = () => markMore('#fb-side, #inline-form, #fb-sent');
const markCreditsMore = () => markMore('#contributors, #c-repos');
for (const [id, fn] of [['view-project', markProjectMore], ['view-feedback', markFeedbackMore], ['view-credits', markCreditsMore]]) {
  for (const type of ['scroll', 'toggle', 'input']) $(id).addEventListener(type, fn, true);
  addEventListener('resize', fn);
}

// The Details rows on space: what the game takes now, or what it will take
// and what the drive has free
function sizeDetails(p, installed) {
  const d = diskOf(p.id);
  if (!d) return disk ? [] : [el('dt', {}, t(installed ? 'size_used' : 'size_needed')), el('dd', { class: 'dim' }, t('size_measuring'))];
  const rows = [];
  const free = (bytesFree, drive, need) => {
    if (bytesFree == null) return;
    const short = need && bytesFree < need;
    rows.push(el('dt', {}, drive ? t('size_free', { drive }) : t('size_free_here')),
      el('dd', { class: short ? 'size-short' : '' }, short ? icon('alert') : null, bytes(bytesFree), short ? ` · ${t('size_short')}` : ''));
  };
  if (installed) {
    if (d.used != null) rows.push(el('dt', {}, t('size_used')), el('dd', {}, bytes(d.used)));
    free(d.free, d.drive, 0);
    return rows;
  }
  const n = installNeeds(p);
  if (!n) return rows;
  const kitLine = n.kit ? (n.game ? t(n.apart ? 'size_kit_on' : 'size_kit', { size: bytes(n.kit), drive: disk.kit_drive || '' }) : t('size_kit_only', { size: bytes(n.kit) })) : '';
  if (n.game) {
    rows.push(el('dt', {}, t('size_needed')), el('dd', {}, el('b', {}, t('size_about', { size: bytes(n.game) })),
      kitLine ? el('div', { class: 'dim small' }, kitLine) : null));
  } else if (n.kit) {
    rows.push(el('dt', {}, t('size_needed')), el('dd', {}, kitLine));
  }
  free(d.free, d.drive, n.here);
  if (n.apart) free(disk.kit_free, disk.kit_drive, n.apart);
  if (n.game) rows.push(el('div', { class: 'note' }, icon('hdd'), t('size_note')));
  return rows;
}

// What the game is: from the registry's "about" when it has one, or else its
// description. A part with nothing in it is left out
// Under the picture of a game on Nico Engine: what of the engine it uses, and
// the way to the page that tells what the engine is. The first game on it
// says so
function renderEngineBand(g) {
  const band = $('p-eng');
  band.hidden = !onEngine(g);
  if (band.hidden) return band.replaceChildren();
  const label = g.engine?.first && g.engine.parts?.includes('renderer') ? t('first_short') : engineTip(g);
  band.replaceChildren(el('button', { class: 'plain', onclick: () => show('about') },
    icon('nicoengine'), label, icon('chevr')));
}

function renderOverview(g, soon) {
  const about = g.about || {};
  const story = about.story && about.story.length ? about.story : [g.description].filter(Boolean);
  const box = $('p-story');
  const key = JSON.stringify([lang, g.id, story]);
  if (box.dataset.story !== key) {
    box.dataset.story = key;
    box.replaceChildren(el('p', {}, story[0] || ''));
    if (story.length > 1) {
      const more = el('details', {}, el('summary', {}, t('more_story')), ...story.slice(1).map((x) => el('p', {}, x)));
      more.ontoggle = () => { more.firstChild.textContent = t(more.open ? 'less_story' : 'more_story'); };
      box.append(more);
    }
  }
  // A PC game: where to buy the original (the launcher never downloads it)
  const store = about.store;
  $('p-get-block').hidden = !store;
  if (store) {
    $('p-get').replaceChildren(
      el('p', {}, t('get_text', { name: g.name, game: about.original || g.name, store: store.name })),
      el('button', { class: 'btn primary', onclick: () => openLink(store.url) }, el('span', {}, t('get_btn', { store: store.name })), icon('external')),
      el('small', {}, t('get_note')));
  }
  const facts = [
    // The header already shows the original title, year and genre when available.
    ...(!about.original ? [['g_released', about.released], ['g_genre', about.genre]] : []),
    ['g_hardware', [hwName(g), hwOf(g)?.cpu].filter(Boolean).join(' · ')],
    ...(about.facts || []).map((f) => [null, f.value, f.label]),
  ].filter((f) => f[1]);
  $('p-glance').replaceChildren(...facts.flatMap(([key, value, label]) => [el('dt', {}, key ? t(key) : label), el('dd', {}, value)]),
    el('dt', {}, t('g_stage')), el('dd', {}, stageTag(stageOf(g))));
  if (!soon) renderPlatforms(g);
}

// The record of how a game was preserved: where it came from, how far along
// it is, what was kept as it was and what is new
function renderRecord(p) {
  const about = p.about || {};
  const stage = stageOf(p);
  // How many of the four steps are done, and whether the next is under way
  const done = { radar: 0, research: 0, recompiling: 1, preview: 2, playable: 3, polished: 4 }[stage];
  const half = { research: 0, recompiling: 1, preview: 2 }[stage];
  const row = (key, ...value) => [el('dt', {}, t(key)), el('dd', {}, ...value)];
  const own = el('span', {}, t(p.nico_engine ? 'rec_engine_nico' : 'rec_engine_own') + (p.nico_engine && engineParts(p).length ? ' · ' + engineParts(p).join(', ') : ''));
  const source = el('a', { href: '#', onclick: (e) => { e.preventDefault(); openLink(p.url); } }, p.url.replace('https://', ''), icon('external'));
  const list = (title, cls, items) => el('div', { class: cls }, el('h3', {}, title), el('ul', {}, ...items.map((x) => el('li', {}, x))));
  $('p-record').replaceChildren(el('div', { class: 'record' },
    el('h2', {}, icon('book'), t('rec_title')),
    el('dl', {},
      ...(about.original ? row('g_original', [about.original, about.released].filter(Boolean).join(' · ')) : []),
      ...(p.hardware ? row('g_hardware', [hwName(p), hwOf(p)?.cpu].filter(Boolean).join(' · ')) : []),
      ...row('rec_method', t('rec_method_v')),
      ...row('rec_engine', own, p.nico_engine ? '' : el('span', { class: 'moving' }, ' · ' + t('rec_engine_moving'))),
      ...row('rec_source', source)),
    el('div', { class: 'track' }, ...t('rec_steps').split('|').map((s, i) =>
      el('div', { class: 's' + (i < done ? ' on' : i === half ? ' half' : '') }, el('i'), s))),
    el('div', { class: 'two' },
      list(t('rec_keep'), 'keep', t('rec_keep_list').split('|')),
      list(t('rec_new'), '', about.adds && about.adds.length ? about.adds.map((x) => x.title) : t('rec_new_list').split('|'))),
    el('div', { class: 'own' }, icon('shield'), el('span', {}, t('rec_own')))));
}

// The page of a project still to come: in place of Play, when it comes, and
// where it is on its way
function renderTeaser(s) {
  closeManageMenu();
  $('p-actions').replaceChildren(soonBadge(s, 'lg'), pinButton(s));
  $('p-status').replaceChildren();
  $('p-note').hidden = true;
  $('p-ach-strip').hidden = true;
  $('p-latest-block').hidden = false;
  $('p-latest-title').textContent = soonText(s);
  $('p-latest').replaceChildren(...[
    s.note ? el('p', {}, s.note) : null,
    s.progress != null ? el('div', { class: 'rm-bar' }, el('i', { style: `width:${s.progress}%` })) : null,
    el('p', { class: 'dim' }, t('soon_note')),
    el('button', { class: 'link-btn', onclick: () => show('roadmap') }, t('nav_roadmap') + ' →')].filter(Boolean));
}

// Pins the game to the sidebar, or takes it off
function pinButton(g) {
  const on = isPinned(g);
  const label = t(on ? 'pin_off' : 'pin_on');
  return el('button', { class: 'btn lg icon-only pin' + (on ? ' on' : ''), title: label, 'aria-label': label, 'aria-pressed': String(on), onclick: () => setPinned(g, !on) }, icon('pin'));
}

// ------------------------------------------------------------ game menu
// The gear beside Play: the rest of what one does with a game, as a menu
// (open its folder, a shortcut, rename, change the file, rebuild, GitHub,
// report a problem, uninstall). One button for the whole life of the page,
// so a menu that is open stays put while the page is drawn again
const manageButton = el('button', { class: 'btn lg icon-only manage', 'aria-haspopup': 'menu', 'aria-expanded': 'false',
  onclick: (e) => { e.stopPropagation(); if (manageMenu) closeManageMenu(); else openManageMenu(e.detail === 0); } }, icon('gear'));
let manageMenu = null;   // the open menu, with .project = the id it is for

function manageItems(p) {
  const busy = !!snap.busy || (snap.linux_preview && p.running);
  const installed = p.state !== 'not_installed';
  const file = p.input ? p.input.split(/[\\/]/).pop() : p.input_label;
  const groups = [[], [], [], []];
  groups[0].push(['info', t('details'), null, false, () => openGameDialog($('details-modal'), manageButton)]);
  if (installed) groups[0].push(['folder', t('m_open_folder'), null, busy, () => call('open_folder', { id: p.id })]);
  if (snap.linux_preview && installed) groups[0].push(['monitor', t('linux_link'), null, busy, () => addShortcut(p)]);
  else if (p.state === 'ready') groups[0].push(['monitor', t('m_shortcut'), null, busy, () => addShortcut(p)]);
  else if (!snap.linux_preview) groups[0].push(['folder', t('do_existing'), null, busy, () => chooseExisting(p)]);
  // Only a setting: it can change while a task runs
  groups[0].push(['pencil', t('m_rename'), null, false, () => rename(p)]);
  groups[0].push(['image', t('m_artwork'), null, false, () => artwork(p)]);
  if (logoSrc(p)) groups[0].push(['type', t(p.text_title ? 'm_logo' : 'm_text_title'), null, false, () => setTextTitle(p, !p.text_title)]);
  groups[0].push(p.hidden ? ['eye', t('m_unhide'), null, false, () => setHidden(p, false)] : ['eyeoff', t('m_hide'), t('m_hide_sub'), false, () => setHidden(p, true)]);
  if ((!snap.linux_preview || installed) && p.input_label) groups[1].push(['file', t('m_change_file'), file, busy, () => chooseInput(p, false)]);
  if (p.can_rebuild) groups[1].push(['hammer', t('m_rebuild'), t('m_rebuild_sub'), busy, () => startTask(p, 'build')]);
  groups[2].push(['github', t('do_github'), null, false, () => openLink(p.url), 'ext']);
  groups[2].push(['bug', t('fb_report_game'), null, busy, () => feedback('bug', p.id)]);
  if (installed && !snap.linux_preview) groups[3].push(['trash', t('m_uninstall'), null, busy, () => uninstall(p), 'danger']);
  const out = [];
  for (const g of groups.filter((x) => x.length)) {
    if (out.length) out.push(el('div', { class: 'menu-sep', role: 'separator' }));
    for (const [ic, label, sub, off, fn, cls] of g) {
      out.push(el('button', { class: 'menu-item' + (cls ? ' ' + cls : ''), role: 'menuitem', tabindex: '-1', disabled: off,
        onclick: () => { closeManageMenu(); fn(); } },
        icon(ic), el('span', { class: 'menu-text' }, el('span', {}, label, cls === 'ext' ? icon('external') : null), sub ? el('small', {}, sub) : null)));
    }
  }
  return out;
}

function fillManageMenu(p) {
  const focused = manageMenu.contains(document.activeElement) ? [...manageMenu.querySelectorAll('.menu-item')].indexOf(document.activeElement) : -1;
  manageMenu.replaceChildren(...manageItems(p));
  if (focused >= 0) manageMenu.querySelectorAll('.menu-item')[focused]?.focus();
  placeManageMenu();
}

// Under the gear, or above it when there is more room there; in a window too
// short for either, the menu scrolls. On big screens the page is zoomed, so
// the place is worked out in the window's pixels and then turned into the
// menu's own
function placeManageMenu() {
  manageMenu.style.maxHeight = '';
  const g = manageButton.getBoundingClientRect();
  const m = manageMenu.getBoundingClientRect();
  const z = m.width / manageMenu.offsetWidth || 1;
  const roof = document.querySelector('.titlebar')?.getBoundingClientRect().bottom || 0;
  const room = { below: window.innerHeight - g.bottom - 16, above: g.top - roof - 16 };
  const below = m.height <= room.below || room.below >= room.above;
  const height = Math.min(m.height, below ? room.below : room.above);
  const left = Math.max(8, Math.min(g.left, window.innerWidth - m.width - 8));
  manageMenu.style.left = left / z + 'px';
  manageMenu.style.top = (below ? g.bottom + 8 : g.top - 8 - height) / z + 'px';
  if (height < m.height) manageMenu.style.maxHeight = height / z + 'px';
}

function openManageMenu(byKeyboard) {
  const p = snap.projects.find((x) => x.id === current);
  if (!p) return;
  manageMenu = el('div', { class: 'menu', role: 'menu', 'aria-label': t('manage') });
  manageMenu.project = p.id;
  manageMenu.addEventListener('keydown', manageKeys);
  document.body.append(manageMenu);
  fillManageMenu(p);
  manageButton.classList.add('open');
  manageButton.setAttribute('aria-expanded', 'true');
  if (byKeyboard) manageMenu.querySelector('.menu-item:not(:disabled)')?.focus();
}

function closeManageMenu(refocus) {
  if (!manageMenu) return;
  manageMenu.remove();
  manageMenu = null;
  manageButton.classList.remove('open');
  manageButton.setAttribute('aria-expanded', 'false');
  if (refocus) manageButton.focus();
}

function manageKeys(e) {
  const items = [...manageMenu.querySelectorAll('.menu-item:not(:disabled)')];
  const i = items.indexOf(document.activeElement);
  const go = (n) => { e.preventDefault(); items[(n + items.length) % items.length]?.focus(); };
  if (e.key === 'ArrowDown') go(i + 1);
  else if (e.key === 'ArrowUp') go(i < 0 ? -1 : i - 1);
  else if (e.key === 'Home') go(0);
  else if (e.key === 'End') go(-1);
  else if (e.key === 'Tab') closeManageMenu();
}

// A click anywhere else, Escape, scrolling the page or resizing the window
// closes it
document.addEventListener('pointerdown', (e) => { if (manageMenu && !manageMenu.contains(e.target) && !manageButton.contains(e.target)) closeManageMenu(); });
document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && manageMenu) { e.stopPropagation(); closeManageMenu(true); } }, true);
window.addEventListener('resize', () => closeManageMenu());
$('view-project').addEventListener('scroll', () => closeManageMenu());

// ------------------------------------------------------------ achievements
// Each project writes its own list (save/achievements.json in its folder);
// the launcher only shows it. Achievements unlocked since the page was last
// opened are marked as new for that visit.
let achSeen = 0;
const achKnown = new Map();   // project id -> ids unlocked, while the launcher runs
const unlockedOf = (p) => p.achievements.filter((a) => a.unlocked > 0);

// ------------------------------------------------------------ platforms
// Where a game runs: small icons on its card, a row on its page. The
// launcher installs the Windows version; the others have their own guide
// on GitHub. Windows is drawn here; the apple and the penguin are masks
// (img/platforms), painted in the text colour
const PLATFORMS = ['windows', 'macos', 'linux'];
const WINDOWS_GLYPH = '<path fill="currentColor" d="m6648 4741v1863c0 4-1 7-1 11-6 46-48 79-95 73l-1850-245c-45-2-81-39-81-84v-1620h1c0-47 38-85 84-85l1850 3h7c47 0 85 38 85 84zm-2227-3v1586c-6 46-48 79-95 73l-1744-217c-43-4-77-40-77-84v-1355c0-46 38-84 85-84l1739-4h8c46 0 84 38 84 85zm0-1911v1545c0 46-38 84-84 84h-1756c-47 0-85-38-85-84v-1324c0-42 32-79 74-84l1748-220c6-1 12-2 19-2 46 0 84 38 84 85zm2142 1629h-1857c-47 0-85-38-85-84v-1589h1c0-42 31-78 73-84l1850-242c6-1 12-2 18-2 47 0 85 38 85 85v1832c0 46-38 84-85 84z"/>';
function platGlyph(os) {
  const s = el('span', { class: 'pico' });
  if (os === 'windows') s.innerHTML = `<svg viewBox="2480 2480 4240 4240">${WINDOWS_GLYPH}</svg>`;
  else s.classList.add('pmask', 'pm-' + os);
  return s;
}
// The ones this launcher knows (a newer list may name others), Windows when
// the registry says nothing
const platsOf = (p) => (p.platforms?.length ? p.platforms : [{ os: 'windows' }]).filter((x) => PLATFORMS.includes(x.os));
const platList = (xs) => xs.map((x) => t('plat_' + x.os)).join(t('plat_and'));
// Installed from GitHub, not from here
const fromGithub = (x) => x.os !== 'windows' && !x.soon;
// On a card, top right: where it runs today
function platStrip(p) {
  const xs = platsOf(p).filter((x) => !x.soon);
  if (!xs.length) return null;
  return el('span', { class: 'plat-strip', title: platList(xs) }, ...xs.map((x) => platGlyph(x.os)));
}
// Keep each platform next to its install guide, even when the row wraps.
function renderPlatforms(p) {
  const xs = platsOf(p);
  if (!xs.length) return;
  const links = xs.map((x) => {
    const name = t('plat_' + x.os);
    const label = name + ' · ' + t(x.soon ? 'plat_soon' : fromGithub(x) ? 'plat_github' : 'plat_here');
    const attrs = { title: label, 'aria-label': label };
    if (fromGithub(x)) return el('a', { ...attrs, class: 'plat-guide', href: '#',
      onclick: (e) => { e.preventDefault(); openLink(x.guide || p.url); } }, platGlyph(x.os), name, icon('external'));
    return el('span', { ...attrs, class: x.soon ? 'dim' : '' }, platGlyph(x.os), name, x.soon ? ' · ' + t('plat_soon') : '');
  });
  $('p-glance').append(el('dt', {}, t('platforms')), el('dd', { id: 'p-plat' }, ...links));
}

function achBadge(p) {
  if (!p.achievements.length) return null;
  return el('span', { class: 'ach-badge', title: t('ach_title') }, icon('trophy'), `${unlockedOf(p).length}/${p.achievements.length}`);
}

function markAchievementsSeen(p) {
  const key = 'ach-seen-' + p.id;
  let seen = 0;
  try { seen = Number(localStorage.getItem(key)) || 0; } catch (e) { /* no storage: nothing is marked */ }
  const newest = Math.max(0, ...p.achievements.map((a) => a.unlocked));
  try { if (newest > seen) localStorage.setItem(key, String(newest)); } catch (e) { /* ignore */ }
  // The first visit marks nothing: everything would be new
  return seen;
}

function achDate(unix) {
  return new Date(unix * 1000).toLocaleDateString(lang === 'es' ? 'es-ES' : 'en-GB', { day: 'numeric', month: 'short', year: 'numeric' });
}

// Card of one achievement, in the full list
function achCard(a) {
  const on = a.unlocked > 0;
  const fresh = on && achSeen > 0 && a.unlocked > achSeen;
  let foot;
  if (on) foot = [icon('check'), t('ach_unlocked_on', { date: achDate(a.unlocked) })];
  else if (a.goal > 1) foot = [el('div', { class: 'ach-mini' }, el('div', { style: `width:${achPct(a)}%` })), el('span', {}, achProgress(a))];
  else foot = [t('ach_locked')];
  return el('div', { class: 'ach' + (on ? ' on' : '') + (fresh ? ' fresh' : '') },
    el('div', { class: 'ach-icon' }, icon(on ? 'trophy' : 'lock')),
    el('div', { class: 'ach-body' },
      el('div', { class: 'ach-name' }, a.name, fresh ? el('span', { class: 'chip new' }, t('news_new')) : null),
      a.description ? el('div', { class: 'ach-desc' }, a.description) : null,
      el('div', { class: 'ach-foot' }, ...foot)));
}
const achPct = (a) => (100 * a.progress) / a.goal;
const achProgress = (a) => a.progress_text || `${a.progress.toLocaleString('en-US')} / ${a.goal.toLocaleString('en-US')}`;
// Unlocked first, newest first; then the rest in the project's own order
const achOrder = (p) => [...unlockedOf(p)].sort((a, b) => b.unlocked - a.unlocked).concat(p.achievements.filter((a) => !a.unlocked));

function renderAchievements(p) {
  const total = p.achievements.length;
  $('p-ach-strip').hidden = !total;
  $('p-ach-got').textContent = unlockedOf(p).length;
  $('p-ach-total').textContent = ' / ' + total;
  $('p-ach-all').onclick = () => openAchievements(p);
}

function openAchievements(p) {
  const list = p.achievements, got = unlockedOf(p).length;
  $('ach-modal-title').textContent = `${t('ach_title')} · ${p.name}`;
  $('ach-modal-count').textContent = t('ach_count', { n: got, total: list.length });
  $('ach-modal-bar').style.width = `${(100 * got) / list.length}%`;
  $('ach-modal-close').textContent = t('close');
  const grid = $('ach-modal-grid');
  grid.replaceChildren(...achOrder(p).map(achCard));
  openGameDialog($('ach-modal'), $('p-ach-all'));
}

// Scroll the game dialog, not the project underneath. Restore focus on close.
function openGameDialog(box, trigger) {
  const body = box.querySelector('.game-dialog-body');
  const close = box.querySelector('.game-dialog-head button');
  const dismiss = () => {
    closeAsk = null;
    box.hidden = true;
    trigger.focus({ preventScroll: true });
  };
  closeAsk = dismiss;
  close.onclick = dismiss;
  box.onclick = (e) => { if (e.target === box) dismiss(); };
  box.onkeydown = (e) => {
    if (e.key !== 'Tab') return;
    const links = box.querySelectorAll('button, [tabindex="0"], a[href]');
    const end = links[links.length - 1];
    if (e.shiftKey ? e.target === close : e.target === end) {
      e.preventDefault();
      (e.shiftKey ? end : close).focus();
    }
  };
  box.hidden = false;
  body.scrollTop = 0;
  body.focus({ preventScroll: true });
}

// A toast when a refresh finds achievements unlocked since the last one (the
// launcher refreshes when its window comes back, as after closing a game)
function noticeAchievements() {
  for (const p of snap.projects) {
    if (!p.achievements.length) continue;
    const got = unlockedOf(p);
    const before = achKnown.get(p.id);
    achKnown.set(p.id, new Set(got.map((a) => a.id)));
    if (!before) continue;
    const fresh = got.filter((a) => !before.has(a.id));
    if (fresh.length === 1) toast(t('ach_toast_one', { name: p.name, ach: fresh[0].name }), true);
    else if (fresh.length > 1) toast(t('ach_toast_many', { name: p.name, n: fresh.length }), true);
  }
}

function renderSettings() {
  $('s-root').textContent = snap.install_root || (snap.missing_root ? `${snap.missing_root} · ${t('not_found')}` : t('not_chosen'));
  for (const b of $('s-lang').children) b.classList.toggle('on', b.dataset.lang === lang);
  const season = seasonNow();
  $('s-season-row').hidden = !season;
  if (season) {
    $('s-season-help').textContent = t('season_help', { day: new Date(season.until + 'T12:00').toLocaleDateString(lang, { day: 'numeric', month: 'long' }) });
    for (const b of $('s-season').children) b.classList.toggle('on', (b.dataset.on === '1') === !snap.season_off);
  }
  renderStorage();
}

// Settings, Storage: each installed game, the build kit, and what is left
// free on the drives they are on
function renderStorage() {
  const box = $('s-storage');
  if (view === 'settings') measureDisk();
  if (!disk) { box.replaceChildren(el('p', { class: 'dim' }, t('size_measuring'))); return; }
  const games = snap.projects.map((p) => ({ p, d: diskOf(p.id) })).filter((x) => x.d && x.d.used != null)
    .sort((a, b) => b.d.used - a.d.used);
  const total = games.reduce((sum, x) => sum + x.d.used, 0) + disk.kit_used;
  const max = Math.max(1, ...games.map((x) => x.d.used), disk.kit_used);
  const line = (art, name, sub, size, cls) => el('div', { class: 'st-row ' + (cls || '') }, art,
    el('div', { class: 'st-name' }, el('b', {}, name), sub ? el('span', { class: 'dim small' }, sub) : null,
      el('span', { class: 'st-bar' }, el('i', { style: `width:${Math.max(1.5, (size / max) * 100)}%` }))),
    el('span', { class: 'st-size' }, bytes(size)));
  const rows = games.map(({ p, d }) => line(el('span', { class: 'side-art side-icon' + (iconClear(p) ? ' clear' : ''), style: iconClear(p) ? '' : `background-image:${gradient(p)}` }, iconPicture(p)), p.name, p.dir, d.used));
  if (!games.length) rows.push(el('p', { class: 'dim st-empty' }, t('storage_none')));
  if (disk.kit_used) rows.push(line(el('span', { class: 'st-ico' }, icon('box')), t('storage_kit'), t('storage_kit_sub'), disk.kit_used, 'kit'));
  // Every drive once, with what is free on it
  const drives = new Map();
  if (snap.linux_preview && snap.install_root) {
    const d = disk.projects.find((entry) => entry.drive && entry.free != null);
    if (d && d.drive && d.free != null) drives.set(d.drive, d.free);
  }
  for (const { d } of games) if (d.drive && d.free != null) drives.set(d.drive, d.free);
  if (disk.kit_drive && disk.kit_free != null && disk.kit_used) drives.set(disk.kit_drive, disk.kit_free);
  box.replaceChildren(...rows,
    el('div', { class: 'st-foot' }, el('span', { class: 'dim' }, [...drives].map(([drive, free]) => t('storage_free', { size: bytes(free), drive })).join(' · ')),
      el('span', {}, t('storage_total'), ' ', el('b', {}, bytes(total)))));
}

// Group contributors by name and translated role across the whole catalogue.
const AUTHOR = { github: 'snicolast', url: 'https://github.com/snicolast' };
function renderCredits() {
  const contributors = new Map();
  const pageLink = (p) => el('button', { class: 'plain', title: p.name, onclick: () => openGame(p) }, gameIcon(p));
  for (const p of snap.projects) {
    for (const c of p.credits || []) {
      const role = c.role === 'port' && PLATFORMS.includes(c.os) ? t('credits_port', { os: t('plat_' + c.os) }) : c.role;
      const key = c.github + '/' + role;
      if (!contributors.has(key)) contributors.set(key, { c, role, projects: [] });
      contributors.get(key).projects.push(p);
    }
  }
  $('contributors').replaceChildren(...Array.from(contributors.values(), ({ c, role, projects }) =>
    el('div', { class: 'credit' },
      el('button', { class: 'plain credit-text', onclick: () => openLink(c.url) },
        el('b', {}, c.github, ' ↗'), el('small', {}, role)), ...projects.map(pageLink))));
  $('c-repos').replaceChildren(...snap.projects.map((p) =>
    el('div', { class: 'credit' }, pageLink(p),
      el('button', { class: 'plain credit-text', onclick: () => openGame(p) },
        el('b', {}, p.name), el('small', {}, p.about?.original || p.default_name)),
      el('button', { class: 'plain', title: p.url, onclick: () => openLink(p.url) }, icon('github'), t('source'), '↗'))));
  requestAnimationFrame(markCreditsMore);
}

// ---------------------------------------------------------------- feedback
// Two ways out. A problem or an idea opens GitHub in the browser with an
// issue already filled in (the versions, and for a problem the log when an
// install or build failed): the user reads it there and sends it. Contact is
// private, for business and specific matters: the launcher sends it itself
// to snicolast's mailbox, and keeps it to send later if the mailbox does not
// answer. Its kind stays "talk", what the mailbox has always taken.
const HUB = 'https://github.com/snicolast/NicoLauncher-Hub';
const FB_KINDS = [
  { id: 'bug', icon: 'bug', where: 'fb_where_issue' },
  { id: 'idea', icon: 'bulb', where: 'fb_where_idea' },
  { id: 'talk', icon: 'mail', where: 'fb_where_private', private: true },
];
// Older launchers also sent recomp proposals: they stay in Your messages
const FB_ICON = { bug: 'bug', idea: 'bulb', recomp: 'joystick', talk: 'mail' };
// Shortest Contact message the mailbox takes (nico-inbox TALK_MIN)
const TALK_MIN = 20;
let sysInfo = null;      // Windows and graphics card, asked once
let lastFail = null;     // { project, action, when, log } of the last task that failed

function versionLine(p, say = t) {
  if (p.state === 'not_installed') return say('fb_not_installed');
  const v = p.version || {};
  return [v.number != null ? say('version_short', { n: v.number }) : null, v.commit ? v.commit.slice(0, 7) : null].filter(Boolean).join(' · ');
}

// The open problems of the launcher and of every game, in one GitHub search
function reportedUrl() {
  const repos = [HUB, ...snap.projects.map((p) => p.url)].map((u) => 'repo:' + u.replace(/^https:\/\/github\.com\//, ''));
  return 'https://github.com/search?type=issues&q=' + encodeURIComponent(`is:issue is:open ${repos.join(' ')}`);
}

// Keep a separate form per topic in memory. A background refresh must never
// replace a draft or copy private contact details into a public report.
let inboxOpen = false;
let topic = 'bug';
let previousFormKey = '';
const forms = new Map();
function selectTopic(kind) {
  topic = kind;
  inboxOpen = false;
  renderFeedback();
}
function renderFeedback() {
  const inbox = snap.feedback_inbox !== false;
  if (!inbox && topic === 'talk') topic = 'bug';
  $('write-tab').setAttribute('aria-pressed', String(!inboxOpen));
  $('sent-tab').setAttribute('aria-pressed', String(inboxOpen));
  $('compose').hidden = inboxOpen;
  $('fb-cards').replaceChildren(...FB_KINDS.map((k) => {
    const off = k.private && !inbox;
    return el('button', { class: 'topic ' + k.id, disabled: off, 'aria-pressed': String(k.id === topic),
      onclick: () => selectTopic(k.id) },
      el('span', { class: 'fb-badge ' + k.id }, icon(k.icon)),
      el('span', {}, el('b', {}, t('fb_' + k.id + '_title')), el('small', {}, t(off ? 'fb_unavailable' : k.where))),
      icon('chevr'));
  }));
  if (view === 'feedback' && !inboxOpen) {
    const formKey = JSON.stringify([lang, snap.projects.map((p) => [p.id, p.name])]);
    if (previousFormKey !== formKey) {
      for (const [kind, form] of forms) forms.set(kind, feedback(kind, null, undefined, form.read(), true));
      previousFormKey = formKey;
    }
    if (!forms.has(topic)) forms.set(topic, feedback(topic, null, undefined, null, true));
    const form = forms.get(topic);
    if ($('inline-form').firstChild !== form.node) $('inline-form').replaceChildren(form.node);
    form.refresh();
  }
  const waiting = snap.feedback_outbox || 0;
  $('fb-outbox').hidden = !waiting;
  $('fb-outbox').replaceChildren(icon('send'), el('span', {}, waiting === 1 ? t('fb_outbox_one') : t('fb_outbox_many', { n: waiting })));
  const sys = $('fb-system');
  sys.replaceChildren(
    el('dt', {}, t('fb_launcher')), el('dd', {}, launcherVersion(t)),
    el('dt', {}, t('fb_system')), el('dd', {}, sysInfo ? sysInfo.os : '...'),
    el('dt', {}, t('fb_cpu')), el('dd', {}, sysInfo ? sysInfo.cpu || '?' : '...'),
    el('dt', {}, t('fb_gpu')), el('dd', {}, sysInfo ? sysInfo.gpu : '...'));
  for (const p of snap.projects) sys.append(el('dt', {}, shortName(p)), el('dd', { class: p.state === 'not_installed' ? 'dim' : '' }, versionLine(p)));
  renderSent();
  // The button to what goes with a message: under the three ways to write,
  // or under the messages, so the page fits the window
  const info = $('fb-info'), home = inboxOpen ? $('fb-sent') : $('fb-side');
  if (info.parentNode !== home) home.append(info);
  requestAnimationFrame(markFeedbackMore);
}

function field(label, control) {
  return el('label', { class: 'field' }, el('span', {}, label), control);
}

// The form of one kind of message. A problem or an idea goes on to GitHub;
// Contact is sent from here. `keep` carries what was typed when switching
// from one to another.
function feedback(kind, projectId, withLog, keep, inline = false) {
  const box = el('div', { class: 'modal', role: 'dialog', 'aria-modal': 'true' });
  const close = () => { if (!inline) { closeAsk = null; box.remove(); } };
  const bug = kind === 'bug';
  const priv = kind === 'talk';
  const body = [];
  let where = keep?.where || projectId || (bug ? (snap.projects.find((p) => p.state !== 'not_installed') || {}).id : null) || 'launcher';
  const targets = [{ id: 'launcher', name: t('fb_launcher_name') }, ...snap.projects.map((p) => ({ id: p.id, name: shortName(p) }))];
  if (!targets.some((x) => x.id === where)) where = 'launcher';
  const seg = el('select', {}, ...targets.map((x) => el('option', { value: x.id }, x.name)));
  seg.value = where;
  seg.onchange = () => { where = seg.value; drawAttach(); };
  const attach = el('div', { class: 'fb-attach' });
  const logBox = el('input', { type: 'checkbox' });
  logBox.checked = keep?.log ?? (withLog !== false);
  const failHere = () => bug && lastFail && lastFail.project === where;
  const drawAttach = () => {
    const items = details(where).map(([k, v]) => el('div', { class: 'fb-attach-row' }, icon('check'), el('span', {}, k), el('span', { class: 'dim' }, v)));
    if (failHere()) items.push(el('label', { class: 'fb-attach-row toggle' }, logBox, icon('file'),
      el('span', {}, t('fb_attach_log', { action: t('act_' + lastFail.action), when: lastFail.when }))));
    attach.replaceChildren(el('h3', {}, t('fb_attach')), ...items);
  };
  const input = (ph, max = 140) => el('input', { type: 'text', placeholder: t(ph), maxlength: max });
  const title = input(priv ? 'fb_subject_ph' : bug ? 'fb_title_ph' : 'fb_idea_ph');
  const text = el('textarea', { rows: bug ? 4 : 5, maxlength: 4000, placeholder: t(priv ? 'fb_message_ph' : bug ? 'fb_what_ph' : 'fb_idea_what_ph') });
  const contact = input('fb_contact_ph', 120);
  // Contact is not support: said once more, and ticked, before it can go
  const notSupport = el('input', { type: 'checkbox' });
  if (keep) {
    title.value = keep.title || '';
    text.value = keep.text || '';
    contact.value = keep.contact || '';
    notSupport.checked = !!keep.confirmed;
  }
  // What was typed goes along to the other form
  const switchTo = (other) => {
    const typed = { title: title.value, text: text.value };
    if (inline) {
      forms.set(other, feedback(other, null, undefined, { ...(forms.get(other)?.read() || {}), ...typed, where }, true));
      selectTopic(other);
    } else {
      close();
      feedback(other, where === 'launcher' ? null : where, undefined, typed);
    }
  };
  const toOther = (ico, ask, other, label) => el('span', { class: 'fb-to-one ' + other }, icon(ico), el('span', {}, t(ask)),
    el('button', { type: 'button', class: 'link', onclick: () => switchTo(other) }, t(label)));
  if (priv) {
    body.push(el('p', { class: 'dim' }, t('fb_talk_lead')),
      field(t('fb_subject'), title),
      field(t('fb_message'), text),
      field(t('fb_contact'), contact),
      el('label', { class: 'fb-confirm' }, notSupport, el('span', {}, t('fb_talk_confirm'))),
      el('div', { class: 'fb-to-bug' }, toOther('bug', 'fb_is_bug', 'bug', 'fb_to_bug'), toOther('bulb', 'fb_is_idea', 'idea', 'fb_to_idea')));
  } else {
    body.push(el('p', { class: 'dim' }, t(`fb_${kind}_lead`)),
      field(t('fb_where'), seg),
      field(t('fb_title_label'), title),
      field(t(bug ? 'fb_what' : 'fb_idea_what'), text));
    body.push(attach);
    drawAttach();
    // An idea that is really a problem: the report, with what was typed
    if (!bug) body.push(el('div', { class: 'fb-to-bug' }, toOther('bug', 'fb_is_bug', 'bug', 'fb_to_bug')));
  }
  const status = el('div', { class: 'fb-status', hidden: true });
  const say = (msg) => { status.hidden = false; status.replaceChildren(icon('info'), el('span', {}, msg)); };
  const card = el('div', { class: inline ? 'fb-box inline' : 'modal-box fb-box' });
  // What the box turns into once the message has left (or is kept for later)
  let delivered = false;
  const reset = () => {
    if (!inline) return close();
    forms.delete(kind);
    if (topic === kind) renderFeedback();
  };
  const done = (ok) => card.replaceChildren(el('div', { class: 'fb-done' + (ok ? ' ok' : ' later') },
    el('span', { class: 'fb-done-badge' }, icon(ok ? 'check' : 'send')),
    el('h2', {}, t(ok ? 'fb_ok_title' : 'fb_queued_title')),
    el('p', { class: 'dim' }, t(ok ? 'fb_ok_text' : 'fb_queued_text')),
    el('div', { class: 'modal-actions' }, el('button', { class: 'btn primary', onclick: reset }, t('close')))));
  const send = async () => {
    go.disabled = true;
    go.replaceChildren(el('span', { class: 'spinner' }), t('fb_sending'));
    status.hidden = true;
    try {
      const r = await invoke('send_feedback', { message: {
        kind, about: null, title: title.value.trim(), system: null,
        text: text.value.trim(), contact: contact.value.trim() || null,
        // Only the launcher's version: a business message needs no more
        details: details(null, true).slice(0, 1),
      } });
      if (r.status === 'sent' || r.status === 'queued') { delivered = true; snap.feedback_outbox = r.outbox || 0; done(r.status === 'sent'); await update('snapshot'); return; }
      say(r.status === 'limited' ? t('fb_limited') : t('fb_failed', { err: r.error || '?' }));
    } catch (e) {
      say(t('fb_failed', { err: String(e) }));
    }
    go.disabled = false;
    go.replaceChildren(icon('send'), t('fb_send'));
  };
  // Nothing to send without a title; Contact also needs a real message and the tick
  const short = () => Math.max(0, TALK_MIN - text.value.trim().length);
  const ready = () => !!title.value.trim() && (!priv || (!short() && notSupport.checked));
  const go = el('button', { class: 'btn primary', disabled: !ready(), onclick: () => {
    if (priv) return send();
    const log = failHere() && logBox.checked ? lastFail.log : null;
    openLink(feedbackUrl(where, { kind, title: title.value.trim(), text: text.value.trim(), log }));
    if (!inline) close();
  } }, icon(priv ? 'send' : 'external'), t(priv ? 'fb_send' : 'fb_go'));
  for (const c of [title, text, notSupport]) c.addEventListener(c === notSupport ? 'change' : 'input', () => { go.disabled = !ready(); });
  card.append(
    el('div', { class: 'fb-box-head' }, el('span', { class: 'fb-badge ' + kind }, icon(FB_ICON[kind])), el('h2', {}, t(`fb_${kind}_title`))),
    ...body,
    status,
    priv ? el('p', { class: 'fb-go-note dim small' }, icon('lock'), t('fb_private_note')) : el('p', { class: 'fb-go-note dim small' }, t('fb_go_note')),
    el('div', { class: 'modal-actions' }, inline ? null : el('button', { class: 'btn ghost', onclick: close }, t('cancel')), go));
  if (inline) {
    const fields = card.querySelectorAll('.field');
    const pair = el('div', { class: 'subject-fields' });
    if (!priv) {
      fields[0].before(pair);
      pair.append(fields[0], fields[1]);
    }
    const counter = el('small', { class: 'field-count' });
    const measure = () => {
      const left = priv && text.value.trim() ? short() : 0;
      counter.textContent = left ? t('fb_min', { n: left }) : text.value.length + ' / ' + text.maxLength;
    };
    text.closest('.field').querySelector('span').append(counter);
    text.addEventListener('input', measure);
    measure();
    const read = () => delivered ? null : ({ title: title.value, text: text.value, contact: contact.value, confirmed: notSupport.checked, log: logBox.checked, where });
    if (attach.parentNode) {
      const summary = el('details', { class: 'attachments' }, el('summary', {}, t('fb_attach')));
      attach.replaceWith(summary);
      summary.append(attach);
    }
    return { node: card, read, refresh: drawAttach };
  }
  box.append(card);
  closeAsk = close;
  document.body.append(box);
  title.focus();
}

const shortName = (p) => p.name.replace(/ Native$/, '');

// ---------------------------------------------------------------- replies
// What was sent from the Feedback page, and snicolast's answers. The mailbox
// keeps the answer next to the message; the launcher asks for the answers to
// its own messages with its random sender id (never published), so only it
// gets them. A new answer lights the Feedback item of the sidebar.
const sentAll = () => (snap && snap.feedback_sent) || [];
const repliesUnseen = () => sentAll().filter((m) => m.reply && !m.reply_seen);
let sentMore = false;

function sentAgo(when) {
  const d = Math.round((Date.now() / 1000 - when) / 86400);
  return d <= 0 ? t('today') : d === 1 ? t('yesterday') : t('fbr_days', { n: d });
}

function aboutName(m) {
  if (m.kind === 'recomp') return t('fb_recomp_title');
  if (m.kind === 'talk' && !m.about) return t('fb_talk_title');
  if (!m.about || m.about === 'launcher') return t('fb_launcher_name');
  const p = snap.projects.find((x) => x.id === m.about);
  return p ? shortName(p) : m.about;
}

function renderSent() {
  const all = sentAll();
  const unseen = repliesUnseen().length;
  const dot = $('nav-fb-dot');
  dot.hidden = !unseen;
  dot.textContent = unseen || '';
  // Feedback in the title bar: green, with what happened, while an answer
  // waits to be read
  $('tb-feedback').classList.toggle('replied', unseen > 0);
  $('tb-fb-label').textContent = unseen ? t('fbr_head') : t('nav_feedback');
  $('fb-sent').hidden = !inboxOpen;
  $('sent-tab').textContent = t('fbr_title') + (unseen ? ' (' + unseen + ')' : '');
  if (!all.length) {
    $('fb-sent-list').replaceChildren(el('p', { class: 'dim' }, t('no_messages')));
    return;
  }
  // Answers not read first, then the newest
  const list = [...all].sort((a, b) => ((b.reply && !b.reply_seen) - (a.reply && !a.reply_seen)) || ((b.reply?.at || b.written) - (a.reply?.at || a.written)));
  const shown = sentMore ? list : list.slice(0, 4);
  const rows = shown.map((m) => {
    const fresh = m.reply && !m.reply_seen;
    const state = m.reply ? el('span', { class: 'fbr-chip replied' + (fresh ? ' fresh' : '') }, icon('chat'), t('fbr_replied'))
      : m.status === 'queued' ? el('span', { class: 'fbr-chip later' }, icon('send'), t('fbr_waiting'))
      : el('span', { class: 'fbr-chip' }, icon('check'), t('fbr_sent'));
    return el('button', { class: 'fbr-row' + (fresh ? ' fresh' : '') + (m.reply ? '' : ' plain'), disabled: !m.reply, onclick: () => openReply(m.id) },
      el('span', { class: 'fb-badge ' + m.kind }, icon(FB_ICON[m.kind] || 'chat')),
      el('span', { class: 'fbr-what' }, el('b', {}, m.title), el('span', { class: 'dim small' }, aboutName(m) + ' · ' + sentAgo(m.written))),
      state,
      m.reply ? el('span', { class: 'fbr-go' }, icon('chevr')) : el('span', { class: 'fbr-go' }));
  });
  if (!sentMore && list.length > 4) rows.push(el('button', { class: 'link fbr-more', onclick: () => { sentMore = true; renderSent(); } }, t('fbr_more', { n: list.length - 4 })));
  $('fb-sent-list').replaceChildren(...rows);
}

// One answer: what the user sent, quoted, snicolast's reply under it, what
// the user wrote back to it, and a box to write back (once more)
let replyClose = null;
function openReply(id) {
  const m = sentAll().find((x) => x.id === id);
  if (!m || !m.reply || replyClose) return;
  const box = el('div', { class: 'modal', role: 'dialog', 'aria-modal': 'true' });
  // Closing tells snicolast it was read
  replyClose = async () => {
    replyClose = null;
    box.remove();
    if (!m.reply_seen) await update('mark_reply_read', { id: m.id, reaction: null });
  };
  // What was written back already, oldest first
  const mine = m.inbox_id ? sentAll().filter((x) => x.reply_to === m.inbox_id).sort((a, b) => a.written - b.written) : [];
  const yours = mine.map((x) => el('div', { class: 'fbr-mine-reply' },
    el('span', { class: 'dim small' }, t('fbr_you') + ' · ' + sentAgo(x.written) + (x.status === 'queued' ? ' · ' + t('fbr_waiting') : '')),
    el('div', { class: 'fbr-bubble mine' }, ...x.text.split('\n').filter(Boolean).map((l) => el('p', {}, l)))));
  // Writing back is a Contact message that names the answer: it goes only
  // when the mailbox can be reached, and an older answer has no id to name
  const canWrite = m.inbox_id && snap.feedback_inbox !== false;
  const write = el('div', { class: 'fbr-write' });
  if (canWrite) {
    const text = el('textarea', { rows: 3, maxlength: 4000, placeholder: t('fbr_write_ph') });
    const status = el('div', { class: 'fb-status', hidden: true });
    const go = el('button', { class: 'btn primary', disabled: true }, icon('send'), t('fbr_send'));
    text.addEventListener('input', () => { go.disabled = !text.value.trim(); });
    go.onclick = async () => {
      go.disabled = true;
      go.replaceChildren(el('span', { class: 'spinner' }), t('fb_sending'));
      status.hidden = true;
      const fail = (msg) => { status.hidden = false; status.replaceChildren(icon('info'), el('span', {}, msg)); go.disabled = false; go.replaceChildren(icon('send'), t('fbr_send')); };
      try {
        const r = await invoke('send_feedback', { message: {
          kind: 'talk', about: m.about || null, title: ('Re: ' + m.title.replace(/^(Re: )+/, '')).slice(0, 140), system: null,
          text: text.value.trim(), contact: null, details: details(null, true).slice(0, 1), reply_to: m.inbox_id,
        } });
        if (r.status === 'sent' || r.status === 'queued') {
          snap.feedback_outbox = r.outbox || 0;
          write.replaceChildren(el('p', { class: 'fbr-sent-ok small' }, icon('check'), t(r.status === 'sent' ? 'fbr_sent_ok' : 'fb_queued_text')));
          await update('snapshot');
          return;
        }
        fail(r.status === 'limited' ? t('fb_limited') : t('fb_failed', { err: r.error || '?' }));
      } catch (e) {
        fail(t('fb_failed', { err: String(e) }));
      }
    };
    write.append(field(t('fbr_write'), text), status, el('div', { class: 'fbr-write-go' }, go));
  }
  box.addEventListener('click', (e) => { if (e.target === box) replyClose(); });
  const answer = el('div', { class: 'fbr-answer' },
    el('div', { class: 'fbr-by' }, el('img', { src: 'img/snicolast.png', alt: 'snicolast', draggable: 'false' }), el('span', { class: 'dim small' }, sentAgo(m.reply.at))),
    el('div', { class: 'fbr-bubble' }, ...m.reply.text.split('\n').filter(Boolean).map((l) => el('p', {}, l))));
  box.append(el('div', { class: 'modal-box fb-box fbr-box' },
    el('div', { class: 'fb-box-head' }, el('span', { class: 'fb-badge talk' }, icon('chat')), el('h2', {}, t('fbr_head'))),
    el('div', { class: 'fbr-quote' },
      el('div', { class: 'fbr-quote-head dim small' }, el('span', { class: 'fb-badge ' + m.kind }, icon(FB_ICON[m.kind] || 'chat')),
        t('fbr_about') + ' · ' + aboutName(m) + ' · ' + sentAgo(m.written)),
      el('b', {}, m.title),
      m.text ? el('p', { class: 'dim' }, m.text) : null),
    answer,
    ...yours,
    canWrite ? write : null,
    el('p', { class: 'fb-go-note dim small' }, icon('lock'), t('fbr_private')),
    el('div', { class: 'modal-actions' },
      el('button', { class: canWrite ? 'btn ghost fbr-close' : 'btn primary fbr-close', onclick: () => replyClose() }, t('close')))));
  document.body.append(box);
  box.querySelector('.fbr-close').focus();
}

// A notice for answers that arrived and were not opened: once per answer
// each time the launcher starts, and again for one that comes while it is
// open. It stays until it is read or closed: an answer is worth more than a
// toast that goes by itself.
const repliesNoticed = new Set();
function noticeReplies() {
  if (!snap) return;
  const fresh = repliesUnseen().filter((m) => !repliesNoticed.has(m.id + ':' + m.reply.at));
  if (!fresh.length) return;
  for (const m of fresh) repliesNoticed.add(m.id + ':' + m.reply.at);
  document.querySelectorAll('.fbr-toast').forEach((n) => n.remove());
  const all = repliesUnseen();
  const go = () => { node.remove(); if (all.length === 1) openReply(all[0].id); else { inboxOpen = true; show('feedback'); } };
  const node = el('div', { class: 'fbr-toast', role: 'status' },
    el('span', { class: 'fb-badge talk' }, icon('chat')),
    el('div', { class: 'fbr-toast-text' }, el('b', {}, t('fbr_head')),
      el('span', { class: 'dim small' }, all.length === 1 ? '«' + all[0].title + '»' : t('fbr_toast_many', { n: all.length }))),
    el('button', { class: 'btn primary small', onclick: go }, t('fbr_read')),
    el('button', { class: 'fbr-toast-x', 'aria-label': t('close'), onclick: () => node.remove() }, icon('close')));
  $('toasts').append(node);
}

// The answers live in the author's mailbox: asked for after each refresh, on
// their own, so a mailbox that does not answer slows nothing else
async function collectReplies() {
  if (!snap || snap.feedback_inbox === false) return;
  try { snap = await invoke('collect_replies'); render(); } catch (e) { /* asked again next time */ }
}

// The launcher's version, and whether it is the installed or the portable copy
function launcherVersion(say) {
  if (snap.linux_preview) return 'v' + snap.version + ' · ' + say('linux_preview');
  return 'v' + snap.version + ' · ' + say(snap.portable ? 'fb_portable' : 'fb_installed');
}

// What goes with a message about `where` (a project id, or 'launcher'), as
// [label, value] rows. Always in English: it is read on GitHub.
function details(where, english) {
  const say = (key, vars) => (english ? STR.en[key].replace(/\{(\w+)\}/g, (_, k) => vars?.[k] ?? '') : t(key, vars));
  const p = snap.projects.find((x) => x.id === where);
  const rows = [[say('fb_launcher'), launcherVersion(say)]];
  // On GitHub, the registry's name: the one the author knows it by
  if (p) {
    rows.push([english ? p.default_name : shortName(p), versionLine(p, say)]);
  }
  if (sysInfo) rows.push([say('fb_system'), sysInfo.os], [say('fb_cpu'), sysInfo.cpu || '?'], [say('fb_gpu'), sysInfo.gpu]);
  return rows;
}

// Problems and ideas go to the issues of the repository they are about.
// GitHub fills its form from the address: the user reads it there and sends it.
const URL_MAX = 7500;
function feedbackUrl(where, { kind = 'bug', title, text, log }) {
  const p = snap.projects.find((x) => x.id === where);
  const base = `${p ? p.url : HUB}/issues/new`;
  const facts = details(where, true).map(([k, v]) => `- **${k}:** ${v}`).join('\n');
  // The user's name in their own paths stays out of a public page. A very long
  // line (a linker's command line, thousands of characters) keeps only its start:
  // whole, it would push the error lines after it out of the address
  const LINE_MAX = 300;
  const all = log ? log.split('\n').filter((l) => l.trim())
    .map((l) => l.replace(/([A-Za-z]:\\Users\\)[^\\\r\n]+/gi, '$1<user>'))
    .map((l) => snap.linux_preview ? l.replace(/(\/home\/)[^/\r\n]+(?=\/)/g, '$1<user>') : l)
    .map((l) => (l.length > LINE_MAX ? `${l.slice(0, LINE_MAX)} […]` : l)) : [];
  let lines = all;
  const make = () => {
    const ask = kind === 'idea' ? 'Suggestion' : 'What happened?';
    let md = `**${ask}**\n\n${text}\n\n**Details**\n\n${facts}`;
    if (lines.length) md += `\n\n<details><summary>Log of the last ${STR.en['act_' + lastFail.action]} (failed)</summary>\n\n\`\`\`\n${lines.join('\n')}\n\`\`\`\n</details>`;
    return `${base}?title=${encodeURIComponent(title)}&body=${encodeURIComponent(md)}`;
  };
  // A long log does not fit in an address: as many of its last lines as fit,
  // where the error is (the first line to keep found by halving)
  let url = make();
  if (url.length <= URL_MAX || all.length < 2) return url;
  let lo = 1, hi = all.length - 1;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    lines = all.slice(mid);
    if (make().length <= URL_MAX) hi = mid;
    else lo = mid + 1;
  }
  lines = all.slice(lo);
  return make();
}

function clock(ms) {
  const s = Math.floor(ms / 1000);
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
}

function renderDock() {
  const dock = $('dock');
  dock.hidden = !task;
  if (!task) return;
  dock.classList.toggle('collapsed', !logOpen);
  $('dock-title').textContent = t(snap.linux_preview && task.action === 'setup' ? 'linux_task' : 'task_' + task.action, { name: task.name });
  const cls = task.done ? (task.ok ? 'ok' : 'fail') : '';
  $('dock-spin').className = 'spinner ' + cls;
  // In plain words what is going on; the technical lines are in the log
  const dx = task.done && !task.ok ? task.dx : null;
  $('dock-step').textContent = task.done ? t(task.ok ? 'task_ok' : dx ? 'task_failed_dx' : 'task_failed')
    : (task.phase ? t(task.phase) : task.label) + (task.amount ? ` · ${task.amount}` : '');
  $('dock-time').textContent = clock((task.ended || Date.now()) - task.started);
  const bar = $('dock-fill').parentElement;
  bar.className = 'progress ' + (cls || (task.total ? '' : 'busy'));
  $('dock-fill').style.width = task.done ? '' : (task.total ? `${Math.round(((task.step - 0.5) / task.total) * 100)}%` : '');
  $('dock-toggle').textContent = t(logOpen ? 'hide_log' : 'show_log');
  $('dock-cancel').hidden = task.done;
  $('dock-close').hidden = !task.done;
  $('dock-report').hidden = !(task.done && !task.ok);
  renderDiagnosis(dx);
}

// A failed task whose cause the launcher knows (diagnose.rs): what happened
// in plain words, and the button that fixes it, above the log
function renderDiagnosis(dx) {
  const box = $('dock-dx');
  box.hidden = !dx;
  if (!dx) { box.replaceChildren(); return; }
  const p = snap && snap.projects.find((x) => x.id === task.project);
  const name = p ? p.name : task.name;
  const kit = { path: (snap && snap.kit_dir) || '' };
  const failed = task.action;
  let ico = 'info', text = [], tip = null, go = t('dx_retry'), fix = () => startTask(p, failed);
  switch (dx.kind) {
    case 'kit_damaged':
      ico = 'shield'; text = [t('dx_kit_damaged')]; tip = t('dx_kit_tip', kit); go = t('dx_kit_damaged_go');
      fix = () => startTask(p, failed, { kind: 'repair_kit', tools: dx.tools });
      break;
    case 'kit_blocked':
      ico = 'shield'; text = [t('dx_kit_blocked', kit)];
      break;
    case 'wrong_input':
      ico = 'file'; text = [t('dx_wrong_input', { file: p ? p.input_label : '' })];
      if (dx.detail.length) text.push(el('code', { class: 'dx-detail' }, dx.detail.join('\n')));
      go = t('dx_wrong_input_go');
      fix = () => chooseInput(p, true, false, true);
      break;
    case 'stale_build':
      ico = 'hammer'; text = [t('dx_stale_build')]; go = t('dx_stale_build_go');
      fix = () => startTask(p, 'build', { kind: 'clean_build' });
      break;
    case 'disk_full':
      ico = 'ban'; text = [t('dx_disk_full', { drive: (/^[a-z]:/i.exec((p && p.dir) || '') || [name])[0] })];
      break;
    case 'locked':
      ico = 'lock'; text = [t('dx_locked', { name })];
      if (p && /\\program files/i.test(p.dir || '')) tip = t('dx_program_files');
      break;
    case 'server_down':
      ico = 'refresh'; text = [t('dx_server_down')];
      break;
    case 'network':
      ico = 'refresh'; text = [t('dx_network')];
      break;
  }
  const title = t(`dx_${dx.kind}_t`, { name });
  const button = el('button', { class: 'btn primary', onclick: () => { if (p && !working()) fix(); } }, go);
  box.replaceChildren(
    el('span', { class: 'dx-ico' }, icon(ico)),
    el('div', { class: 'dx-text' }, el('h3', {}, title), ...text.map((x) => (typeof x === 'string' ? el('p', {}, x) : x)), tip ? el('p', { class: 'dx-tip' }, tip) : null),
    el('div', { class: 'dx-actions' }, button));
}

function appendLog(text) {
  const log = $('dock-log');
  const stick = log.scrollTop + log.clientHeight >= log.scrollHeight - 30;
  log.append(text + '\n');
  if (stick) log.scrollTop = log.scrollHeight;
  // The steps are numbered: "[2/5] Recompiling..."
  const m = /^\[(\d+)\/(\d+)\]\s*(.*)$/.exec(text);
  if (m) { task.step = +m[1]; task.total = +m[2]; task.label = m[3]; }
  else if (text.trim() && !task.total) task.label = text.trim();
  // A download's progress ("  32 of 120 MB") goes beside the phase
  const mb = /^\s+(\d+(?: of \d+)? MB)$/.exec(text);
  task.amount = mb ? mb[1] : (/^\s/.test(text) ? task.amount : '');
  const phase = PHASES.find(([re]) => re.test(m ? m[3] : text));
  if (phase) {
    // Between two attempts it says so; once data comes it is the phase again
    if (phase[1] !== 'ph_retry') task.resume = '';
    else {
      if (task.phase !== 'ph_retry') task.resume = task.phase;
      task.amount = '';   // the next attempt starts from zero
    }
    task.phase = phase[1];
  } else if (mb && task.phase === 'ph_retry') task.phase = task.resume;
  else if (m) task.phase = '';   // a step with no plain wording: its own name
}

// What the engine's and the projects' lines mean, for someone who has never
// built a program. First match wins.
const PHASES = [
  [/ Trying again in \d+ s \(/, 'ph_retry'],
  [/^Downloading the source of /, 'ph_source'],
  [/^Unpacking\.\.\.$/, 'ph_unpack'],
  [/^(Getting the build tools|Extracting verified Linux|Downloading (llvm-mingw|llvm|zig|cmake|ninja|python)\b|Unpacking )/i, 'ph_tools'],
  [/^(Up to date|New version)/, 'ph_check_update'],
  [/winget|Installing (Python|Build Tools|the C\+\+)|Visual Studio Installer/i, 'ph_pc_tools'],
  [/^(Getting the libraries|Downloading )/, 'ph_libs'],
  [/^Extracting the ROM/, 'ph_rom'],
  [/^Recompiling/, 'ph_recomp'],
  [/^(Configuring|Setting up Visual Studio)/, 'ph_configure'],
  [/^(Compiling the tests|Testing)/, 'ph_tests'],
  [/^(Compiling|Building)/, 'ph_compile'],
  [/^Copying/, 'ph_place'],
];

// Announcements: notes from the author that are not news of a game (help
// wanted, a call for testers, something important). They come from
// announcements.json in the Hub; the Rust side leaves out those that have
// expired or are for a game that is not installed, and says which ones the
// user has already seen (those from before they started count as seen).
// One not seen yet makes the megaphone in the title bar beat; each one
// counts as seen as soon as the window shows it, so it stays quiet until
// there is a new one. An important one opens by itself.
let annClose = null;
const annAll = () => (snap && snap.announcements) || [];
const annUnseen = () => annAll().filter((a) => !a.seen);

// Pictures of announcements not seen yet are fetched ahead, so the window
// shows them at once when it opens
const annFetched = new Set();
function renderAnnounce() {
  const unseen = annUnseen();
  for (const a of unseen) {
    if (a.image && !annFetched.has(a.image)) { annFetched.add(a.image); new Image().src = a.image; }
  }
  const b = $('announce');
  b.hidden = !annAll().length;
  b.classList.toggle('unread', unseen.length > 0);
  b.classList.toggle('important', unseen.some((a) => a.level === 'important'));
  b.title = t('ann_title');
  $('announce-label').textContent = unseen.length === 1 ? (unseen[0].label || t('ann_new'))
    : unseen.length ? t('ann_new_many', { n: unseen.length }) : '';
}

// The text is plain: a line is a paragraph, and lines that start with "- "
// make a list. Nothing in it is read as HTML.
function annBody(lines) {
  const out = [];
  let list = null;
  for (const line of lines) {
    if (line.startsWith('- ')) {
      if (!list) { list = el('ul', { class: 'ann-list' }); out.push(list); }
      list.append(el('li', {}, line.slice(2)));
    } else { list = null; out.push(el('p', {}, line)); }
  }
  return out;
}

function openAnnouncements(startId) {
  const all = annAll();
  if (!all.length || annClose) return;
  let i = Math.max(0, all.findIndex((a) => a.id === (startId ?? annUnseen()[0]?.id)));
  const shown = new Set();
  const box = el('div', { class: 'modal ann', role: 'dialog', 'aria-modal': 'true' });
  annClose = async () => {
    annClose = null;
    box.remove();
    const ids = all.filter((a) => shown.has(a.id) && !a.seen).map((a) => a.id);
    if (ids.length) await update('mark_announcements_seen', { ids });
    else renderAnnounce();
  };
  box.addEventListener('click', (e) => { if (e.target === box) annClose(); });
  const draw = () => {
    const a = all[i];
    // Seen as soon as it is on screen, not when the window is closed: the
    // title bar stays usable above it, and updating the launcher from there
    // or closing it would otherwise bring the same one back on the next start
    if (!shown.has(a.id) && !a.seen) call('mark_announcements_seen', { ids: [a.id] });
    shown.add(a.id);
    const p = a.game && snap.projects.find((x) => x.id === a.game);
    const head = el('div', { class: 'ann-head' });
    // The game's picture and logo, or a large megaphone
    const usual = () => {
      head.classList.toggle('game', !!p);
      if (p) {
        head.style.backgroundImage = gradient(p);
        head.prepend(...[p.hero ? picture(p.hero, 'ann-hero') : null, gameMark(p, 'ann-logo', 'ann-title')].filter(Boolean));
      } else head.prepend(el('span', { class: 'ann-art', 'aria-hidden': 'true' }, icon('megaphone')));
    };
    // The announcement's own picture fills the top instead, cut to the frame
    // from its middle. Until it arrives the frame keeps its size, so nothing
    // jumps; if it cannot be loaded the window looks as without one
    if (a.image) {
      head.classList.add('pic');
      const img = el('img', { src: a.image, alt: '', class: 'ann-hero', draggable: 'false' });
      img.addEventListener('load', () => img.classList.add('in'));
      img.addEventListener('error', () => { img.remove(); head.classList.remove('pic'); usual(); });
      head.append(img);
    } else usual();
    head.append(
      el('div', { class: 'ann-tags' },
        el('span', { class: 'ann-badge' }, icon('megaphone'), a.label || t('ann_label')),
        a.level === 'important' ? el('span', { class: 'ann-badge important' }, t('ann_important')) : null),
      el('button', { class: 'ann-x', 'aria-label': t('close'), onclick: () => annClose() }),
    );
    head.querySelector('.ann-x').innerHTML = '<svg viewBox="0 0 10 10"><path d="M1 1l8 8M9 1L1 9"/></svg>';
    const meta = el('div', { class: 'ann-meta' },
      el('img', { src: 'img/snicolast.png', alt: 'snicolast', class: 'ann-by', draggable: 'false' }),
      el('span', { class: 'dim' }, [a.date ? dateLabel(a.date) : null, p ? p.name : null].filter(Boolean).join(' · ')));
    const links = (a.buttons || []).slice(0, 2).map((btn, n) =>
      el('button', { class: 'btn ' + (n === 0 ? 'primary' : ''), onclick: () => { openLink(btn.url); annClose(); } },
        el('span', {}, btn.label), icon('external')));
    const pager = all.length > 1 ? el('div', { class: 'ann-pager' },
      el('button', { class: 'btn ghost small', 'aria-label': t('ann_prev'), disabled: i === 0, onclick: () => { i--; draw(); } }, icon('chevl')),
      el('span', { class: 'dim small' }, t('ann_of', { i: i + 1, n: all.length })),
      el('button', { class: 'btn ghost small', 'aria-label': t('ann_next'), disabled: i === all.length - 1, onclick: () => { i++; draw(); } }, icon('chevr'))) : el('span');
    box.replaceChildren(el('div', { class: 'modal-box ann-box' + (a.level === 'important' ? ' important' : '') },
      head,
      el('div', { class: 'ann-main' }, meta, el('h2', {}, a.title), el('div', { class: 'ann-text' }, ...annBody(a.body || []))),
      el('div', { class: 'ann-foot' }, pager,
        el('div', { class: 'modal-actions' }, el('button', { class: 'btn ghost', onclick: () => annClose() }, t('close')), ...links.reverse()))));
    (box.querySelector('.btn.primary') || box.querySelector('.ann-foot .btn.ghost:last-child'))?.focus();
  };
  draw();
  document.body.append(box);
}

// What an update brings: every news entry newer than the version the user
// has, newest first, so skipping a few updates loses nothing. Shown when
// Update is pressed, before anything is downloaded, so the user reads it and
// chooses; and, for the launcher, after it updated itself without that (from
// an older launcher). The same window for a game and for the launcher.
let clClose = null;
const CL_MAX = 12;
function changelog({ head, title, from, to, entries, actions, all, ready, close }) {
  if (clClose) clClose();
  const box = el('div', { class: 'modal ann cl', role: 'dialog', 'aria-modal': 'true' });
  // A long list scrolls with the wheel, the bar, or the keyboard; a fade at
  // the bottom says there is more to read
  const keys = (e) => {
    const step = { ArrowDown: 60, ArrowUp: -60, PageDown: main.clientHeight - 60, PageUp: 60 - main.clientHeight, End: 1e6, Home: -1e6 }[e.key];
    if (step) { e.preventDefault(); main.scrollBy({ top: step, behavior: 'smooth' }); }
  };
  clClose = () => { clClose = null; document.removeEventListener('keydown', keys); box.remove(); };
  box.addEventListener('click', (e) => { if (e.target === box) clClose(); });
  const x = el('button', { class: 'ann-x', 'aria-label': t('close'), onclick: () => clClose() });
  x.innerHTML = '<svg viewBox="0 0 10 10"><path d="M1 1l8 8M9 1L1 9"/></svg>';
  const badge = ready
    ? el('span', { class: 'ann-badge up' }, icon('up'), t('cl_ready'))
    : el('span', { class: 'ann-badge good' }, icon('check'), t('cl_badge'));
  head.append(el('div', { class: 'ann-tags' }, badge), x);
  const count = entries.length === 1 ? t('cl_one') : t('cl_many', { n: entries.length });
  const meta = el('div', { class: 'cl-meta' },
    el('span', { class: 'cl-ver' }, from ? el('span', { class: 'cl-old' }, from) : null,
      from ? icon('chevr') : null, el('span', { class: 'cl-new' }, to)),
    el('span', { class: 'dim' }, count));
  const list = entries.slice(0, CL_MAX).map((e, n) => el('section', { class: 'cl-entry' + (n === 0 ? ' latest' : '') },
    el('h3', {}, el('span', { class: 'cl-num' }, e.label), el('span', { class: 'dim' }, dateLabel(e.title)),
      n === 0 ? el('span', { class: 'chip new' }, t('cl_latest')) : null),
    el('ul', { class: 'ann-list' }, ...e.lines.map((line) => el('li', {}, ...newsLine(line))))));
  const main = el('div', { class: 'ann-main' }, el('h2', {}, title), meta, el('div', { class: 'cl-list' }, ...list));
  const inner = el('div', { class: 'modal-box ann-box cl-box' });
  const more = () => inner.classList.toggle('more', main.scrollTop + main.clientHeight < main.scrollHeight - 4);
  main.addEventListener('scroll', more);
  inner.append(
    head,
    main,
    el('div', { class: 'cl-fade', 'aria-hidden': 'true' }),
    el('div', { class: 'ann-foot' },
      el('button', { class: 'btn ghost small', onclick: () => { clClose(); all(); } }, t('cl_all')),
      el('div', { class: 'modal-actions' }, el('button', { class: 'btn ghost', onclick: () => clClose() }, close || t('close')), ...(actions || []))));
  box.append(inner);
  document.body.append(box);
  document.addEventListener('keydown', keys);
  more();
  // Pictures that load later change nothing below them, but the fonts can
  requestAnimationFrame(more);
  (box.querySelector('.btn.primary') || box.querySelector('.modal-actions .btn'))?.focus();
}

// ------------------------------------------------------------ updates, in the title bar
// One button beside Feedback while something can be updated: the games with
// an update waiting, and the launcher itself. With one, it opens what that
// one brings; with more, a list of them, and each opens the same window.
// "Update all" updates the games one after another, and then the launcher
let updQueue = [];        // ids of the games still to update after this one
let updAll = null;        // while Update all runs: { skipped: names of the games passed over, launcher: it goes last }
let updPop = null;
const freshGames = () => listed().filter(hasUpdate);
function renderUpdates() {
  const games = freshGames();
  const n = games.length + (selfUpdate ? 1 : 0);
  const b = $('tb-updates');
  b.hidden = !n;
  if (!n) { closeUpdates(); return; }
  const installing = selfUpdate && selfUpdate.installing;
  $('tb-upd-label').textContent = installing || updAll ? t('upd_busy') : t(n === 1 ? 'upd_one' : 'upd_label');
  $('tb-upd-n').textContent = String(n);
  b.disabled = !!installing;
  b.setAttribute('aria-expanded', String(!!updPop));
  if (updPop) fillUpdates();
}
function closeUpdates() {
  if (!updPop) return;
  updPop.remove();
  updPop = null;
  $('tb-updates').setAttribute('aria-expanded', 'false');
}
function openUpdates() {
  if (updPop) { closeUpdates(); return; }
  const games = freshGames();
  if (games.length + (selfUpdate ? 1 : 0) === 1) { if (games.length) askUpdate(games[0]); else askLauncherUpdate(); return; }
  updPop = el('div', { class: 'upd-pop', role: 'menu', 'aria-label': t('upd_title') });
  document.body.append(updPop);
  fillUpdates();
  $('tb-updates').setAttribute('aria-expanded', 'true');
}
function fillUpdates() {
  const games = freshGames();
  const busy = !!snap.busy;
  const row = (art, name, sub, from, to, go, cls = '') => el('button', { class: 'upd-row ' + cls, role: 'menuitem', onclick: () => { closeUpdates(); go(); } },
    art, el('span', { class: 'nm' }, el('b', {}, name), sub ? el('small', {}, sub) : null),
    to ? el('span', { class: 'vv' }, from ? `${from} → ${to}` : to) : null, el('span', { class: 'chev' }, icon('chevr')));
  const items = games.map((p) => {
    const from = Math.max(0, ...p.news.map((e) => e.number));
    const to = p.new_entries.length ? p.new_entries[0].number : 0;
    return row(iconClear(p) ? el('span', { class: 'side-art side-icon clear' }, iconPicture(p)) : el('span', { class: 'side-art side-icon', style: `background-image:${gradient(p)}` }, iconPicture(p)),
      p.name, to ? p.new_entries[0].lines[0] || '' : t('upd_finish'), from && to ? 'v' + from : '', to ? 'v' + to : '', () => askUpdate(p),
      snap.busy === p.id ? 'busy' : '');
  });
  if (selfUpdate) {
    if (items.length) items.push(el('div', { class: 'upd-sep' }));
    items.push(row(el('span', { class: 'mark' }), 'NicoLauncher ' + selfUpdate.version, t('upd_launcher'), 'v' + snap.version, 'v' + selfUpdate.version, () => askLauncherUpdate(), 'launcher'));
  }
  updPop.replaceChildren(
    el('div', { class: 'upd-head' }, el('span', {}, t('upd_title')),
      games.length + (selfUpdate ? 1 : 0) > 1 ? el('button', { class: 'link-btn', disabled: busy || !!updAll || !!(selfUpdate && selfUpdate.installing), onclick: () => { closeUpdates(); updateAll(); } }, t('upd_all')) : null),
    ...items);
  // Under the button, its right edge on the button's; in the window's pixels
  // turned into the page's own (the page is zoomed on big screens)
  const r = $('tb-updates').getBoundingClientRect();
  const m = updPop.getBoundingClientRect();
  const z = m.width / updPop.offsetWidth || 1;
  const left = Math.max(8, Math.min(r.right + 24 - m.width, window.innerWidth - m.width - 8));
  updPop.style.left = left / z + 'px';
  updPop.style.top = (r.bottom + 10) / z + 'px';
  updPop.style.setProperty('--arrow', (r.left + r.width / 2 - left) / z + 'px');
}
document.addEventListener('pointerdown', (e) => { if (updPop && !updPop.contains(e.target) && !$('tb-updates').contains(e.target)) closeUpdates(); });
document.addEventListener('keydown', (e) => { if (e.key === 'Escape' && updPop) { e.preventDefault(); closeUpdates(); } });

// Every game with an update, one after another (a task runs one at a time).
// A game that is open, or that does not start (the engine says no), is
// passed over and named at the end: the others still update. Cancel stops
// the rest. A failed one stops them too, so its log and what to do about it
// stay on screen, and says how many are left for Update all to go on with.
// The launcher goes last: installing it closes this window and starts the
// new version, which would cut the queue short. It only goes once every game
// is done: with one passed over or failed, it waits in Updates, so the word
// about that one stays on screen. Its news were not read before, so the new
// version shows them when it starts
function updateAll() {
  if (updAll || snap.busy || (selfUpdate && selfUpdate.installing)) return;
  updQueue = freshGames().map((p) => p.id);
  const launcher = !!selfUpdate;
  if (!updQueue.length && !launcher) return;
  updAll = { skipped: [], launcher };
  nextInQueue(null);
}
// After each game (finished: its task; null at the start)
async function nextInQueue(finished) {
  if (!updAll) return;
  if (finished && !finished.ok) {
    const left = updQueue.filter((id) => snap.projects.some((p) => p.id === id && hasUpdate(p))).length + (updAll.launcher && selfUpdate ? 1 : 0);
    updQueue = [];
    updAll = null;
    render();
    if (left && !finished.cancelled) toast(t('upd_all_stopped', { name: finished.name, n: left }));
    return;
  }
  while (updQueue.length) {
    // Taken off the queue once (inside find, it would take one per game looked at)
    const id = updQueue.shift();
    const p = snap.projects.find((x) => x.id === id);
    if (!p || !hasUpdate(p)) continue;
    if (!p.running && (await startTask(p, 'update'))) { render(); return; }
    updAll.skipped.push(p.name);
  }
  const { skipped, launcher } = updAll;
  updAll = null;
  render();
  if (skipped.length) toast(t('upd_all_skipped', { names: skipped.join(', ') }) + (launcher && selfUpdate ? ' ' + t('upd_all_launcher_waits') : ''));
  else if (launcher && selfUpdate && !selfUpdate.installing) installLauncher(false);
}

// Update pressed on a game: first what GitHub has that the installed copy
// does not, and the user chooses. Without news to show (none newer, GitHub
// not reached, or only an unfinished update to finish) Update rebuilds right
// away, as before.
function askUpdate(p) {
  if (snap.busy || updAll || p.running) {
    if (p.running) toast(t('playing_hint', { name: p.name }));
    return;
  }
  if (!p.can_update || !p.new_entries.length) { startTask(p, 'update'); return; }
  const entries = p.new_entries;
  const from = Math.max(0, ...p.news.map((e) => e.number));
  const head = el('div', { class: 'ann-head game' });
  head.style.backgroundImage = gradient(p);
  if (p.hero) head.append(picture(p.hero, 'ann-hero'));
  head.append(gameMark(p, 'ann-logo', 'ann-title'));
  const v = (n) => t('version_short', { n });
  changelog({
    head, title: t('cl_title', { name: p.name }), ready: true, close: t('cl_later'),
    from: from ? v(from) : null, to: v(entries[0].number),
    entries: entries.map((e) => ({ ...e, label: v(e.number) })),
    actions: [el('button', { class: 'btn primary', disabled: !!snap.busy, onclick: () => { clClose(); startTask(p, 'update'); } }, icon('up'), el('span', {}, t('cl_go')))],
    all: () => openProject(p.id, 'news'),
  });
}

// The launcher's own Update: what the new version brings (its news entries
// that start "Launcher X.Y.Z:"), and the user chooses. Without them (the news
// not loaded) it updates right away, and shows them after the restart.
function askLauncherUpdate() {
  const up = selfUpdate;
  if (!up.changes || !up.changes.length) { installLauncher(false); return; }
  const head = el('div', { class: 'ann-head cl-launcher' },
    el('img', { src: 'img/logo.png', alt: 'nico launcher', class: 'cl-mark', draggable: 'false' }));
  const v = (n) => t('version_short', { n });
  changelog({
    head, title: t('cl_title_launcher'), ready: true, close: t('cl_later'),
    from: v(snap.version), to: v(up.version),
    entries: up.changes.map((e) => ({ ...e, label: v(e.version) })),
    actions: [el('button', { class: 'btn primary', disabled: !!snap.busy, onclick: () => { clClose(); installLauncher(true); } }, icon('up'), el('span', {}, t('cl_go')))],
    all: () => showNews(),
  });
}

async function installLauncher(read) {
  selfUpdate.installing = true;
  render();
  // Read already: not shown again when the new version starts
  if (read) await call('mark_launcher_seen', { version: selfUpdate.version });
  // On success the launcher is replaced and started again: nothing comes back
  try { await invoke('install_launcher_update'); } catch (e) {
    toast(String(e));
    if (read) await call('mark_launcher_seen');
  }
  selfUpdate.installing = false;
  render();
}

// The launcher updated itself: on the first start of the new version, what
// it brought (its news entries that start "Launcher 0.3.6:"), once. It waits
// for the news from GitHub: the copy kept from the last start, shown at once
// on Home, may not have this version's yet. With nothing to show once they
// are in, it is marked seen quietly.
let launcherShown = false;
function noticeLauncherUpdate() {
  const up = snap.launcher_update;
  if (!up || launcherShown || !snap.launcher_news_fresh || !snap.license_accepted || clClose || annClose || closeAsk || licenseBox) return;
  if (!up.changes.length) { if ((snap.launcher_news || []).length) { launcherShown = true; update('mark_launcher_seen'); } return; }
  launcherShown = true;
  const head = el('div', { class: 'ann-head cl-launcher' },
    el('img', { src: 'img/logo.png', alt: 'nico launcher', class: 'cl-mark', draggable: 'false' }));
  const v = (n) => t('version_short', { n });
  changelog({
    head, title: t('cl_title_launcher'),
    from: up.from ? v(up.from) : null, to: v(snap.version),
    entries: up.changes.map((e) => ({ ...e, label: v(e.version) })),
    all: () => showNews(),
  });
  update('mark_launcher_seen');
}

function render() {
  if (!snap) return;
  lang = STR[snap.language] ? snap.language : lang;
  document.documentElement.lang = lang;
  for (const n of document.querySelectorAll('[data-i18n]')) n.textContent = t(n.dataset.i18n);
  $('nav-refresh').title = t('refresh');
  document.querySelector('.nav[data-view=settings]').title = t('nav_settings');
  // A game's page belongs to the Library, wherever it was opened from (Back
  // still returns there)
  for (const n of document.querySelectorAll('.nav, .tb-btn')) n.classList.toggle('on', n.dataset.view === (view === 'project' ? 'library' : view));
  for (const v of ['home', 'about', 'library', 'roadmap', 'project', 'settings', 'credits', 'feedback']) $('view-' + v).hidden = v !== view;
  if (snap.linux_preview) document.querySelector('.titlebar-name').textContent = t('linux_preview') + ' · v' + snap.version;
  $('version').textContent = 'v' + snap.version + (snap.portable ? ' · ' + t('portable') : '');
  $('version').title = snap.portable || '';
  $('side-coffee').title = t('support_text');
  $('tb-discord').title = t('discord_join');
  renderUpdates();
  noticeAchievements();
  renderAnnounce();
  noticeLauncherUpdate();
  noticeFollow();
  renderSeason();
  renderSide();
  renderHome();
  if (view === 'about') renderAbout();
  if (view === 'roadmap') renderRoadmap();
  renderLibrary();
  if (view === 'project') renderProject();
  renderSettings();
  renderCredits();
  renderFeedback();
  renderDock();
  noticeReplies();
}

// Changing page: what the new page holds arrives one piece after another
let entering = null;
let previousView = 'home';
function show(v) {
  if (['credits', 'feedback'].includes(v) && !['credits', 'feedback'].includes(view)) previousView = view;
  const go = () => {
    if (v === 'feedback' && view !== v && repliesUnseen().length) inboxOpen = true;
    view = v;
    if (!['project', 'credits', 'feedback'].includes(v)) shownProject = null;
    closeManageMenu();
    render();
    const page = $('view-' + view);
    page.classList.add('entering');
    clearTimeout(entering);
    entering = setTimeout(() => { for (const n of document.querySelectorAll('.view.entering')) n.classList.remove('entering'); }, 900);
  };
  go();
}
// Back from a game's page returns to where it was opened from: Home,
// the Library or the Roadmap. `tab`: the tab to open it on
let cameFrom = 'library';
let openTab = null;
function openProject(id, tab) {
  if (view !== 'project') {
    cameFrom = ['credits', 'feedback'].includes(view) && previousView === 'project' ? 'library' : view;
  }
  current = id;
  openTab = tab || null;
  projectTab = tab || 'overview';
  show('project');
}
function goBack() { show(cameFrom); }
// The news on Home
function showNews() {
  homeDays = HOME_DAYS;
  show('home');
  $('feed-scroll').scrollTop = 0;
}

for (const n of document.querySelectorAll('[data-icon]')) n.innerHTML = `<svg viewBox="0 0 24 24">${ICONS[n.dataset.icon]}</svg>`;
for (const n of document.querySelectorAll('.nav[data-view], .tb-btn[data-view]')) n.addEventListener('click', () => show(n.dataset.view));
for (const n of document.querySelectorAll('[data-url]')) n.addEventListener('click', () => openLink(n.dataset.url));
for (const n of document.querySelectorAll('[data-discord]')) n.addEventListener('click', askDiscord);
$('back').addEventListener('click', goBack);
$('first-run-pick').addEventListener('click', pickInstallRoot);
$('s-pick').addEventListener('click', pickInstallRoot);

// A newer launcher, when its releases have one. Asked once at start; a failed
// check (no connection) is not worth a message.
let selfUpdate = null;
$('tb-updates').addEventListener('click', (e) => { e.stopPropagation(); openUpdates(); });
$('announce').addEventListener('click', () => openAnnouncements());
$('nav-refresh').addEventListener('click', () => refresh());
$('home-more').addEventListener('click', () => {
  const next = homeDays;
  homeDays += HOME_DAYS_MORE;
  renderNews();
  const target = $('home-feed').children[next];
  if (target) {
    target.focus({ preventScroll: true });
    target.scrollIntoView({ block: 'start' });
  }
});
$('home-reset').onclick = () => {
  homeDays = HOME_DAYS;
  renderNews();
  $('feed-scroll').scrollTop = 0;
};
$('all-games').onclick = () => { librarySystem = null; show('library'); };
$('engine-story').onclick = () => { showGoal = false; show('about'); };
$('map-goal').onclick = () => { showGoal = true; renderEngineMap(); };
$('map-now').onclick = () => { showGoal = false; renderEngineMap(); };
$('editor-zoom').onclick = () => openImage($('editor-zoom').querySelector('img').src);
$('ab-contact').onclick = () => {
  if (snap.feedback_inbox === false) { toast(t('fb_unavailable')); return; }
  show('feedback');
  selectTopic('talk');
};
// Text kept out of a page so it fits the window, shown in a window over it
// (what goes with a feedback message, the license and project rules). The
// text goes back to its place when the window closes
function infoWindow(bodyId, cls) {
  const body = $(bodyId), place = body.previousSibling;
  const close = () => { closeAsk = null; body.hidden = true; place.after(body); box.remove(); };
  const box = el('div', { class: 'modal info-modal ' + cls, role: 'dialog', 'aria-modal': 'true', onclick: (e) => { if (e.target === box) close(); } },
    el('div', { class: 'modal-box' }, body,
      el('div', { class: 'modal-actions' }, el('button', { class: 'btn primary', onclick: close }, t('close')))));
  body.hidden = false;
  closeAsk = close;
  document.body.append(box);
  box.querySelector('.modal-actions .btn.primary').focus();
}
$('fb-info').onclick = () => infoWindow('fb-info-body', 'fb-info-modal');
$('c-rules').onclick = () => infoWindow('c-rules-body', 'rules-modal');
$('write-tab').onclick = () => { inboxOpen = false; renderFeedback(); };
$('sent-tab').onclick = () => { inboxOpen = true; renderFeedback(); };
for (const panel of ['credits', 'feedback']) {
  const back = el('button', { class: 'plain panel-back', onclick: () => show(previousView) }, icon('back'),
    el('span', { 'data-i18n': 'return_page' }));
  $('view-' + panel).prepend(back);
}
for (let i = 1; i <= 74; i++) {
  document.querySelector('.sky').append(el('i', {
    style: '--xx:' + (i * 61.8 % 100) + '%;--yy:' + (i * i * 2.77 % 67) + '%;--int:' + (i % 7 + 2) / 10,
  }));
}
$('side-search').addEventListener('keydown', (e) => {
  if (e.key === 'Enter') $('side-games').querySelector('.hits .side-game')?.click();
  if (e.key === 'Escape') {
    e.stopPropagation();
    e.preventDefault();
    sideQuery = $('side-search').value = '';
    renderSide();
    $('side-search').blur();
  }
});
$('ab-license').addEventListener('click', () => showLicense(false));
// The launcher draws its own title bar: these are its three buttons. Dragging
// and the double click to maximize come from data-tauri-drag-region.
const win = T.window && T.window.getCurrentWindow ? T.window.getCurrentWindow() : null;
if (win) {
  $('win-min').addEventListener('click', () => win.minimize());
  $('win-max').addEventListener('click', () => win.toggleMaximize());
  $('win-close').addEventListener('click', () => win.close());
  const shape = async () => {
    const full = await win.isMaximized();
    $('win-max-icon').setAttribute('d', full ? 'M.5 2.5h7v7h-7zM2.500 2.500v-2h7v7h-2' : 'M.5.5h9v9h-9z');
    document.body.classList.toggle('maximized', full);
  };
  win.onResized(shape);
  shape();
} else document.querySelector('.titlebar').hidden = true;

$('c-license').addEventListener('click', () => { if (closeAsk) closeAsk(); showLicense(false); });
for (const b of $('s-lang').children) b.addEventListener('click', () => { lang = b.dataset.lang; update('set_language', { language: lang }); });
for (const b of $('s-season').children) b.addEventListener('click', () => update('set_season', { on: b.dataset.on === '1' }));
$('dock-toggle').addEventListener('click', () => { logOpen = !logOpen; renderDock(); const l = $('dock-log'); l.scrollTop = l.scrollHeight; });
$('dock-cancel').addEventListener('click', () => { if (task) task.cancelled = true; call('cancel_task'); });
$('dock-close').addEventListener('click', () => { task = null; clearInterval(timer); renderDock(); });
$('dock-copy').addEventListener('click', async () => {
  await navigator.clipboard.writeText($('dock-log').textContent);
  const b = $('dock-copy');
  b.textContent = t('copied');
  setTimeout(() => { b.textContent = t('copy_log'); }, 1200);
});
$('dock-report').addEventListener('click', () => feedback('bug', task.project, true));
$('fb-open-list').addEventListener('click', () => openLink(reportedUrl()));
$('lightbox').addEventListener('click', () => { $('lightbox').hidden = true; });
$('lightbox-prev').addEventListener('click', (e) => { e.stopPropagation(); stepImage(-1); });
$('lightbox-next').addEventListener('click', (e) => { e.stopPropagation(); stepImage(1); });
document.addEventListener('keydown', (e) => {
  if (!$('lightbox').hidden && imageList.length > 1 && ['ArrowLeft', 'ArrowRight'].includes(e.key)) {
    stepImage(e.key === 'ArrowLeft' ? -1 : 1);
    e.preventDefault();
    return;
  }
  if (e.key === 'Escape') {
    if (e.defaultPrevented) return;
    if (discordBox) closeAsk();
    else if (licenseBox) { if (!licenseBox.dataset.must) { licenseBox.remove(); licenseBox = null; } }
    else if (closeAsk) closeAsk();
    else if (clClose) clClose();
    else if (annClose) annClose();
    else if (videoClose) videoClose();
    else if (machineClose) machineClose();
    else if (!$('lightbox').hidden) $('lightbox').hidden = true;
    else if (view === 'project') goBack();
    else if (['credits', 'feedback'].includes(view)) show(previousView);
  }
  if (e.ctrlKey && e.key.toLowerCase() === 'k' && !document.querySelector('.modal:not([hidden])')) { e.preventDefault(); $('side-search').focus(); }
});
// No browser context menu or image dragging: it is an app, not a page
document.addEventListener('contextmenu', (e) => { if (!e.target.closest('pre, code, dd, .toast, input, textarea')) e.preventDefault(); });

// Project list, news and launcher updates from GitHub. Left open, the
// launcher asks again every so often, so new versions and news show up
// without pressing Refresh; never while something is installing or building.
const AUTO_REFRESH_MS = 20 * 60 * 1000;
let lastRefresh = 0;
let refreshing = false;
const working = () => (task && !task.done) || (snap && snap.busy);

async function refresh() {
  if (refreshing) return;
  refreshing = true;
  $('nav-refresh').classList.add('busy');
  try {
    await update('refresh');
    lastRefresh = Date.now();
  } finally { refreshing = false; $('nav-refresh').classList.remove('busy'); }
  collectReplies();
  if (selfUpdate && selfUpdate.installing) return;
  try { selfUpdate = await invoke('check_launcher_update'); render(); } catch (e) { /* offline, or no release yet */ }
}

// Coming back to the window asks sooner: after pushing an update on GitHub,
// say, its news show up as soon as the launcher is looked at again
const FOCUS_REFRESH_MS = 2 * 60 * 1000;
const refreshDue = (after = AUTO_REFRESH_MS) => snap && !working() && Date.now() - lastRefresh >= after;

// A game that is open shows as Playing. Started from the launcher or not
// (a shortcut, Explorer), it is seen whenever the launcher looks at the disk;
// while one is open the launcher asks every few seconds, cheaply, so Play
// comes back as soon as it closes.
let runningTimer = null;
async function watchRunning() {
  clearTimeout(runningTimer);
  if (!snap || !snap.projects.some((p) => p.running)) return;
  runningTimer = setTimeout(async () => {
    try {
      const now = await invoke('running');
      const was = snap.projects.filter((p) => p.running).map((p) => p.id);
      if (now.length !== was.length || now.some((id) => !was.includes(id))) await update('snapshot');
    } catch (e) { /* asked again next time */ }
    watchRunning();
  }, 4000);
}
setInterval(() => { if (refreshDue()) refresh(); }, 60 * 1000);

// The window stays open behind a game it started, and WebView2 keeps drawing
// it there: its animations stop while another window is in use (style.css)
const markIdle = () => document.documentElement.classList.toggle('idle', !document.hasFocus());
window.addEventListener('blur', markIdle);
window.addEventListener('focus', markIdle);
markIdle();

// Back in the launcher after doing something else (deleting or moving a
// folder in Explorer, say): look at the disk again, and at GitHub too if
// the last look is a couple of minutes old
window.addEventListener('focus', () => {
  if (refreshDue(FOCUS_REFRESH_MS)) refresh();
  else if (snap && !working()) update('snapshot');
});

T.event.listen('proton-exit', async ({ payload }) => {
  await update('snapshot');
  if (payload) toast(t('linux_failed') + ' ' + payload);
});

T.event.listen('task', async ({ payload }) => {
  if (!task || task.project !== payload.project || task.done) {
    // A task this window did not start itself (after a reload)
    const p = snap && snap.projects.find((x) => x.id === payload.project);
    newTask({ id: payload.project, name: p ? p.name : payload.project }, 'setup');
  }
  if (payload.kind === 'line') {
    appendLog(payload.text);
    renderDock();
  } else {
    task.done = true;
    task.ok = payload.ok;
    task.ended = Date.now();
    clearInterval(timer);
    if (payload.message) appendLog(payload.message);
    // For a problem report: which task, when, and what it wrote
    if (!payload.ok) lastFail = { project: payload.project, action: task.action, when: new Date().toLocaleTimeString(lang, { hour: '2-digit', minute: '2-digit' }), log: $('dock-log').textContent };
    task.dx = payload.ok ? null : payload.diagnosis || null;
    if (!payload.ok) logOpen = !task.dx;
    const finished = task;
    diskAt = 0;
    await update('snapshot');
    const l = $('dock-log'); l.scrollTop = l.scrollHeight;
    // An install this window started that now waits for the user's own file:
    // ask for it right away, and build once it is chosen
    const p = snap && snap.projects.find((x) => x.id === payload.project);
    if (payload.ok && finished.own && finished.action === 'setup' && p && p.state === 'needs_input') chooseInput(p, true, finished.fresh);
    // An update with news: they were read before it started, so only a word
    // that it is done
    // or the rebuild of an unfinished one is done
    else if (payload.ok && finished.own && finished.action === 'update' && p && (p.news.some((e) => e.number > finished.fromVersion) || finished.wasPending)) toast(t('updated_toast', { name: p.name }), true);
    // Cancelled while it was still downloading: the same clean way out
    // The game can be played for the first time: say so, and offer a shortcut
    else if (payload.ok && finished.own && !finished.wasReady && p && p.state === 'ready') {
      if (snap.linux_preview) toast(t(p.umu_available ? 'linux_built' : 'linux_missing'), p.umu_available);
      else celebrate(p);
    }
    else if (!snap.linux_preview && !payload.ok && finished.own && finished.fresh && finished.cancelled && p && p.state !== 'not_installed' && p.state !== 'ready') abandon(p);
    // "Update all": the next game
    if (finished.own && finished.action === 'update' && updAll) nextInQueue(finished);
  }
});

(async () => {
  // English is the base language; another one is the user's choice in Settings
  await update('snapshot');
  if (snap && !snap.license_accepted) await showLicense(true);
  // Windows and graphics card, for the feedback forms
  invoke('system_info').then((x) => { sysInfo = x; render(); }).catch(() => {});
  // Nothing can be done until there is a folder to install into: start where
  // that is asked for
  if (snap && !snap.install_root && view === 'home') show('library');
  if (snap && snap.config_error) toast(`${t('settings_damaged')} ${snap.config_error}`);
  // Project list and news from GitHub; the built-in list and the news kept
  // from the last start show meanwhile
  await refresh();
  const important = annUnseen().find((a) => a.level === 'important');
  if (important) openAnnouncements(important.id);
})();
