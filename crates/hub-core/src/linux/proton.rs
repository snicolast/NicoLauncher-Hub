//! Linux preview. umu owns the Proton and runtime versions and waits for the game.
use super::{game, gog, prepared, running, Game, MARKER};
use crate::{err, Result};
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{Read, Seek, SeekFrom};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

const RUNTIME: &str = ".nico-proton";
const LOG: &str = ".nico-proton/last-run.log";

pub(super) fn ready(g: &Game, dir: &Path) -> bool {
    let exe = dir.join(g.exe);
    if exe.is_symlink() || !exe.is_file() {
        return false;
    }
    let Some(input) = g.manifest(dir).ok().and_then(|m| m.input) else {
        return false;
    };
    if !input.done_when.iter().all(|name| dir.join(name).is_file()) {
        return false;
    }
    let Ok(mut file) = File::open(exe) else {
        return false;
    };
    let mut dos = [0; 64];
    let mut pe = [0; 6];
    file.read_exact(&mut dos).is_ok()
        && &dos[..2] == b"MZ"
        && file
            .seek(SeekFrom::Start(
                u32::from_le_bytes(dos[60..64].try_into().unwrap()) as u64,
            ))
            .is_ok()
        && file.read_exact(&mut pe).is_ok()
        && &pe == b"PE\0\0\x64\x86"
}

fn find(paths: &OsStr, home: Option<&Path>, appdir: Option<&Path>) -> Option<PathBuf> {
    std::env::split_paths(paths)
        .chain(home.map(|p| p.join(".local/bin")))
        .filter(|p| p.is_absolute() && !appdir.is_some_and(|base| p.starts_with(base)))
        .map(|p| p.join("umu-run"))
        .find(|p| {
            p.metadata()
                .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        })
}

pub fn umu() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let appdir = std::env::var_os("APPDIR").map(PathBuf::from);
    find(
        &std::env::var_os("PATH").unwrap_or_default(),
        home.as_deref(),
        appdir.as_deref(),
    )
}

// The same marker serializes compiler and launcher startup across processes.
// The build holds this guard until the executable has been replaced.
pub(super) fn exclusive(g: &Game, dir: &Path) -> Result<File> {
    let marker = File::open(dir.join(MARKER)).map_err(err("Cannot open the game installation"))?;
    marker.try_lock().map_err(err("The game is busy"))?;
    if running(&dir.join(g.exe)) {
        return Err("Close the game first.".into());
    }
    Ok(marker)
}

// The parent's handle spans the entire wait. umu inherits the same locked file
// on stdout/stderr, so a restarted launcher can also see an active session.
pub(super) fn active(dir: &Path) -> bool {
    File::open(dir.join(LOG)).is_ok_and(|f| matches!(f.try_lock(), Err(TryLockError::WouldBlock)))
}

pub struct Session {
    child: Child,
    _log: File,
    path: PathBuf,
}

impl Session {
    pub fn wait(mut self) -> Result<()> {
        let status = self.child.wait().map_err(err("Cannot wait for umu-run"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!(
                "umu-run ({status}). Check Proton and Vulkan. Log: {}",
                self.path.display()
            ))
        }
    }
}

pub fn launch(id: &str, dir: &Path) -> Result<Session> {
    start(id, dir, umu())
}

// Tauri's GStreamer hook points at helpers linked against the AppImage's
// GLib. Drop both spellings: even an empty GST_PLUGIN_SYSTEM_PATH disables
// host plug-in discovery when GST_PLUGIN_SYSTEM_PATH_1_0 is absent.
fn isolate_gstreamer(cmd: &mut Command, appdir: Option<&OsStr>) {
    if appdir.is_some_and(|dir| !dir.is_empty()) {
        for key in [
            "GST_PLUGIN_SCANNER",
            "GST_PLUGIN_SCANNER_1_0",
            "GST_PLUGIN_PATH",
            "GST_PLUGIN_PATH_1_0",
            "GST_PLUGIN_SYSTEM_PATH",
            "GST_PLUGIN_SYSTEM_PATH_1_0",
            "GST_PTP_HELPER",
            "GST_PTP_HELPER_1_0",
            "GST_REGISTRY",
            "GST_REGISTRY_1_0",
            "GST_REGISTRY_REUSE_PLUGIN_SCANNER",
        ] {
            cmd.env_remove(key);
        }
    }
}

