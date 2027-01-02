// No console window behind the launcher in release builds
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use hub_core::achievements::{self, Achievement};
use hub_core::announcements::{self, Announcement};
use hub_core::art::{self, Art};
use hub_core::build;
use hub_core::cache::{self, Cache};
use hub_core::cleanup;
use hub_core::config::{self, Config, Sort};
use hub_core::diagnose::{self, Diagnosis, Fix};
use hub_core::disk;
use hub_core::feedback;
use hub_core::kit::Kit;
use hub_core::news::{self, Entry};
use hub_core::portable::{self, Places};
use hub_core::project::{self, Script, State};
use hub_core::registry::{self, About, Hardware, Project, Registry};
use hub_core::runner::{self, Cancel};
use hub_core::source;
use hub_core::system::{self, SystemInfo};
use hub_core::update::{self, Outcome};
use hub_core::video::{self, Video};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Emitter, Manager, WebviewWindowBuilder};
#[cfg(not(target_os = "linux"))]
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::UpdaterExt;

mod window_shape;
#[cfg(target_os = "linux")]
use hub_core::linux;

struct Hub {
    /// Where the settings and the build kit are: AppData, or the launcher's
    /// own folder when it runs portable.
    places: Places,
    config: Mutex<Config>,
    /// Set when the settings file could not be read: shown, and nothing is
    /// saved over the file until the user has seen it.
    config_error: Mutex<Option<String>>,
    registry: Mutex<Registry>,
    remote_news: Mutex<HashMap<String, Vec<Entry>>>,
    launcher_news: Mutex<Vec<Entry>>,
    /// The launcher's news came from GitHub in this run, not from the copy
    /// kept from the last one.
    launcher_news_fresh: AtomicBool,
    latest_video: Mutex<Option<Video>>,
    announcements: Mutex<Vec<Announcement>>,
    task: Mutex<Option<Running>>,
}

/// The launcher's license, shown on first run and in Credits.
const LICENSE: &str = include_str!("../../LICENSE");
/// `productName` in tauri.conf.json: the self-updater names its folders in
/// %TEMP% after it.
const PRODUCT: &str = "NicoLauncher";
/// Raised when the terms change, so the agreement is shown again.
const LICENSE_VERSION: u32 = 2;

struct Running {
    project: String,
    cancel: Cancel,
}

#[derive(Serialize)]
struct Snapshot {
    #[cfg(target_os = "linux")]
    linux_preview: bool,
    version: &'static str,
    /// The launcher's folder, when it runs portable.
    portable: Option<PathBuf>,
    /// Where the build kit is: what an antivirus should leave alone.
    kit_dir: PathBuf,
    install_root: Option<PathBuf>,
    /// The install folder of the settings, when it is not on the disk.
    missing_root: Option<PathBuf>,
    language: Option<String>,
    /// False until the user accepts the current license agreement.
    license_accepted: bool,
    config_error: Option<String>,
    /// The project a task is running for, if any.
    busy: Option<String>,
    /// The launcher's own announcements, newest first (the home page).
    launcher_news: Vec<Entry>,
    /// False while `launcher_news` is still the copy kept from the last run.
    launcher_news_fresh: bool,
    /// The author's newest video on YouTube, when it could be read.
    latest_video: Option<Video>,
    /// The author's announcements this user should see, newest first.
    announcements: Vec<AnnouncementView>,
    /// After the launcher updated itself: what it brought since the version
    /// the user had, until they have seen it. None when there is nothing new
    /// to show; empty while the news are not loaded or say nothing of it.
    launcher_update: Option<LauncherNews>,
    /// How the library lists the projects: `projects` come in that order.
    sort: Sort,
    projects: Vec<ProjectView>,
    /// Projects on the way, shown greyed out after the others.
    coming_soon: Vec<TeaserView>,
    /// The boards and systems of the collection on Home, in order.
    hardware: Vec<Hardware>,
    /// Games the user follows on the roadmap, with the stage last seen.
    follow: BTreeMap<String, String>,
    /// The games pinned to the sidebar, in order; None until the user chose.
    pinned: Option<Vec<String>>,
    /// The parts of the sidebar the user folded.
    side_closed: Vec<String>,
    /// How large the window is drawn, in percent, and the sizes to pick from.
    ui_scale: u32,
    ui_scales: [u32; 5],
    /// The author's mailbox is known: ideas and messages can be sent.
    feedback_inbox: bool,
    /// Messages kept until the mailbox answers again.
    feedback_outbox: usize,
    /// What was sent from the Feedback page, newest first, with the author's
    /// answers.
    feedback_sent: Vec<feedback::Sent>,
}

#[derive(Serialize)]
struct TeaserView {
    id: String,
    name: String,
    tagline: String,
    description: String,
    tags: Vec<String>,
    when: Option<String>,
    /// Pictures in the Hub, as GitHub URLs.
    hero: Option<String>,
    logo: Option<String>,
    hub_icon: Option<String>,
    screens: Vec<String>,
    hardware: Option<String>,
    stage: String,
    note: Option<String>,
    progress: Option<u8>,
    updated: Option<String>,
    about: Option<About>,
}

#[derive(Serialize)]
struct LauncherNews {
    /// The version the user had, when the launcher recorded it.
    from: Option<String>,
    changes: Vec<news::Release>,
}

#[derive(Serialize)]
struct AnnouncementView {
    #[serde(flatten)]
    announcement: Announcement,
    /// Closed by the user already: it no longer makes the megaphone beat.
    seen: bool,
}

#[derive(Serialize)]
struct PlatformView {
    os: String,
    guide: Option<String>,
    soon: bool,
}

#[derive(Serialize)]
struct CreditView {
    github: String,
    role: String,
    os: Option<String>,
    url: String,
}

#[derive(Serialize)]
struct ProjectView {
    #[cfg(target_os = "linux")]
    linux_supported: bool,
    #[cfg(target_os = "linux")]
    umu_available: bool,
    id: String,
    /// The name the user gave it, or the registry's.
    name: String,
    /// The registry's name: what a rename falls back to, and what reports
    /// on GitHub call it.
    default_name: String,
    /// Its name shown as lettering instead of its logo, by the user's choice.
    text_title: bool,
    tagline: String,
    description: String,
    tags: Vec<String>,
    url: String,
    /// Pictures from the project's repository, as GitHub URLs.
    hero: Option<String>,
    logo: Option<String>,
    screens: Vec<String>,
    /// The user's own pictures, when they picked one and its file is there:
    /// shown instead of `hero`. The window loads them from the `art:` protocol.
    cover: Option<Art>,
    background: Option<Art>,
    /// The user's own logo, shown instead of `logo` (the registry's).
    logo_art: Option<Art>,
    /// The registry's icon (a URL), and the user's own, shown instead.
    hub_icon: Option<String>,
    icon: Option<Art>,
    input_label: Option<String>,
    /// Where it runs (Windows when the registry does not say), with each
    /// guide as a GitHub page.
    platforms: Vec<PlatformView>,
    /// Its contributors, for the Credits page.
    credits: Vec<CreditView>,
    dir: Option<PathBuf>,
    input: Option<PathBuf>,
    state: State,
    can_update: bool,
    /// The last update's new source is here but the game was not rebuilt
    /// from it (cancelled, or the build failed): Play starts the old version.
    rebuild_pending: bool,
    can_rebuild: bool,
    /// A git working copy: uninstalling only takes it off the launcher
    is_clone: bool,
    /// What the installed copy has, newest first.
    news: Vec<Entry>,
    /// Entries on GitHub that the installed copy does not have.
    new_entries: Vec<Entry>,
    /// The news as GitHub has them now (the home page); what the installed
    /// copy has when GitHub was not reached.
    latest_news: Vec<Entry>,
    /// What the installed copy has written of its achievements.
    achievements: Vec<Achievement>,
    /// Which version is installed.
    version: Option<project::Version>,
    /// Kept out of the library, the sidebar and Home by the user.
    hidden: bool,
    /// When it was last played (Unix seconds): started from the launcher, or
    /// its achievements written by the game, whichever is later.
    last_played: Option<u64>,
    /// This copy of the game is open right now.
    running: bool,
    hardware: Option<String>,
    /// Where it is on the roadmap: preview, playable or polished.
    stage: String,
    nico_engine: bool,
    engine: Option<registry::Engine>,
    about: Option<About>,
}

#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum TaskEvent {
    Line { project: String, text: String },
    /// `diagnosis`: what went wrong, when it is a problem the launcher knows.
    Done { project: String, ok: bool, message: String, diagnosis: Option<Diagnosis> },
}

fn snapshot_of(hub: &Hub) -> Snapshot {
    let mut config = hub.config.lock().unwrap().clone();
    // An install folder that is no longer on the disk (deleted, or on a drive
    // that is not plugged in) is shown as not chosen, and named, so the user
    // picks one again instead of finding every project "not installed"
    let missing_root = config.install_root().filter(|root| !root.is_dir());
    if missing_root.is_some() {
        config.install_root = None;
    }
    let registry = hub.registry.lock().unwrap().clone();
    let remote = hub.remote_news.lock().unwrap();
    let art_dir = config.art_dir();
    let own_art = |id: &str, kind| config.art(id, kind).filter(|a| art_dir.join(&a.file).is_file()).cloned();
    let mut projects: Vec<ProjectView> = registry
        .projects
        .iter()
        .map(|p| {
            let dir = config.project_dir(&p.id);
            let input = config.input(&p.id);
            #[cfg(target_os = "linux")]
            let state = linux::state(&p.id, dir.as_deref(), input.as_deref());
            #[cfg(not(target_os = "linux"))]
            let state = project::state(p, dir.as_deref(), input.as_deref());
            let installed = state != State::NotInstalled;
            #[cfg(target_os = "linux")]
            let can_update = state == State::Ready && dir.as_deref().is_some_and(|d| !d.join(".git").exists());
            #[cfg(not(target_os = "linux"))]
            let can_update = installed && (p.scripts.update.is_some() || p.update_state.is_some());
            let local = match (&dir, installed) {
                (Some(d), true) => project::local_news(p, d),
                _ => Vec::new(),
            };
            let new_entries = match (installed, remote.get(&p.id)) {
                (true, Some(r)) => news::newer_than(r, &local),
                _ => Vec::new(),
            };
            let version = match (&dir, installed) {
                (Some(d), true) => project::installed_version(p, d, &local),
                _ => None,
            };
            ProjectView {
                #[cfg(target_os = "linux")]
                linux_supported: linux::supported(&p.id),
                #[cfg(target_os = "linux")]
                umu_available: state == State::Ready && linux::proton::umu().is_some(),
                id: p.id.clone(),
                name: config.name(&p.id).unwrap_or(&p.name).to_string(),
                default_name: p.name.clone(),
                text_title: config.text_title(&p.id),
                tagline: p.tagline.clone(),
                description: p.description.clone(),
                tags: p.tags.clone(),
                url: p.url(),
                hero: p.art.hero.as_deref().map(|f| p.raw_url(f)),
                logo: p.logo_url(),
                screens: p.art.screens.iter().map(|f| p.raw_url(f)).collect(),
                cover: own_art(&p.id, art::Kind::Cover),
                background: own_art(&p.id, art::Kind::Background),
                logo_art: own_art(&p.id, art::Kind::Logo),
                hub_icon: p.icon_url(),
                icon: own_art(&p.id, art::Kind::Icon),
                input_label: p.input.as_ref().map(|i| i.label.clone()),
                platforms: if p.platforms.is_empty() {
                    vec![PlatformView { os: "windows".into(), guide: None, soon: false }]
                } else {
                    p.platforms.iter().map(|x| PlatformView { os: x.os.clone(), guide: x.guide.as_deref().map(|g| p.page_url(g)), soon: x.soon }).collect()
                },
                credits: p.credits.iter().map(|c| CreditView { github: c.github.clone(), role: c.role.clone(), os: c.os.clone(), url: c.profile_url() }).collect(),
                // Before it is installed, show the news from GitHub instead
                latest_news: remote.get(&p.id).cloned().unwrap_or_else(|| local.clone()),
                news: if installed { local } else { remote.get(&p.id).cloned().unwrap_or_default() },
                new_entries,
                version,
                achievements: match (&dir, installed) {
                    (Some(d), true) => achievements::read(d),
                    _ => Vec::new(),
                },
                // The launcher updates a project that keeps an update record itself,
                // with or without an update script of its own
                can_update,
                rebuild_pending: state == State::Ready && dir.as_deref().is_some_and(|d| update::rebuild_pending(p, d)),
                can_rebuild: state == State::Ready && if cfg!(target_os = "linux") { input.as_deref().is_some_and(Path::is_file) } else { p.scripts.build.is_some() },
                is_clone: dir.as_ref().is_some_and(|d| d.join(".git").exists()),
                hidden: config.hidden(&p.id),
                running: (state == State::Ready || (cfg!(target_os = "linux") && installed)) && dir.as_deref().is_some_and(|d| project::is_running(p, d)),
                last_played: match (&dir, installed) {
                    (Some(d), true) => config.last_played(&p.id).max(achievements::written(d)),
                    _ => config.last_played(&p.id),
                },
                hardware: p.hardware.clone(),
                stage: p.stage().to_string(),
                nico_engine: p.nico_engine,
                engine: p.engine.clone().filter(|_| p.nico_engine),
                about: p.about.clone().map(About::checked),
                dir,
                input,
                state,
            }
        })
        .collect();
    let order = config.arrange(&projects.iter().map(|p| (p.id.as_str(), p.name.as_str(), p.last_played)).collect::<Vec<_>>());
    let mut slots: Vec<Option<ProjectView>> = projects.drain(..).map(Some).collect();
    projects = order.into_iter().filter_map(|i| slots[i].take()).collect();
    let today = announcements::today();
    let installed = |id: &str| projects.iter().any(|p| p.id == id && p.state != State::NotInstalled);
    // Who has not accepted the license yet is starting with this version
    let (started_with, first_day) = if config.license_accepted.is_none() {
        (Some(env!("CARGO_PKG_VERSION")), Some(today.as_str()))
    } else {
        (config.first_version.as_deref(), config.first_day.as_deref())
    };
    let announcements = hub
        .announcements
        .lock()
        .unwrap()
        .iter()
        .filter(|a| announcements::shown(a, &today, installed) && announcements::news_to(a, started_with))
        .map(|a| AnnouncementView {
            seen: config.seen_announcements.contains(&a.id) || announcements::from_before(a, first_day),
            announcement: a.clone(),
        })
        .collect();
    // Each lock once: a second lock of the same mutex in this expression would
    // never be granted, and the window would wait for its snapshot forever
    let launcher_news = hub.launcher_news.lock().unwrap().clone();
    Snapshot {
        #[cfg(target_os = "linux")]
        linux_preview: true,
        version: env!("CARGO_PKG_VERSION"),
        portable: hub.places.portable.clone(),
        kit_dir: portable::kit_root(&hub.places, &config),
        install_root: config.install_root(),
        missing_root,
        language: config.language.clone(),
        license_accepted: config.license_accepted.is_some_and(|v| v >= LICENSE_VERSION),
        config_error: hub.config_error.lock().unwrap().clone(),
        busy: hub.task.lock().unwrap().as_ref().map(|t| t.project.clone()),
        launcher_update: launcher_update(&config, &launcher_news),
        launcher_news,
        launcher_news_fresh: hub.launcher_news_fresh.load(Ordering::Relaxed),
        latest_video: hub.latest_video.lock().unwrap().clone(),
        announcements,
        sort: config.sort,
        projects,
        coming_soon: registry
            .teasers()
            .map(|t| TeaserView {
                id: t.id.clone(),
                name: t.name.clone(),
                tagline: t.tagline.clone(),
                description: t.description.clone(),
                tags: t.tags.clone(),
                when: t.when.clone().filter(|w| !w.trim().is_empty()),
                hero: t.hero_url(),
                logo: t.logo_url(),
                hub_icon: t.icon_url(),
                screens: t.screen_urls(),
                hardware: t.hardware.clone(),
                stage: t.stage().to_string(),
                note: t.note.clone().filter(|n| !n.trim().is_empty()),
                progress: t.progress,
                updated: t.updated.clone(),
                about: t.about.clone().map(About::checked),
            })
            .collect(),
        hardware: registry.hardware.clone(),
        follow: config.follow.clone(),
        pinned: config.pinned.clone(),
        side_closed: config.side_closed.clone(),
        ui_scale: config.ui_scale(),
        ui_scales: config::UI_SCALES,
        feedback_inbox: registry.inbox().is_some(),
        feedback_outbox: feedback::waiting(&feedback::file_next_to(&hub.places.config)),
        feedback_sent: feedback::sent(&feedback::file_next_to(&hub.places.config)),
    }
}

/// The last launcher version that did not record which one the user had seen:
/// a user with no version recorded who accepted the license came from it or
/// from an older one (0.3.6 never got to record it).
const BEFORE_RECORD: &str = "0.3.5";