fn start(id: &str, dir: &Path, runner: Option<PathBuf>) -> Result<Session> {
    let g = game(id)?;
    if !prepared(id, dir) || dir.canonicalize().as_deref().ok() != Some(dir) {
        return Err("Choose the installed game folder.".into());
    }
    let _guard = exclusive(g, dir)?;
    let original = (id == gog::ID).then(|| gog::installed(dir)).transpose()?;
    if !ready(g, dir) {
        return Err("Build the game before pressing Play.".into());
    }
    let runner =
        runner.ok_or("Install umu-launcher (umu-run) in PATH or ~/.local/bin, then retry Play.")?;
    let runtime = dir.join(RUNTIME);
    let prefix = runtime.join("prefix");
    let path = dir.join(LOG);
    if runtime.is_symlink() || prefix.is_symlink() || path.is_symlink() {
        return Err("The game Proton folder must not redirect to another location.".into());
    }
    fs::create_dir_all(&prefix).map_err(err("Cannot create the Proton prefix"))?;
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .custom_flags(rustix::fs::OFlags::NOFOLLOW.bits() as i32)
        .open(&path)
        .map_err(err("Cannot open the Proton log"))?;
    file.try_lock()
        .map_err(err("The game is already running"))?;
    file.set_len(0)
        .map_err(err("Cannot reset the Proton log"))?;
    let mut cmd = Command::new(runner);
    if let Some(folder) = original {
        // Let the Steam runtime see installations on a second drive. The
        // executable reads game.path itself, never a stale host override.
        let existing = std::env::var_os("STEAM_COMPAT_LIBRARY_PATHS").unwrap_or_default();
        let paths = std::env::split_paths(&existing).filter(|p| p.is_absolute());
        cmd.env(
            "STEAM_COMPAT_LIBRARY_PATHS",
            std::env::join_paths(paths.chain([folder])).map_err(err("Invalid GOG folder"))?,
        )
        .env_remove("SPB_GAME_DIR")
        .env_remove("SPB_SAVE_DIR");
    }
    cmd.current_dir(dir)
        .arg(dir.join(g.exe))
        .env("WINEPREFIX", &prefix)
        .env("GAMEID", g.game_id)
        .env("PROTON_VERB", "waitforexitandrun")
        .stdin(Stdio::null())
        .stdout(
            file.try_clone()
                .map_err(err("Cannot redirect umu-run output"))?,
        )
        .stderr(
            file.try_clone()
                .map_err(err("Cannot redirect umu-run errors"))?,
        );
    // Do not load the AppImage's GTK/Python libraries in the system runner.
    // Preserve display, audio, GPU settings and an explicit user PROTONPATH.
    for key in [
        "LD_LIBRARY_PATH",
        "LD_PRELOAD",
        "PYTHONHOME",
        "PYTHONPATH",
        "GSETTINGS_SCHEMA_DIR",
        "GDK_PIXBUF_MODULE_FILE",
        "GTK_PATH",
        "APPDIR",
        "APPIMAGE",
        "UMU_NO_PROTON",
        "STEAM_COMPAT_DATA_PATH",
        "STEAM_COMPAT_INSTALL_PATH",
        "STEAM_COMPAT_TOOL_PATHS",
    ] {
        cmd.env_remove(key);
    }
    let appdir = std::env::var_os("APPDIR");
    isolate_gstreamer(&mut cmd, appdir.as_deref());
    if let (Some(base), Some(paths)) = (appdir, std::env::var_os("PATH")) {
        let paths = std::env::split_paths(&paths)
            .filter(|p| p.is_absolute() && !p.starts_with(Path::new(&base)));
        cmd.env(
            "PATH",
            std::env::join_paths(paths).map_err(err("Invalid PATH"))?,
        );
    }
    let child = cmd.spawn().map_err(err("Cannot start umu-run"))?;
    Ok(Session {
        child,
        _log: file,
        path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{linux, project::State};
    use std::os::unix::fs::symlink;

    const SR2: &str = "segarally2";
    const EXE: &str = "SegaRally2.exe";

    // Tests run in parallel: a process another one is starting holds a copy of
    // every open file until its exec, and with it the lock. So a lock is
    // released by name, not by closing the file, and the end of a session,
    // whose lock umu shares on purpose, gets a moment to show.
    fn soon(check: impl Fn() -> bool) -> bool {
        (0..200).any(|_| {
            check() || {
                std::thread::sleep(std::time::Duration::from_millis(10));
                false
            }
        })
    }

    fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("Games & test").join(SR2);
        fs::create_dir_all(dir.join("data")).unwrap();
        for name in ["data/crom.bin", "data/drive_program.bin"] {
            fs::write(dir.join(name), "fixture").unwrap();
        }
        fs::write(dir.join(MARKER), "segarally2\n").unwrap();
        fs::write(
            dir.join("hub.toml"),
            r#"schema=1
exe="SegaRally2.exe"
[input]
label="srally2.zip"
done_when=["data/crom.bin","data/drive_program.bin"]
"#,
        )
        .unwrap();
        let mut bytes = [0u8; 70];
        bytes[..2].copy_from_slice(b"MZ");
        bytes[60] = 64;
        bytes[64..].copy_from_slice(b"PE\0\0\x64\x86");
        fs::write(dir.join(EXE), bytes).unwrap();
        let bin = tmp.path().join(".local/bin");
        fs::create_dir_all(&bin).unwrap();
        (tmp, dir, bin.join("umu-run"))
    }

    #[test]
    fn updates_reject_missing_input_a_running_game_and_an_unmanaged_tree_before_network_io() {
        let (tmp, dir, _) = fixture();
        let before = fs::read(dir.join(EXE)).unwrap();
        let archive = tmp.path().join("srally2.zip");
        let update = || {
            linux::update_game(
                SR2,
                &dir,
                &archive,
                &tmp.path().join("kit"),
                &crate::runner::Cancel::new(),
                &mut |_| panic!("should not start a download"),
            )
        };
        assert!(update().is_err());
        let mut zip = zip::ZipWriter::new(File::create(&archive).unwrap());
        zip.start_file("fixture", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.finish().unwrap();
        let lock = exclusive(game(SR2).unwrap(), &dir).unwrap();
        assert!(update().unwrap_err().contains("busy"));
        lock.unlock().unwrap();
        fs::create_dir(dir.join(".git")).unwrap();
        assert!(update().unwrap_err().contains("managed"));
        assert_eq!(before, fs::read(dir.join(EXE)).unwrap());
    }

    #[test]
    fn an_alpha_install_updates_only_source_and_keeps_the_game_and_its_prefix() {
        let (tmp, dir, _) = fixture();
        let registry = crate::registry::Registry::bundled();
        let project = registry.find(SR2).unwrap();
        let state = dir.join(project.update_state.as_ref().unwrap());
        let src = tmp.path().join("new");
        fs::create_dir_all(&src).unwrap();
        fs::copy(dir.join("hub.toml"), src.join("hub.toml")).unwrap();
        let files = vec![(
            "hub.toml".to_string(),
            crate::build::sha256_of(&src.join("hub.toml")).unwrap(),
        )];
        let keep = [
            EXE,
            ".nico-proton/prefix/settings",
            "save/slot1",
            "data/crom.bin",
            "game.path",
        ];
        for item in &keep[1..] {
            fs::create_dir_all(dir.join(item).parent().unwrap()).unwrap();
            fs::write(dir.join(item), "keep").unwrap();
        }
        let original = keep.map(|f| fs::read(dir.join(f)).unwrap());
        let check =
            |name: &str| linux::check_update(project, &dir, &src, &[(name.into(), String::new())]);
        for item in [
            ".nico-proton/prefix/data",
            EXE,
            "game.path",
            MARKER,
            "save/update/version.txt",
        ] {
            assert!(check(item).is_err());
        }
        symlink(&src, dir.join("link")).unwrap();
        assert!(check("link/file").is_err());
        linux::check_update(project, &dir, &src, &files).unwrap();
        crate::source::write_update_state(&state, &"1".repeat(40), &files).unwrap();
        crate::update::record_built(project, &dir).unwrap();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
        File::open(dir.join(EXE))
            .unwrap()
            .set_modified(old)
            .unwrap();
        crate::update::apply(
            &src,
            &files,
            &dir,
            &state,
            &"2".repeat(40),
            &dir.join("backup"),
        )
        .unwrap();
        assert!(crate::update::rebuild_pending(project, &dir));
        assert_eq!(linux::state(SR2, Some(&dir), None), State::Ready);
        assert_eq!(keep.map(|f| fs::read(dir.join(f)).unwrap()), original);
        crate::update::record_built(project, &dir).unwrap();
        assert!(!crate::update::rebuild_pending(project, &dir));
        fs::write(src.join("hub.toml"), "invalid").unwrap();
        assert!(check("src/file").is_err());
    }

    #[test]
    fn only_the_complete_alpha2_installation_can_play_even_without_the_original_zip() {
        let (_tmp, dir, _) = fixture();
        assert_eq!(linux::state(SR2, Some(&dir), None), State::Ready);
        assert!(start("other", &dir, None).is_err());
        assert!(start(SR2, &dir, None)
            .err()
            .unwrap()
            .contains("umu-launcher"));
        assert!(!dir.join(RUNTIME).exists());
        fs::write(dir.join(EXE), b"invalid").unwrap();
        assert!(!ready(game(SR2).unwrap(), &dir));
        assert_eq!(linux::state(SR2, Some(&dir), None), State::NeedsInput);
    }

    #[test]
    fn tlw_keeps_its_own_data_and_proton_session() {
        check_isolation(
            "lostworld",
            "LostWorld.exe",
            "lostwsga.zip",
            ["crom", "sound_samples"],
            "umu-nico-tlw",
        );
    }

    #[test]
    fn swt_keeps_its_own_data_and_proton_session() {
        check_isolation(
            "swtrilogy",
            "StarWarsTrilogy.exe",
            "swtrilgy.zip",
            ["crom", "drive_program"],
            "umu-nico-swt",
        );
    }

    #[test]
    fn vc2_keeps_its_own_data_and_proton_session() {
        check_isolation(
            "virtuacop2",
            "VirtuaCop2.exe",
            "vcop2.zip",
            ["program", "sound_program"],
            "umu-nico-vc2",
        );
    }

    fn check_isolation(id: &str, exe: &str, zip: &str, [rom, data]: [&str; 2], game_id: &str) {
        let (_tmp, sr2, runner) = fixture();
        let dir = sr2.with_file_name(id);
        fs::create_dir_all(dir.join("data")).unwrap();
        fs::copy(sr2.join(EXE), dir.join(exe)).unwrap();
        fs::write(
            dir.join("hub.toml"),
            format!(
                r#"schema=1
exe="{exe}"
[input]
label="{zip}"
done_when=["data/{rom}.bin","data/{data}.bin"]
"#
            ),
        )
        .unwrap();
        fs::write(dir.join(format!("data/{rom}.bin")), "test").unwrap();
        fs::write(dir.join(MARKER), id).unwrap();
        let state = || linux::state(id, Some(&dir), None);
        assert_eq!(state(), State::NeedsInput);
        fs::write(dir.join(format!("data/{data}.bin")), "test").unwrap();
        assert_eq!(state(), State::Ready);
        assert!(start(id, &sr2, None).is_err());
        assert_eq!(linux::state(SR2, Some(&dir), None), State::NotInstalled);
        fs::write(
            &runner,
            format!(
                r#"#!/bin/sh
set -eu
test "$1" = "$PWD/{exe}"
test "$GAMEID" = {game_id}
test "$WINEPREFIX" = "$PWD/.nico-proton/prefix"
"#
            ),
        )
        .unwrap();
        fs::set_permissions(&runner, fs::Permissions::from_mode(0o700)).unwrap();
        let session = start(id, &dir, Some(runner)).unwrap();
        assert!(running(&dir.join(exe)));
        assert!(!running(&sr2.join(EXE)));
        assert!(!sr2.join(RUNTIME).exists());
        session.wait().unwrap();
        fs::copy(sr2.join("hub.toml"), dir.join("hub.toml")).unwrap();
        assert_ne!(state(), State::Ready);
        fs::write(dir.join(MARKER), "segarally2\n").unwrap();
        assert_eq!(state(), State::NotInstalled);
    }

    #[test]
    fn speed_busters_needs_the_external_gog_data_and_a_private_prefix() {
        let (tmp, sr2, runner) = fixture();
        let dir = sr2.with_file_name(gog::ID);
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join(MARKER), gog::ID).unwrap();
        fs::write(
            dir.join("hub.toml"),
            r#"schema=1
exe="SpeedBusters.exe"
[input]
label="SpeedBusters.exe"
done_when=["game.path"]
"#,
        )
        .unwrap();
        let root = tmp.path().join("GOG Games/Édition 1998");
        let input = gog::fixture(&root);
        let before = fs::read(&input).unwrap();
        let state = || linux::state(gog::ID, Some(&dir), Some(&input));
        assert!(linux::check_input(gog::ID, &dir, &sr2.join(EXE)).is_err());
        assert!(linux::check_input(gog::ID, &dir, &input).is_ok());
        assert_eq!(state(), State::NeedsBuild);
        let exe = dir.join("candidate.exe");
        fs::copy(sr2.join(EXE), &exe).unwrap();
        gog::place(&dir, &exe, &root).unwrap();
        assert_eq!(state(), State::Ready);
        assert!(linux::check_input(gog::ID, &dir, &dir.join(gog::EXE)).is_err());
        let pointer = fs::read_to_string(dir.join("game.path")).unwrap();
        assert_eq!(
            pointer,
            format!("Z:{}\n", root.display().to_string().replace('/', "\\"))
        );
        fs::write(
            &runner,
            r#"#!/bin/sh
set -eu
test "$1" = "$PWD/SpeedBusters.exe"
test "$WINEPREFIX" = "$PWD/.nico-proton/prefix"
test "$GAMEID" = umu-nico-sb
test -z "${SPB_GAME_DIR-}"
test -z "${SPB_SAVE_DIR-}"
test -d "${STEAM_COMPAT_LIBRARY_PATHS##*:}/databin"
"#,
        )
        .unwrap();
        fs::set_permissions(&runner, fs::Permissions::from_mode(0o700)).unwrap();
        start(gog::ID, &dir, Some(runner.clone()))
            .unwrap()
            .wait()
            .unwrap();
        assert!(!sr2.join(RUNTIME).exists());
        let other = tmp.path().join("Other");
        let second = gog::fixture(&other);
        assert_eq!(
            linux::state(gog::ID, Some(&dir), Some(&second)),
            State::NeedsBuild
        );
        assert!(gog::place(&dir, &exe, &other).is_err());
        assert_eq!(fs::read_to_string(dir.join("game.path")).unwrap(), pointer);
        assert_eq!(fs::read(&input).unwrap(), before);
        fs::remove_file(root.join("cpa/dll/menu.dll")).unwrap();
        assert_eq!(state(), State::NeedsInput);
        assert!(start(gog::ID, &dir, Some(runner)).is_err());
    }

    #[test]
    fn discovers_executable_only_in_absolute_paths_outside_appimage() {
        let (tmp, _, runner) = fixture();
        let paths = runner.parent().unwrap().as_os_str();
        fs::write(&runner, "").unwrap();
        assert!(find(paths, None, None).is_none());
        fs::set_permissions(&runner, fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(find(paths, None, None), Some(runner.clone()));
        assert_eq!(
            find(OsStr::new(".:relative"), Some(tmp.path()), None),
            Some(runner.clone())
        );
        assert!(find(paths, None, Some(tmp.path())).is_none());
    }

    #[test]
    fn gstreamer_settings_are_isolated_only_for_the_appimage() {
        let mut cmd = Command::new("umu-run");
        let vars = [
            "GST_PLUGIN_SCANNER",
            "GST_PLUGIN_SCANNER_1_0",
            "GST_PLUGIN_PATH",
            "GST_PLUGIN_PATH_1_0",
            "GST_PLUGIN_SYSTEM_PATH",
            "GST_PLUGIN_SYSTEM_PATH_1_0",
            "GST_PTP_HELPER",
            "GST_PTP_HELPER_1_0",
            "GST_REGISTRY",
            "GST_REGISTRY_1_0",
            "GST_REGISTRY_REUSE_PLUGIN_SCANNER",
        ];
        for key in vars {
            cmd.env(key, "bundled");
        }
        cmd.env("GST_DEBUG", "2").env("PROTONPATH", "custom");
        isolate_gstreamer(&mut cmd, None);
        assert!(cmd.get_envs().all(|(_, value)| value.is_some()));

        isolate_gstreamer(&mut cmd, Some(OsStr::new("/tmp/App Image")));
        let env: std::collections::HashMap<_, _> = cmd.get_envs().collect();
        for key in vars {
            assert_eq!(env[OsStr::new(key)], None);
        }
        assert_eq!(env[OsStr::new("GST_DEBUG")], Some(OsStr::new("2")));
        assert_eq!(env[OsStr::new("PROTONPATH")], Some(OsStr::new("custom")));
    }

    #[test]
    fn isolated_launch_mutual_exclusion_and_exit_status() {
        let (tmp, dir, runner) = fixture();
        fs::write(
            &runner,
            r#"#!/bin/sh
set -eu
test "$#" = 1
test "$1" = "$PWD/SegaRally2.exe"
test "$WINEPREFIX" = "$PWD/.nico-proton/prefix"
test "$GAMEID" = umu-nico-sr2
test "$PROTON_VERB" = waitforexitandrun
test -z "${APPDIR:-}" || exit 11
echo "prefix ok"
exit 17
"#,
        )
        .unwrap();
        fs::set_permissions(&runner, fs::Permissions::from_mode(0o700)).unwrap();
        let launch = || start(SR2, &dir, Some(runner.clone()));
        let guard = exclusive(game(SR2).unwrap(), &dir).unwrap();
        assert!(launch().is_err());
        guard.unlock().unwrap();
        let session = launch().unwrap();
        assert!(running(&dir.join(EXE)));
        assert!(launch().is_err());
        assert!(exclusive(game(SR2).unwrap(), &dir).is_err());
        assert!(session.wait().unwrap_err().contains("17"));
        assert!(soon(|| !running(&dir.join(EXE))));
        assert!(fs::read_to_string(dir.join(LOG))
            .unwrap()
            .contains("prefix ok"));
        fs::write(&runner, "#!/bin/sh\nexit 0\n").unwrap();
        launch().unwrap().wait().unwrap();
        assert!(soon(|| !active(&dir)));
        let outside = tmp.path().join("untouched");
        fs::write(&outside, "keep").unwrap();
        fs::remove_file(dir.join(LOG)).unwrap();
        symlink(&outside, dir.join(LOG)).unwrap();
        assert!(launch().is_err());
        assert_eq!(fs::read_to_string(outside).unwrap(), "keep");
    }
}