/// What a launcher update brought, while the user has not seen it.
fn launcher_update(config: &Config, news: &[Entry]) -> Option<LauncherNews> {
    let current = env!("CARGO_PKG_VERSION");
    match config.last_version.as_deref() {
        Some(v) if v == current => None,
        // Read before updating: the user chose to update to that version
        // after reading what it brings
        Some(v) if news::is_newer(v, current) => None,
        None if config.license_accepted.is_none() => None,
        from => {
            let from = from.unwrap_or(BEFORE_RECORD);
            Some(LauncherNews { from: Some(from.to_string()), changes: news::launcher_changes(news, Some(from), current) })
        }
    }
}

fn change_config(hub: &Hub, change: impl FnOnce(&mut Config)) -> Result<(), String> {
    if let Some(e) = hub.config_error.lock().unwrap().as_ref() {
        return Err(format!("{e} Fix or delete {} and start the launcher again.", hub.places.config.display()));
    }
    let mut config = hub.config.lock().unwrap();
    let mut next = config.clone();
    change(&mut next);
    next.save(&hub.places.config)?;
    *config = next;
    Ok(())
}

/// The project as the registry lists it, under the name the user gave it:
/// what its messages and its desktop shortcut call it.
fn find_project(hub: &Hub, id: &str) -> Result<Project, String> {
    let mut p = hub.registry.lock().unwrap().find(id).cloned().ok_or_else(|| format!("Unknown project: {id}"))?;
    if let Some(name) = hub.config.lock().unwrap().name(id) {
        p.name = name.to_string();
    }
    Ok(p)
}

/// A Contact message (or a reply to an answer), as the Feedback page's form
/// has it.
#[derive(Deserialize)]
struct FeedbackForm {
    kind: String,
    about: Option<String>,
    title: String,
    system: Option<String>,
    text: String,
    contact: Option<String>,
    details: Vec<(String, String)>,
    #[serde(default)]
    reply_to: Option<String>,
}

#[derive(Serialize)]
struct FeedbackReply {
    /// sent, queued, limited or error.
    status: &'static str,
    error: Option<String>,
    outbox: usize,
}

/// Sends a message to the author's mailbox, or keeps it for later when the
/// mailbox does not answer. Network, so off the main thread.
#[tauri::command(async)]
fn send_feedback(hub: tauri::State<Hub>, message: FeedbackForm) -> FeedbackReply {
    let inbox = hub.registry.lock().unwrap().inbox().map(str::to_string);
    let lang = hub.config.lock().unwrap().language.clone();
    let path = feedback::file_next_to(&hub.places.config);
    let reply = |status, error| FeedbackReply { status, error, outbox: feedback::waiting(&path) };
    let Some(inbox) = inbox else {
        return reply("error", Some("The mailbox is not available right now.".into()));
    };
    let m = feedback::Message {
        kind: message.kind,
        about: message.about,
        title: message.title,
        system: message.system,
        text: message.text,
        contact: message.contact,
        details: message.details,
        lang,
        written: 0,
        local_id: None,
        reply_to: message.reply_to,
    };
    match feedback::send(&inbox, &path, m) {
        Ok(feedback::Outcome::Sent) => reply("sent", None),
        Ok(feedback::Outcome::Queued) => reply("queued", None),
        Ok(feedback::Outcome::Limited) => reply("limited", None),
        Err(e) => reply("error", Some(e)),
    }
}

/// Asks the author's mailbox for answers to what this launcher sent. Its own
/// call, after the refresh: a mailbox that is slow or away never holds up
/// the rest. Nothing to tell when it fails: the answers wait for next time.
#[tauri::command(async)]
fn collect_replies(hub: tauri::State<Hub>) -> Snapshot {
    let inbox = hub.registry.lock().unwrap().inbox().map(str::to_string);
    if let Some(inbox) = inbox {
        let path = feedback::file_next_to(&hub.places.config);
        let _ = feedback::collect(&inbox, &path);
        // Answers read while the mailbox did not answer
        feedback::tell_read(&inbox, &path);
    }
    snapshot_of(&hub)
}

/// The user read an answer and closed it (launchers before 0.4.22 could add
/// an emoji; `reaction` stays for the file they kept). The mailbox
/// is told on its own thread: closing the window never waits for it.
#[tauri::command]
fn mark_reply_read(hub: tauri::State<Hub>, id: String, reaction: Option<String>) -> Snapshot {
    let path = feedback::file_next_to(&hub.places.config);
    feedback::mark_seen(&path, &id, reaction);
    if let Some(inbox) = hub.registry.lock().unwrap().inbox().map(str::to_string) {
        let path = path.clone();
        std::thread::spawn(move || feedback::tell_read(&inbox, &path));
    }
    snapshot_of(&hub)
}

#[tauri::command]
fn snapshot(hub: tauri::State<Hub>) -> Snapshot {
    snapshot_of(&hub)
}

/// Reads the project list and each project's news from GitHub. Slow (network),
/// so it runs off the main thread; what cannot be reached keeps its old value.
/// Everything is asked at once: one slow answer no longer holds up the
/// others, and the whole takes as long as the slowest one, not their sum.
#[tauri::command(async)]
fn refresh(hub: tauri::State<Hub>) -> Snapshot {
    let hub: &Hub = &hub;
    std::thread::scope(|s| {
        s.spawn(|| {
            if let Ok(entries) = news::fetch_launcher() {
                *hub.launcher_news.lock().unwrap() = entries;
                hub.launcher_news_fresh.store(true, Ordering::Relaxed);
            }
        });
        s.spawn(|| {
            if let Ok(Some(v)) = video::fetch_latest() {
                *hub.latest_video.lock().unwrap() = Some(v);
            }
        });
        s.spawn(|| {
            if let Ok(list) = announcements::fetch() {
                *hub.announcements.lock().unwrap() = list;
            }
        });
        // The projects' news are where the project list says
        if let Ok(reg) = Registry::fetch() {
            *hub.registry.lock().unwrap() = reg.with_local(&registry::local_file_next_to(&hub.places.config));
        }
        let projects = hub.registry.lock().unwrap().projects.clone();
        for p in projects {
            s.spawn(move || {
                if let Ok(entries) = news::fetch(&p) {
                    hub.remote_news.lock().unwrap().insert(p.id, entries);
                }
            });
        }
    });
    save_cache(hub);
    // Messages for the author that waited for his mailbox: on their own
    // thread, so a mailbox that does not answer never slows the refresh
    let path = feedback::file_next_to(&hub.places.config);
    if let Some(inbox) = hub.registry.lock().unwrap().inbox().map(str::to_string) {
        if feedback::waiting(&path) > 0 {
            std::thread::spawn(move || feedback::flush(&inbox, &path));
        }
    }
    snapshot_of(hub)
}

/// Keeps what was read for the next start, which shows it while it asks again.
fn save_cache(hub: &Hub) {
    let cache = Cache {
        launcher_news: hub.launcher_news.lock().unwrap().clone(),
        news: hub.remote_news.lock().unwrap().clone(),
        latest_video: hub.latest_video.lock().unwrap().clone(),
    };
    cache::save(&cache::file_next_to(&hub.places.config), &cache);
}

#[derive(Serialize)]
struct LauncherUpdate {
    version: String,
    notes: Option<String>,
    /// What it brings since the running version, from the launcher's news,
    /// shown before the user chooses to update. Empty while the news are not
    /// loaded or say nothing of it.
    changes: Vec<news::Release>,
}

/// The installer for an installed launcher; the portable zip, signed with the
/// same key, for a portable one (the installer would install a second copy in
/// AppData instead of updating this one).
fn updater(app: &AppHandle) -> Result<tauri_plugin_updater::Updater, String> {
    // The updater replaces the outer AppImage. Never update an unpacked
    // AppDir, a development binary or a system package as if it were one.
    #[cfg(target_os = "linux")]
    if app.env().appimage.is_none() {
        return Err("Launch NicoLauncher from its AppImage to update it.".into());
    }
    let builder = app.updater_builder();
    let builder = match app.state::<Hub>().places.portable {
        Some(_) => builder.target(portable::UPDATE_TARGET),
        None => builder,
    };
    builder.build().map_err(|e| e.to_string())
}

/// Asks the launcher's releases on GitHub whether there is a newer version.
/// Only the launcher itself: projects are never downloaded built.
#[tauri::command]
async fn check_launcher_update(app: AppHandle) -> Result<Option<LauncherUpdate>, String> {
    #[cfg(target_os = "linux")]
    if app.env().appimage.is_none() {
        return Ok(None);
    }
    let update = updater(&app)?.check().await.map_err(|e| e.to_string())?;
    let news = app.state::<Hub>().launcher_news.lock().unwrap().clone();
    let current = env!("CARGO_PKG_VERSION");
    Ok(update.map(|u| LauncherUpdate {
        changes: news::launcher_changes(&news, Some(current), &u.version),
        version: u.version.clone(),
        notes: u.body.clone(),
    }))
}

/// Downloads the new version, checks its signature against the key built into
/// this exe, installs it and starts it. Refused while a task is running.
#[tauri::command]
async fn install_launcher_update(app: AppHandle) -> Result<(), String> {
    if app.state::<Hub>().task.lock().unwrap().is_some() {
        return Err("A task is still running: wait for it to end first.".into());
    }
    let update = updater(&app)?.check().await.map_err(|e| e.to_string())?;
    let update = update.ok_or("This is already the latest version.")?;
    if app.state::<Hub>().places.portable.is_some() {
        // Checked against the signature before it comes back
        let zip = update.download(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
        let exe = portable::exe_from_zip(&zip)?;
        let current = std::env::current_exe().map_err(|e| e.to_string())?;
        portable::replace_exe(&current, &exe)?;
        // Started from the path it was read from: the running process now
        // sits at the .old name
        std::process::Command::new(&current).spawn().map_err(|e| format!("Could not start the new version: {e}"))?;
        app.exit(0);
        return Ok(());
    } else {
        update.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
    }
    app.restart()
}

#[tauri::command]
fn set_install_root(hub: tauri::State<Hub>, path: PathBuf) -> Result<Snapshot, String> {
    if !path.is_absolute() {
        return Err("Pick a full folder path.".into());
    }
    if let Some(problem) = config::folder_problem(&path) {
        return Err(problem);
    }
    #[cfg(target_os = "linux")]
    let path = linux::writable_root(&path)?;
    #[cfg(target_os = "linux")]
    if !running(hub.clone()).is_empty() {
        return Err("Close running games before changing folders.".into());
    }
    if hub.task.lock().unwrap().is_some() {
        return Err("A task is still running: wait for it to end first.".into());
    }
    #[cfg(not(target_os = "linux"))]
    let old_kit = kit_root(&hub);
    change_config(&hub, |c| c.install_root = Some(c.store(path)))?;
    // The build kit goes with the games
    #[cfg(not(target_os = "linux"))]
    move_kit(&hub, &old_kit, &kit_root(&hub));
    Ok(snapshot_of(&hub))
}

#[tauri::command]
fn set_language(hub: tauri::State<Hub>, language: String) -> Result<Snapshot, String> {
    change_config(&hub, |c| c.language = Some(language))?;
    Ok(snapshot_of(&hub))
}

/// The size everything is drawn at, in percent: it changes at once.
#[tauri::command]
fn set_ui_scale(hub: tauri::State<Hub>, window: tauri::WebviewWindow, scale: u32) -> Result<Snapshot, String> {
    change_config(&hub, |c| c.ui_scale = (scale != 100).then_some(scale))?;
    let scale = hub.config.lock().unwrap().ui_scale();
    window_shape::set_ui_scale(&window, scale);
    Ok(snapshot_of(&hub))
}

/// The user has seen these announcements (the window showed them): they stop
/// making the megaphone beat until there is one with a new id.
#[tauri::command]
fn mark_announcements_seen(hub: tauri::State<Hub>, ids: Vec<String>) -> Result<Snapshot, String> {
    change_config(&hub, |c| {
        for id in ids {
            if !c.seen_announcements.contains(&id) {
                c.seen_announcements.push(id);
            }
        }
    })?;
    Ok(snapshot_of(&hub))
}

/// The news of this launcher version have been seen (or there were none).
/// With `version`, a newer one: its news were read before updating to it, so
/// they are not shown again once it starts.
#[tauri::command]
fn mark_launcher_seen(hub: tauri::State<Hub>, version: Option<String>) -> Result<Snapshot, String> {
    let current = env!("CARGO_PKG_VERSION");
    let seen = version.filter(|v| news::is_newer(v, current)).unwrap_or_else(|| current.to_string());
    change_config(&hub, |c| c.last_version = Some(seen))?;
    Ok(snapshot_of(&hub))
}

#[tauri::command]
fn license_text() -> &'static str {
    LICENSE
}

#[tauri::command]
fn accept_license(hub: tauri::State<Hub>) -> Result<Snapshot, String> {
    change_config(&hub, |c| {
        // A new user has nothing to catch up on
        if c.license_accepted.is_none() {
            c.last_version = Some(env!("CARGO_PKG_VERSION").to_string());
            c.first_version = Some(env!("CARGO_PKG_VERSION").to_string());
            c.first_day = Some(announcements::today());
        }
        c.license_accepted = Some(LICENSE_VERSION);
    })?;
    Ok(snapshot_of(&hub))
}

/// Closes the launcher: the way out of the agreement for who does not accept it.
#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

/// The user's own file for a project: only its path is kept. Nothing is copied,
/// uploaded or downloaded.
#[tauri::command]
fn set_input(hub: tauri::State<Hub>, id: String, path: PathBuf) -> Result<Snapshot, String> {
    let _project = find_project(&hub, &id)?;
    #[cfg(target_os = "linux")]
    {
        let dir = hub.config.lock().unwrap().project_dir(&id).ok_or("Choose a games folder first.")?;
        if project::is_running(&_project, &dir) {
            return Err("Close the game before changing the selected file.".into());
        }
        linux::check_input(&id, &dir, &path)?;
    }
    if !path.is_file() {
        return Err(format!("{} is not a file.", path.display()));
    }
    change_config(&hub, |c| {
        let path = c.store(path);
        c.projects.entry(id).or_default().input = Some(path);
    })?;
    Ok(snapshot_of(&hub))
}

/// The user's own name for a project. Empty, or the registry's name, goes
/// back to the registry's. Only the launcher shows it: the project's folder
/// and files keep their names.
#[tauri::command]
fn set_project_name(hub: tauri::State<Hub>, id: String, name: String) -> Result<Snapshot, String> {
    let default = hub.registry.lock().unwrap().find(&id).map(|p| p.name.clone()).ok_or_else(|| format!("Unknown project: {id}"))?;
    let name = config::clean_name(&name, &default);
    change_config(&hub, |c| match name {
        Some(name) => c.projects.entry(id).or_default().name = Some(name),
        None => {
            if let Some(pc) = c.projects.get_mut(&id) {
                pc.name = None;
            }
        }
    })?;
    Ok(snapshot_of(&hub))
}

/// The project's name as lettering instead of its logo, or its logo again.
#[tauri::command]
fn set_project_text_title(hub: tauri::State<Hub>, id: String, on: bool) -> Result<Snapshot, String> {
    find_project(&hub, &id)?;
    change_config(&hub, |c| c.projects.entry(id).or_default().text_title = on)?;
    Ok(snapshot_of(&hub))
}

/// Hides a project from the library, the sidebar and Home, or shows it again.
#[tauri::command]
fn set_project_hidden(hub: tauri::State<Hub>, id: String, hidden: bool) -> Result<Snapshot, String> {
    find_project(&hub, &id)?;
    change_config(&hub, |c| c.projects.entry(id).or_default().hidden = hidden)?;
    Ok(snapshot_of(&hub))
}

/// Follows a game on the roadmap at the stage it is at now, or stops
/// following it (`follow` false). The stage is the registry's, not the page's.
#[tauri::command]
fn set_follow(hub: tauri::State<Hub>, id: String, follow: bool) -> Result<Snapshot, String> {
    let stage = hub.registry.lock().unwrap().stage_of(&id).map(str::to_string);
    change_config(&hub, |c| match stage.filter(|_| follow) {
        Some(s) => {
            c.follow.insert(id, s);
        }
        None => {
            c.follow.remove(&id);
        }
    })?;
    Ok(snapshot_of(&hub))
}

/// How the library lists the projects: "custom", "name" or "recent".
#[tauri::command]
fn set_library_sort(hub: tauri::State<Hub>, sort: String) -> Result<Snapshot, String> {
    let sort = Sort::parse(&sort).ok_or_else(|| format!("Unknown order: {sort}"))?;
    change_config(&hub, |c| c.sort = sort)?;
    Ok(snapshot_of(&hub))
}

/// The user's own order of the projects, by id, and that order in use.
#[tauri::command]
fn set_library_order(hub: tauri::State<Hub>, ids: Vec<String>) -> Result<Snapshot, String> {
    change_config(&hub, |c| {
        c.order = ids;
        c.sort = Sort::Custom;
    })?;
    Ok(snapshot_of(&hub))
}

/// The games pinned to the sidebar, by id, in the user's order.
#[tauri::command]
fn set_pinned(hub: tauri::State<Hub>, ids: Vec<String>) -> Result<Snapshot, String> {
    let mut seen = std::collections::HashSet::new();
    let ids = ids.into_iter().filter(|id| !id.is_empty() && seen.insert(id.clone())).collect();
    change_config(&hub, |c| c.pinned = Some(ids))?;
    Ok(snapshot_of(&hub))
}

/// The parts of the sidebar the user folded.
#[tauri::command]
fn set_side_closed(hub: tauri::State<Hub>, ids: Vec<String>) -> Result<Snapshot, String> {
    change_config(&hub, |c| c.side_closed = ids)?;
    Ok(snapshot_of(&hub))
}

/// Points a project at a folder the user already has it in.
#[tauri::command]
fn set_project_dir(hub: tauri::State<Hub>, id: String, path: PathBuf) -> Result<Snapshot, String> {
    let p = find_project(&hub, &id)?;
    if !project::is_installed(&p, &path) {
        return Err(format!("{} does not look like a folder of {}.", path.display(), p.name));
    }
    if let Some(problem) = config::folder_problem(&path) {
        return Err(problem);
    }
    change_config(&hub, |c| c.set_project_dir(&id, path))?;
    Ok(snapshot_of(&hub))
}

/// Where the user's pictures are kept: next to the settings.
fn art_dir(hub: &Hub) -> PathBuf {
    art::dir(hub.places.config.parent().unwrap_or(Path::new(".")))
}

/// A picture for a project's cover, background, logo or icon, copied into the
/// launcher's pictures folder: a file the user picked, or one of the project's
/// screenshots (from its folder when it is installed, from GitHub otherwise).
/// Returned as the settings would keep it, centred. Only made ready: the
/// settings change when the user saves. A big picture
/// takes a moment, so it runs off the main thread.
#[tauri::command(async)]
fn prepare_art(hub: tauri::State<Hub>, id: String, kind: art::Kind, path: Option<PathBuf>, screen: Option<usize>) -> Result<Art, String> {
    let p = find_project(&hub, &id)?;
    let dir = art_dir(&hub);
    let file = match (path, screen) {
        (Some(path), _) => art::from_file(&dir, &id, kind, &path),
        // Screenshots are not logos
        (None, Some(_)) if kind == art::Kind::Logo => Err("Choose a logo from your PC.".into()),
        (None, Some(i)) => {
            let rel = p.art.screens.get(i).ok_or("That screenshot is not in the list any more.")?;
            let installed = hub.config.lock().unwrap().project_dir(&id).map(|d| d.join(rel)).filter(|f| f.is_file());
            match installed {
                Some(local) => art::from_file(&dir, &id, kind, &local),
                None => art::from_url(&dir, &id, kind, &p.raw_url(rel)),
            }
        }
        (None, None) => Err("No picture was chosen.".into()),
    }?;
    // An icon with see-through parts is shown as it is
    let clear = kind == art::Kind::Icon && art::see_through(&dir, &file);
    Ok(Art { file, focus: [50, 50], clear })
}

/// Saves the user's pictures for a project; None puts the registry's back.
/// The pictures that were made ready and not saved, or that these replace,
/// are deleted. A new icon gets its .ico made, and the shortcut on the
/// desktop, if there is one, gets the new icon (or the game's own back).
#[tauri::command(async)]
fn set_project_art(hub: tauri::State<Hub>, id: String, cover: Option<Art>, background: Option<Art>, logo: Option<Art>, icon: Option<Art>) -> Result<Snapshot, String> {
    let p = find_project(&hub, &id)?;
    let dir = art_dir(&hub);
    for a in [&cover, &background, &logo, &icon].into_iter().flatten() {
        if !art::valid_name(&a.file) || !dir.join(&a.file).is_file() {
            return Err("That picture is not there any more. Choose it again.".into());
        }
    }
    // Whether it is see-through is the file's to say
    let icon = icon.map(|a| Art { clear: art::see_through(&dir, &a.file), ..a.clean() });
    let ico = icon.as_ref().map(|a| art::write_ico(&dir, a)).transpose()?;
    let icon_changed = hub.config.lock().unwrap().art(&id, art::Kind::Icon) != icon.as_ref();
    change_config(&hub, |c| {
        let pc = c.projects.entry(id.clone()).or_default();
        pc.cover = cover.map(Art::clean);
        pc.background = background.map(Art::clean);
        // A new logo is put up to be seen, not left behind the name
        if logo.is_some() && logo.as_ref().map(|a| &a.file) != pc.logo.as_ref().map(|a| &a.file) {
            pc.text_title = false;
        }
        pc.logo = logo.map(Art::clean);
        pc.icon = icon;
    })?;
    prune_art(&hub);
    // The icon is saved either way: a shortcut that cannot be changed now
    // (the desktop on a drive that is not there) is no reason to say it is not
    if icon_changed {
        let game = hub.config.lock().unwrap().project_dir(&id);
        if let Some(game) = game {
            let _ = project::refresh_shortcut(&p, &game, ico.as_deref());
        }
    }
    Ok(snapshot_of(&hub))
}

/// The user closed the pictures without saving: what was made ready goes.
#[tauri::command]
fn discard_art(hub: tauri::State<Hub>) {
    prune_art(&hub);
}

/// Deletes the pictures the settings do not name.
fn prune_art(hub: &Hub) {
    // Settings that could not be read say nothing of which pictures are in use
    if hub.config_error.lock().unwrap().is_some() {
        return;
    }
    let files = hub.config.lock().unwrap().art_files();
    art::prune(&art_dir(hub), &files.iter().map(String::as_str).collect::<Vec<_>>());
}

/// The `art:` protocol: the window asks for a picture of the pictures folder
/// by its name, and gets nothing for any other name.
fn art_response(dir: &Path, name: &str) -> tauri::http::Response<Vec<u8>> {
    let builder = tauri::http::Response::builder();
    match art::read(dir, name) {
        // A name is never given to another picture: the window may keep it
        Some(bytes) => builder.header("Content-Type", if name.ends_with(".png") { "image/png" } else if name.ends_with(".ico") { "image/x-icon" } else { "image/jpeg" }).header("Cache-Control", "max-age=31536000, immutable").body(bytes),
        None => builder.status(404).body(Vec::new()),
    }
    .expect("a response with fixed headers")
}

#[cfg(target_os = "linux")]
#[tauri::command]
fn launch(app: AppHandle, hub: tauri::State<Hub>, id: String) -> Result<(), String> {
    if !linux::supported(&id) { return Err("This game cannot run in the Linux beta.".into()); }
    let dir = hub.config.lock().unwrap().project_dir(&id).ok_or("Not installed.")?;
    let task = hub.task.lock().unwrap();
    if task.is_some() { return Err("Wait for the current task to finish.".into()); }
    let session = linux::proton::launch(&id, &dir)?;
    drop(task);
    let started = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    std::thread::spawn(move || {
        let result = session.wait();
        if result.is_ok() {
            let _ = change_config(&app.state::<Hub>(), |c| c.projects.entry(id).or_default().last_played = Some(started));
        }
        let _ = app.emit("proton-exit", result.err());
    });
    Ok(())
}

#[cfg(not(target_os = "linux"))]
#[tauri::command]
fn launch(hub: tauri::State<Hub>, id: String) -> Result<(), String> {
    let p = find_project(&hub, &id)?;
    let dir = hub.config.lock().unwrap().project_dir(&id).ok_or("Not installed.")?;
    project::launch(&p, &dir)?;
    // For "Recently played". The game is running: a settings file that cannot
    // be written now is no reason to say it did not start
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let _ = change_config(&hub, |c| c.projects.entry(id).or_default().last_played = Some(now));
    Ok(())
}

/// The games that are open right now: asked every few seconds while one
/// is, so Play comes back when it closes. Cheaper than a snapshot.
#[tauri::command]
fn running(hub: tauri::State<Hub>) -> Vec<String> {
    let projects = hub.registry.lock().unwrap().projects.clone();
    let config = hub.config.lock().unwrap().clone();
    projects
        .iter()
        .filter(|p| config.project_dir(&p.id).is_some_and(|d| project::is_running(p, &d)))
        .map(|p| p.id.clone())
        .collect()
}

/// How much room the games take and how much is free, for the game pages
/// and Settings.
#[derive(Serialize)]
struct DiskView {
    projects: Vec<ProjectDisk>,
    /// What the build kit's folder takes now.
    kit_used: u64,
    /// What of the kit a first install still has to unpack (0 once it is
    /// all there): shared by every game, downloaded once.
    kit_missing: u64,
    kit_drive: Option<String>,
    kit_free: Option<u64>,
}

#[derive(Serialize)]
struct ProjectDisk {
    id: String,
    /// What its folder takes now, when it is installed.
    used: Option<u64>,
    /// About what it will take once installed and built (`size_mb`).
    needs: Option<u64>,
    /// The drive its folder is or will be on, and what is free there. None
    /// before an install folder is chosen.
    drive: Option<String>,
    free: Option<u64>,
    /// The build kit is on the same drive: the space a first install needs
    /// there is the game's and the kit's together.
    with_kit: bool,
}

const MB: u64 = 1024 * 1024;

/// Measured when asked (a game's folder holds thousands of files), off the
/// window's thread.
#[tauri::command(async)]
fn disk_usage(hub: tauri::State<Hub>) -> DiskView {
    let projects = hub.registry.lock().unwrap().projects.clone();
    let config = hub.config.lock().unwrap().clone();
    let kit_root = portable::kit_root(&hub.places, &config);
    #[cfg(target_os = "linux")]
    let kit_missing = 0;
    #[cfg(not(target_os = "linux"))]
    let kit_missing = Kit::builtin().tools.iter().filter(|t| !t.is_installed(&kit_root)).map(|t| t.size_mb * MB).sum();
    DiskView {
        projects: projects
            .iter()
            .map(|p| {
                let dir = config.project_dir(&p.id);
                #[cfg(target_os = "linux")]
                let installed = dir.as_deref().is_some_and(|d| linux::prepared(&p.id, d));
                #[cfg(not(target_os = "linux"))]
                let installed = dir.as_deref().is_some_and(|d| project::is_installed(p, d));
                ProjectDisk {
                    id: p.id.clone(),
                    used: dir.as_deref().filter(|_| installed).map(disk::folder_size),
                    // The registry size includes the Windows build.
                    needs: if cfg!(target_os = "linux") { None } else { p.size_mb.map(|mb| mb * MB) },
                    drive: dir.as_deref().and_then(disk::drive_of),
                    free: dir.as_deref().and_then(disk::free_space),
                    with_kit: dir.as_deref().is_some_and(|d| disk::same_drive(d, &kit_root)),
                }
            })
            .collect(),
        kit_used: disk::folder_size(&kit_root),
        kit_missing,
        kit_drive: disk::drive_of(&kit_root),
        kit_free: disk::free_space(&kit_root),
    }
}

#[cfg(target_os = "linux")]
#[tauri::command]
fn desktop_shortcut(app: AppHandle, hub: tauri::State<Hub>, id: String) -> Result<(), String> {
    if !linux::supported(&id) { return Err("Game unavailable in the Linux beta.".into()); }
    let dir = hub.config.lock().unwrap().project_dir(&id).ok_or("Choose a games folder first.")?;
    linux::shortcut(&id, &dir, &app.path().desktop_dir().map_err(|e| e.to_string())?)
}

/// A shortcut to the built game on the desktop.
#[cfg(not(target_os = "linux"))]
#[tauri::command]
fn desktop_shortcut(hub: tauri::State<Hub>, id: String) -> Result<(), String> {
    let p = find_project(&hub, &id)?;
    let (dir, icon) = {
        let config = hub.config.lock().unwrap();
        (config.project_dir(&id).ok_or("Not installed.")?, config.art(&id, art::Kind::Icon).cloned())
    };
    // The user's icon, its .ico made again if it is gone
    let art_dir = art_dir(&hub);
    let ico = icon.and_then(|a| Some(art_dir.join(art::ico_name(&a))).filter(|f| f.is_file()).or_else(|| art::write_ico(&art_dir, &a).ok()));
    project::desktop_shortcut(&p, &dir, ico.as_deref())
}

/// Windows version and graphics card, for the Feedback page's reports
#[tauri::command(async)]
fn system_info() -> SystemInfo {
    system::info()
}

#[tauri::command(async)]
fn open_folder(hub: tauri::State<Hub>, id: String) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    if !linux::supported(&id) { return Err("Game unavailable in the Linux beta.".into()); }
    let dir = hub.config.lock().unwrap().project_dir(&id).ok_or("Not installed.")?;
    #[cfg(target_os = "linux")]
    if !linux::prepared(&id, &dir) { return Err("The game source folder is not available.".into()); }
    if !dir.is_dir() {
        return Err("Not installed.".into());
    }
    #[cfg(target_os = "linux")]
    return linux::host::open(&dir);
    #[cfg(not(target_os = "linux"))]
    {
        let opener = if cfg!(windows) { "explorer" } else { "open" };
        std::process::Command::new(opener).arg(&dir).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
}

/// Opens a web page in the user's browser. The opener plugin would do on
/// Windows, but on Linux it passes the AppImage's libraries on to the browser
#[tauri::command(async)]
fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err("Only https links can be opened.".into());
    }
    web_page(&app, &url)
}

fn web_page(app: &AppHandle, url: &str) -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        let _ = app;
        linux::host::open(url)
    }
    #[cfg(not(target_os = "linux"))]
    app.opener().open_url(url, None::<&str>).map_err(|e| e.to_string())
}

/// Deletes a project's folder (see `project::uninstall`) and forgets a folder
/// of the user's own that it pointed at. The path of the user's file is kept
/// for a later install, unless the file went with the folder.
#[tauri::command(async)]
fn uninstall(hub: tauri::State<Hub>, id: String) -> Result<Snapshot, String> {
    let p = find_project(&hub, &id)?;
    if hub.task.lock().unwrap().is_some() {
        return Err("A task is still running: wait for it to end first.".into());
    }
    let dir = hub.config.lock().unwrap().project_dir(&id).ok_or("Not installed.")?;
    if project::is_running(&p, &dir) {
        return Err(format!("{} is running: close it first.", p.name));
    }
    let result = project::uninstall(&p, &dir);
    // Also after a failure halfway: what is left is shown as it is
    if !(result.is_err() && dir.is_dir()) {
        change_config(&hub, |c| {
            let file_gone = !c.input(&id).is_some_and(|file| file.is_file());
            if let Some(pc) = c.projects.get_mut(&id) {
                pc.dir = None;
                if file_gone {
                    pc.input = None;
                }
            }
        })?;
    }
    result?;
    remove_kit_if_unused(&hub);
    Ok(snapshot_of(&hub))
}

/// The build kit's folder now: next to the games (see `portable::kit_root`).
fn kit_root(hub: &Hub) -> PathBuf {
    portable::kit_root(&hub.places, &hub.config.lock().unwrap())
}

/// Once no game is installed the build kit is of no use: its ~580 MB go,
/// after the last uninstall and on a start with no game (one uninstalled by
/// an older launcher). The next install downloads it again. A folder of the
/// user's that happens to be inside it stays.
fn remove_kit_if_unused(hub: &Hub) {
    let projects = hub.registry.lock().unwrap().projects.clone();
    let config = hub.config.lock().unwrap().clone();
    let kits = [hub.places.kit.clone(), portable::kit_root(&hub.places, &config)];
    let keep = cleanup::users_own(&config, &[&kits[0], &kits[1]]);
    let aside: Vec<PathBuf> = {
        // Decided and moved aside while no task can start
        let task = hub.task.lock().unwrap();
        if task.is_some() {
            return;
        }
        let in_use = projects.iter().any(|p| config.project_dir(&p.id).is_some_and(|d| project::is_installed(p, &d)))
            // A game in a folder of its own, maybe on a drive not plugged in now
            || config.projects.values().any(|pc| pc.dir.is_some())
            // Games on a drive not plugged in now, or one the registry here
            // does not know yet
            || config.install_root().is_some_and(|root| {
                !root.is_dir() || std::fs::read_dir(root).into_iter().flatten().flatten().any(|e| e.path().join(hub_core::manifest::FILE).is_file())
            });
        if in_use {
            return;
        }
        kits.iter().filter_map(|kit| cleanup::set_kit_aside(kit, &keep)).collect()
    };
    for dir in aside {
        cleanup::remove_dir_except(&dir, &keep);
    }
}

/// Moves the build kit to where it belongs now: from AppData, where
/// launchers up to 0.4.13 kept it, or from the folder the games were in
/// before the user picked another one. In one step on the same drive; from
/// another drive it is deleted instead, and the next build downloads it
/// again (as fast as copying it). Never while a task runs.
fn move_kit(hub: &Hub, from: &Path, to: &Path) {
    if from == to || !from.exists() {
        return;
    }
    let config = hub.config.lock().unwrap().clone();
    let keep = cleanup::users_own(&config, &[from, to]);
    let aside = {
        let task = hub.task.lock().unwrap();
        if task.is_some() {
            return;
        }
        let movable = !to.exists() && !keep.iter().any(|k| cleanup::is_within(k, from));
        if movable && to.parent().is_some_and(|dir| std::fs::create_dir_all(dir).is_ok()) && std::fs::rename(from, to).is_ok() {
            return;
        }
        cleanup::set_kit_aside(from, &keep)
    };
    if let Some(aside) = aside {
        std::thread::spawn(move || cleanup::remove_dir_except(&aside, &keep));
    }
}

#[tauri::command]
fn cancel_task(hub: tauri::State<Hub>) {
    if let Some(t) = hub.task.lock().unwrap().as_ref() {
        t.cancel.cancel();
    }
}

/// `setup`: download the source if it is not here, then run the project's
/// install script (requirements + build). `build`: its build script.
/// `update`: the latest source, then a rebuild. One task at a time; its output arrives as
/// `task` events. `fix`: the button of a failed task's diagnosis, done first.
#[tauri::command]
fn start_task(app: AppHandle, hub: tauri::State<Hub>, id: String, action: String, fix: Option<Fix>) -> Result<(), String> {
    let p = find_project(&hub, &id)?;
    #[cfg(target_os = "linux")]
    if !linux::supported(&id) || fix.is_some() {
        return Err("This game or action is unavailable in the Linux beta.".into());
    }
    if !matches!(action.as_str(), "setup" | "build" | "update") {
        return Err(format!("Unknown action: {action}"));
    }
    let (dir, input) = {
        let config = hub.config.lock().unwrap();
        (config.project_dir(&id).ok_or("Choose where to install projects first (Settings).")?, config.input(&id))
    };
    // Chosen before the launcher checked it: nothing would build there
    if let Some(problem) = config::folder_problem(&dir) {
        return Err(problem);
    }
    if (cfg!(target_os = "linux") || action != "setup") && project::is_running(&p, &dir) {
        return Err(format!("{} is running: close it first.", p.name));
    }
    let kit_root = kit_root(&hub);
    let cancel = Cancel::new();
    {
        let mut task = hub.task.lock().unwrap();
        if task.is_some() {
            return Err("Another task is still running.".into());
        }
        *task = Some(Running { project: id.clone(), cancel: cancel.clone() });
    }
    std::thread::spawn(move || {
        // The end of the log, for the diagnosis if it fails
        let mut lines: std::collections::VecDeque<String> = std::collections::VecDeque::new();
        let mut log = |text: &str| {
            lines.extend(text.lines().map(String::from));
            while lines.len() > 1000 {
                lines.pop_front();
            }
            let _ = app.emit("task", TaskEvent::Line { project: id.clone(), text: text.to_string() });
        };
        #[cfg(target_os = "linux")]
        let result = match (action.as_str(), input.as_deref()) {
            ("setup", _) => linux::install(&id, &dir, &cancel, &mut log),
            ("build", Some(file)) => linux::build_game(&id, &dir, file, &kit_root, &cancel, &mut log),
            ("update", Some(file)) => linux::update_game(&id, &dir, file, &kit_root, &cancel, &mut log),
            _ => Err("Select your game file before building.".into()),
        };
        #[cfg(not(target_os = "linux"))]
        let result = match &fix {
            Some(f) => f.apply(&kit_root, &dir, &mut log),
            None => Ok(()),
        }
        .and_then(|()| run_task(&p, &dir, input.as_deref(), &kit_root, &action, &cancel, &mut log));
        let (ok, message) = match result {
            _ if cancel.was_asked() => (false, "Cancelled.".to_string()),
            Ok(()) => (true, String::new()),
            Err(e) => (false, e),
        };
        let diagnosis = if cfg!(target_os = "linux") || ok || cancel.was_asked() { None } else { diagnose::diagnose(lines.make_contiguous(), &message) };
        *app.state::<Hub>().task.lock().unwrap() = None;
        let _ = app.emit("task", TaskEvent::Done { project: id.clone(), ok, message, diagnosis });
    });
    Ok(())
}

fn run_task(
    p: &Project,
    dir: &std::path::Path,
    input: Option<&std::path::Path>,
    kit_root: &std::path::Path,
    action: &str,
    cancel: &Cancel,
    log: &mut dyn FnMut(&str),
) -> Result<(), String> {
    let script = match action {
        "setup" => {
            if !project::is_installed(p, dir) {
                source::install(p, dir, cancel, log)?;
            }
            if cancel.was_asked() {
                return Ok(());
            }
            match project::state(p, Some(dir), input) {
                // Its own file comes next: the interface asks for it
                State::NeedsInput | State::Ready => return Ok(()),
                State::NotInstalled => return Err("The download did not bring the project's scripts.".into()),
                State::NeedsBuild => Script::Install,
            }
        }
        "build" => Script::Build,
        // A git clone is still updated with git pull: by the project's own
        // script when its folder has one, otherwise by the launcher (projects
        // installed with the launcher no longer bring an update.bat)
        _ if dir.join(".git").exists() && !project::has_script(p, dir, Script::Update) => {
            git_pull(dir, cancel, log)?;
            if cancel.was_asked() {
                return Ok(());
            }
            log("Rebuilding...");
            Script::Build
        }
        _ if p.update_state.is_none() || dir.join(".git").exists() => Script::Update,
        _ => {
            let outcome = update::update(p, dir, false, cancel, log)?;
            if cancel.was_asked() {
                return Ok(());
            }
            if matches!(outcome, Outcome::UpToDate { .. }) && project::is_built(p, dir) {
                // The source is the latest, but an earlier update's rebuild
                // never finished: the program is still the old version
                if !update::rebuild_pending(p, dir) {
                    return Ok(());
                }
                log("The last update was not finished: the game is still the previous version.");
            }
            log("Rebuilding...");
            Script::Build
        }
    };
    // A project that brings a hub.toml is built by the launcher itself. When a
    // tool is missing, a first install still goes to the project's install
    // script, which installs the tools and then builds.
    if script != Script::Update {
        if let Some(manifest) = build::manifest_in(dir)? {
            // Its tools from the build kit first: downloaded once, into the
            // launcher's own folder
            if let Some(problem) = portable::kit_problem(kit_root) {
                return Err(problem);
            }
            build::install_kit(&manifest, kit_root, cancel, log)?;
            match build::Tools::find(&manifest, input, kit_root) {
                Ok(tools) => {
                    let warnings = build::run(&manifest, dir, &tools, cancel, log)?;
                    for w in &warnings {
                        log(&format!("Warning: {w}"));
                    }
                    log(&format!("Done: {}", manifest.exe));
                    built(p, dir, log);
                    return Ok(());
                }
                Err(e) if script == Script::Install && p.scripts.install.is_some() => {
                    log(&e);
                    log("Running the project's installer for them.");
                }
                Err(e) => return Err(e),
            }
        }
    }
    let cmd = project::script_command(p, dir, script, input)?;
    log(&format!("> {}", cmd.get_program().to_string_lossy()));
    let code = runner::run(cmd, cancel, log).map_err(|e| format!("Could not start the script: {e}"))?;
    if code != 0 {
        return Err(format!("The script ended with an error (code {code}). See the log above."));
    }
    if script != Script::Update && project::is_built(p, dir) {
        built(p, dir, log);
    }
    Ok(())
}

/// `git pull --ff-only` in a git clone of the project. Local changes and
/// commits are kept: git refuses to pull over them.
fn git_pull(dir: &std::path::Path, cancel: &Cancel, log: &mut dyn FnMut(&str)) -> Result<(), String> {
    log("> git pull --ff-only");
    let code = runner::run(project::git_pull_command(dir), cancel, log).map_err(|e| {
        format!("This folder is a git clone, and git could not be started ({e}). Install git, or update it with git pull yourself.")
    })?;
    if code != 0 && !cancel.was_asked() {
        return Err("git pull did not work (see above). Your changes and commits are kept: sort them out with git and update again.".into());
    }
    Ok(())
}

/// A build worked: the program is now the installed version, and an update
/// that was waiting for it is finished.
fn built(p: &Project, dir: &std::path::Path, log: &mut dyn FnMut(&str)) {
    if let Err(e) = update::record_built(p, dir) {
        log(&format!("Warning: {e}"));
    }
}

// Keep the alpha profile and stay out of Windows libraries, including
// Windows folders made available through a shared drive.
#[cfg(target_os = "linux")]
fn preview_places() -> Places {
    let root = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .expect("Set HOME or XDG_CONFIG_HOME before starting NicoLauncher")
        .join("NicoLauncher-linux-preview");
    Places { portable: None, config: root.join("config.json"), kit: root.join("kit"), webview: None }
}

fn main() {
    // Asked by the installer (src-tauri/windows/hooks.nsh) when the registry
    // does not show WebView2: it is only downloaded if the launcher cannot
    // find it either
    #[cfg(windows)]
    if std::env::args().nth(1).as_deref() == Some("--has-webview2") {
        std::process::exit(if tauri::webview_version().is_ok() { 0 } else { 1 });
    }
    // The uninstaller asks the launcher to take its own files off the PC
    // before it deletes the exe (windows/hooks.nsh): only the launcher knows
    // where the user's games are, and keeps them
    #[cfg(not(target_os = "linux"))]
    if std::env::args().nth(1).as_deref() == Some("--uninstall-cleanup") {
        std::process::exit(if cleanup::uninstall(&Places::here(), PRODUCT) == 0 { 0 } else { 1 });
    }
    // Without WebView2 there is no window to show anything in. Tauri's own
    // message sends people to a page where most downloads install nothing:
    // this one names the right one (hub-core webview.rs).
    #[cfg(windows)]
    if let Err(e) = tauri::webview_version() {
        hub_core::webview::explain_missing(&e.to_string());
        return;
    }
    #[cfg(target_os = "linux")]
    let places = preview_places();
    #[cfg(not(target_os = "linux"))]
    let places = Places::here();
    // Projects tried on this PC only, before they are in the public list
    let registry = Registry::bundled().with_local(&registry::local_file_next_to(&places.config));
    // What GitHub said last time, shown until it answers again
    let cached = cache::load(&cache::file_next_to(&places.config));
    let (mut config, config_error) = match Config::load(&places.config) {
        Ok(c) => (c, None),
        Err(e) => (Config::default(), Some(e)),
    };
    config.base = places.config.parent().map(PathBuf::from).unwrap_or_default();
    config.portable = places.portable.is_some();
    let mut context = tauri::generate_context!();
    // The launcher opens its windows itself. Tauri does not pass a window's
    // `data_directory` from the config to its webview, which then keeps its
    // data in %LOCALAPPDATA%: a portable launcher sets the folder on each.
    // And a link that asks for a new window (YouTube's own, in the video
    // player) opens in the user's browser instead of a bare window.
    let webview_dir = places.webview.clone();
    for window in &mut context.config_mut().app.windows {
        window.create = false;
    }
    #[cfg(not(target_os = "linux"))]
    // What a portable update left aside, once the old launcher has closed
    if let Ok(exe) = std::env::current_exe() {
        std::thread::spawn(move || portable::remove_old_exe(&exe));
    }
    // The installers earlier self-updates left in %TEMP%
    #[cfg(not(target_os = "linux"))]
    std::thread::spawn(|| cleanup::remove_updater_leftovers(&std::env::temp_dir(), PRODUCT));
    let builder = tauri::Builder::default()
        .setup(move |app| {
            for window in app.config().app.windows.clone() {
                let handle = app.handle().clone();
                let mut builder = WebviewWindowBuilder::from_config(app.handle(), &window)?
                    .on_new_window(move |url, _| {
                        if matches!(url.scheme(), "https" | "http") {
                            let handle = handle.clone();
                            std::thread::spawn(move || web_page(&handle, url.as_str()));
                        }
                        NewWindowResponse::Deny
                    });
                if let Some(dir) = &webview_dir {
                    builder = builder.data_directory(dir.clone());
                }
                let built = builder.build()?;
                if built.label() == "main" {
                    let ui_scale = app.state::<Hub>().config.lock().unwrap().ui_scale();
                    window_shape::keep(&built, ui_scale);
                }
            }
            // Pictures left from a launcher closed while one was picked
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                let hub = handle.state::<Hub>();
                prune_art(&hub);
                if cfg!(target_os = "linux") {
                    return; // Windows kit management does not own the Linux tools.
                }
                if hub.places.portable.is_none() {
                    move_kit(&hub, &hub.places.kit, &kit_root(&hub));
                }
                remove_kit_if_unused(&hub);
            });
            Ok(())
        })
        .register_asynchronous_uri_scheme_protocol("art", |ctx, request, responder| {
            let dir = art_dir(&ctx.app_handle().state::<Hub>());
            let name = request.uri().path().trim_start_matches('/').to_string();
            std::thread::spawn(move || responder.respond(art_response(&dir, &name)));
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build());
    builder
        .manage(Hub {
            places,
            config: Mutex::new(config),
            config_error: Mutex::new(config_error),
            registry: Mutex::new(registry),
            remote_news: Mutex::new(cached.news),
            launcher_news: Mutex::new(cached.launcher_news),
            launcher_news_fresh: AtomicBool::new(false),
            latest_video: Mutex::new(cached.latest_video),
            announcements: Mutex::new(Vec::new()),
            task: Mutex::new(None),
        })
        // Linux updates AppImages and managed games. Removal stays disabled.
        .invoke_handler(tauri::generate_handler![
            snapshot,
            refresh,
            check_launcher_update,
            install_launcher_update,
            set_install_root,
            set_language,
            set_ui_scale,
            license_text,
            accept_license,
            mark_announcements_seen,
            mark_launcher_seen,
            quit,
            set_input,
            #[cfg(not(target_os = "linux"))]
            set_project_dir,
            set_project_name,
            set_project_text_title,
            set_project_hidden,
            set_follow,
            set_library_sort,
            set_library_order,
            set_pinned,
            set_side_closed,
            prepare_art,
            set_project_art,
            discard_art,
            launch,
            open_folder,
            open_link,
            system_info,
            send_feedback,
            collect_replies,
            mark_reply_read,
            desktop_shortcut,
            #[cfg(not(target_os = "linux"))]
            uninstall,
            running,
            disk_usage,
            cancel_task,
            start_task
        ])
        .run(context)
        .expect("could not start NicoLauncher");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn linux_preview_uses_its_own_profile() {
        let places = preview_places();
        assert!(places.config.ends_with("NicoLauncher-linux-preview/config.json"));
        assert_ne!(places.config, Config::default_path());
        assert!(places.portable.is_none());
    }

    // Every command answers with a snapshot: one that never comes back leaves
    // the window empty. It takes each lock once.
    #[test]
    fn a_snapshot_comes_back() {
        let hub = Hub {
            places: Places::for_exe_dir(None),
            config: Mutex::new(Config { license_accepted: Some(LICENSE_VERSION), ..Config::default() }),
            config_error: Mutex::new(None),
            registry: Mutex::new(Registry::bundled()),
            remote_news: Mutex::new(HashMap::new()),
            launcher_news: Mutex::new(news::parse("[1] 2026-11-14\n- Launcher 0.3.6: something\n")),
            launcher_news_fresh: AtomicBool::new(true),
            latest_video: Mutex::new(None),
            announcements: Mutex::new(Vec::new()),
            task: Mutex::new(None),
        };
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let snap = snapshot_of(&hub);
            tx.send((snap.launcher_update.is_some(), snap.coming_soon.iter().map(|t| t.id.clone()).collect::<Vec<_>>())).unwrap();
        });
        let (update, soon) = rx.recv_timeout(std::time::Duration::from_secs(10)).expect("the snapshot never came back");
        assert!(update);
        assert_eq!(soon.len(), Registry::bundled().teasers().count());
    }

    // Someone new has nothing pending, before accepting the license too; who
    // started earlier, or before the day was recorded, still gets them
    #[test]
    fn announcements_from_before_the_user_are_not_new() {
        let seen = |config: Config| {
            let hub = Hub {
                places: Places::for_exe_dir(None),
                config: Mutex::new(config),
                config_error: Mutex::new(None),
                registry: Mutex::new(Registry::bundled()),
                remote_news: Mutex::new(HashMap::new()),
                launcher_news: Mutex::new(Vec::new()),
                launcher_news_fresh: AtomicBool::new(true),
                latest_video: Mutex::new(None),
                announcements: Mutex::new(announcements::parse(r#"{"announcements":[{"id":"a","date":"2026-11-20","title":"A"}]}"#).unwrap()),
                task: Mutex::new(None),
            };
            snapshot_of(&hub).announcements[0].seen
        };
        let from = |day: Option<&str>| Config { license_accepted: Some(LICENSE_VERSION), first_day: day.map(Into::into), ..Config::default() };
        assert!(seen(Config::default()));
        assert!(seen(from(Some("2026-11-21"))));
        assert!(!seen(from(Some("2026-11-20"))));
        assert!(!seen(from(None)));
    }

    // Read before updating: nothing to show again after the restart, and
    // nothing while it is still downloading
    #[test]
    fn news_read_before_updating_are_not_shown_again() {
        let news = news::parse("[1] 2026-11-14\n- Launcher 99.0.0: something\n");
        let with = |v: &str| Config { license_accepted: Some(LICENSE_VERSION), last_version: Some(v.into()), ..Config::default() };
        assert!(launcher_update(&with("99.0.0"), &news).is_none());
        assert!(launcher_update(&with(env!("CARGO_PKG_VERSION")), &news).is_none());
        assert!(launcher_update(&with("0.0.1"), &news).is_some());
    }
}
