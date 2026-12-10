//! Taking the launcher's own files off the PC: the build kit when the user
//! asks for its room back, what each self-update leaves in %TEMP%, and
//! everything at once when the launcher is uninstalled.
//!
//! Never a game: a folder the user picked (where games are installed, a
//! game's own folder, a game's file) is kept with everything in it, even if
//! it sits inside one of the launcher's folders.

use crate::config::Config;
use crate::portable::Places;
use std::fs;
use std::path::{Component, Path, PathBuf};

/// What the launcher keeps in its settings folder: the files next to
/// `config.json` and the pictures the user picked.
const SETTINGS_FILES: &[&str] = &["config.json", "cache.json", "feedback.json", "registry.local.json"];
const SETTINGS_DIRS: &[&str] = &["art"];

/// Whether `path` is `dir` or inside it. Letter case is ignored, as Windows
/// does: on another system that can only keep more, never delete more.
pub fn is_within(path: &Path, dir: &Path) -> bool {
    let parts = |p: &Path| {
        p.components()
            .filter(|c| !matches!(c, Component::CurDir))
            .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
            .collect::<Vec<_>>()
    };
    let (path, dir) = (parts(path), parts(dir));
    !dir.is_empty() && path.len() >= dir.len() && path[..dir.len()] == dir[..]
}

/// The folders and files the user picked, which nothing here deletes:
/// each game's folder and file, and what is in the folder where games are
/// installed. `ours` are the launcher's folders about to be deleted: when
/// games are installed around them (in `%LOCALAPPDATA%` itself, say), the
/// folder on the way to them is the launcher's, not a game.
pub fn users_own(config: &Config, ours: &[&Path]) -> Vec<PathBuf> {
    let mut keep = Vec::new();
    for (id, pc) in &config.projects {
        if pc.dir.is_some() {
            keep.extend(config.project_dir(id));
        }
        keep.extend(config.input(id));
    }
    if let Some(root) = config.install_root() {
        if !ours.iter().any(|o| is_within(o, &root)) {
            keep.push(root);
        } else {
            for entry in fs::read_dir(&root).into_iter().flatten().flatten() {
                let path = entry.path();
                let on_the_way = ours.iter().any(|o| is_within(o, &path));
                let launchers = ours.iter().any(|o| SETTINGS_DIRS.iter().any(|name| is_within(&path, &o.join(name))));
                if entry.file_type().is_ok_and(|t| t.is_dir()) && !on_the_way && !launchers {
                    keep.push(path);
                }
            }
        }
    }
    keep
}

/// Deletes `dir` with everything in it, except what `keep` names and the
/// folders on the way to it. A link is removed, never followed. What cannot
/// be deleted (a file in use) is left and counted.
pub fn remove_dir_except(dir: &Path, keep: &[PathBuf]) -> usize {
    let Ok(meta) = fs::symlink_metadata(dir) else { return 0 };
    if keep.iter().any(|k| is_within(dir, k)) {
        return 0;
    }
    if meta.file_type().is_symlink() || !meta.is_dir() {
        return usize::from(remove_entry(dir).is_err());
    }
    if !keep.iter().any(|k| is_within(k, dir)) && fs::remove_dir_all(dir).is_ok() {
        return 0;
    }
    // Something to keep inside, or something in use: one entry at a time
    let mut left = 0;
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        left += remove_dir_except(&entry.path(), keep);
    }
    if fs::remove_dir(dir).is_err() && left == 0 && !keep.iter().any(|k| is_within(k, dir)) {
        left += 1;
    }
    left
}

fn remove_entry(path: &Path) -> std::io::Result<()> {
    // A link to a folder is itself a folder entry on Windows
    fs::remove_file(path).or_else(|_| fs::remove_dir(path))
}

/// Where the kit is moved before it is deleted.
fn kit_aside(kit: &Path) -> PathBuf {
    kit.with_file_name(format!("{}.removing", kit.file_name().unwrap_or_default().to_string_lossy()))
}

/// Takes the build kit out of the way in one step, so an install that starts
/// next finds no half-deleted kit and gets a new one. Returns the folder to
/// delete then with `remove_dir_except`, which may take a while. A kit with
/// a folder of the user's inside it is not moved: it is deleted in place
/// around it, and None comes back.
pub fn set_kit_aside(kit: &Path, keep: &[PathBuf]) -> Option<PathBuf> {
    let aside = kit_aside(kit);
    // What a launcher closed halfway through left
    remove_dir_except(&aside, keep);
    if !kit.exists() {
        return aside.exists().then_some(aside);
    }
    let nothing_kept = !keep.iter().any(|k| is_within(k, kit) || is_within(kit, k));
    if nothing_kept && !aside.exists() && fs::rename(kit, &aside).is_ok() {
        return Some(aside);
    }
    remove_dir_except(kit, keep);
    None
}

/// Takes the build kit off the disk. Returns how many entries could not be
/// deleted.
pub fn remove_kit(kit: &Path, keep: &[PathBuf]) -> usize {
    let aside = set_kit_aside(kit, keep).map_or(0, |aside| remove_dir_except(&aside, keep));
    aside + usize::from(kit.exists() && !keep.iter().any(|k| is_within(k, kit)))
}

/// The folders the self-updater leaves in the temp folder, one per update:
/// `NicoLauncher-0.4.13-updater-XXXXXX`, with that version's installer in it.
/// It starts the installer and closes the launcher, so it never deletes them.
pub fn updater_leftovers(temp: &Path, app_name: &str) -> Vec<PathBuf> {
    let prefix = format!("{}-", app_name.to_lowercase());
    fs::read_dir(temp)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().to_lowercase();
            name.starts_with(&prefix) && name.contains("-updater-") && e.file_type().is_ok_and(|t| t.is_dir())
        })
        .map(|e| e.path())
        .collect()
}

/// Deletes them. The one an update has just run from may still be in use by
/// its installer for a few seconds: it is tried again for a while, and
/// otherwise goes on the next start.
pub fn remove_updater_leftovers(temp: &Path, app_name: &str) {
    for attempt in 0..10 {
        let left: Vec<PathBuf> = updater_leftovers(temp, app_name).into_iter().filter(|d| fs::remove_dir_all(d).is_err()).collect();
        if left.is_empty() || attempt == 9 {
            return;
        }
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
}

/// Everything an installed launcher wrote outside its own install folder,
/// for its uninstaller: the build kit (next to the games, or in AppData where
/// older launchers kept it), the settings folder with the user's pictures,
/// and the self-updater's leftovers. The window's data (WebView2)
/// and the install folder, the kit's parent, go in the uninstaller itself. Not for a portable copy: deleting its
/// folder is all it takes. Returns how many entries could not be deleted.
pub fn uninstall(places: &Places, app_name: &str) -> usize {
    if places.portable.is_some() {
        return 0;
    }
    let settings = places.config.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut left = 0;
    match Config::load(&places.config) {
        Ok(config) => {
            let kit = crate::portable::kit_root(places, &config);
            let keep = users_own(&config, &[&places.kit, &kit, &settings]);
            left += remove_kit(&places.kit, &keep);
            left += remove_kit(&kit, &keep);
            if !settings.as_os_str().is_empty() {
                left += remove_dir_except(&settings, &keep);
            }
        }
        // Without the settings there is no knowing where the user's own
        // folders are: only the launcher's own files go
        Err(_) => {
            left += remove_kit(&places.kit, &[]);
            for name in SETTINGS_FILES {
                for file in [settings.join(name), settings.join(format!("{name}.tmp"))] {
                    if file.exists() {
                        left += usize::from(fs::remove_file(&file).is_err());
                    }
                }
            }
            left += remove_dir_except(&crate::art::dir(&settings), &[]);
            let _ = fs::remove_dir(&settings);
        }
    }
    remove_updater_leftovers_once(&std::env::temp_dir(), app_name);
    left
}

fn remove_updater_leftovers_once(temp: &Path, app_name: &str) {
    for dir in updater_leftovers(temp, app_name) {
        let _ = fs::remove_dir_all(dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("nl-cleanup-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn touch(path: &Path) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "x").unwrap();
    }

    #[test]
    fn within_ignores_case_and_partial_names() {
        assert!(is_within(Path::new("/a/Games/x"), Path::new("/a/games")));
        assert!(is_within(Path::new("/a/games"), Path::new("/a/games")));
        assert!(!is_within(Path::new("/a/games2"), Path::new("/a/games")));
        assert!(!is_within(Path::new("/a"), Path::new("/a/games")));
        assert!(!is_within(Path::new("/a"), Path::new("")));
    }

    #[test]
    fn removes_everything_but_what_the_user_picked() {
        let dir = temp("keep");
        let data = dir.join("NicoLauncher");
        touch(&data.join("config.json"));
        touch(&data.join("art/cover-x.jpg"));
        touch(&data.join("Games/swtrilogy/save/save.bin"));
        touch(&data.join("Games/notes.txt"));
        touch(&data.join("roms/game.zip"));
        touch(&data.join("roms/other.zip"));
        let keep = vec![data.join("games"), data.join("roms/game.zip")];
        assert_eq!(remove_dir_except(&data, &keep), 0);
        assert!(!data.join("config.json").exists() && !data.join("art").exists());
        assert!(data.join("Games/swtrilogy/save/save.bin").is_file() && data.join("Games/notes.txt").is_file());
        assert!(data.join("roms/game.zip").is_file() && !data.join("roms/other.zip").exists());

        // Nothing to keep inside: the folder goes whole
        assert_eq!(remove_dir_except(&data, &[]), 0);
        assert!(!data.exists());
        // A folder inside one to keep is kept too
        touch(&dir.join("root/kit/x"));
        assert_eq!(remove_dir_except(&dir.join("root/kit"), &[dir.join("root")]), 0);
        assert!(dir.join("root/kit/x").is_file());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_removed_not_followed() {
        let dir = temp("link");
        touch(&dir.join("elsewhere/game.bin"));
        touch(&dir.join("kit/tool"));
        std::os::unix::fs::symlink(dir.join("elsewhere"), dir.join("kit/link")).unwrap();
        assert_eq!(remove_dir_except(&dir.join("kit"), &[]), 0);
        assert!(!dir.join("kit").exists() && dir.join("elsewhere/game.bin").is_file());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_kit_goes_with_what_an_earlier_removal_left() {
        let dir = temp("kit");
        let kit = dir.join("kit");
        touch(&kit.join("cmake-3.31.9/bin/cmake.exe"));
        touch(&dir.join("kit.removing/llvm-mingw-1/bin/clang.exe"));
        touch(&dir.join("other/x"));
        assert_eq!(remove_kit(&kit, &[]), 0);
        assert!(!kit.exists() && !dir.join("kit.removing").exists() && dir.join("other/x").is_file());
        // Gone already: nothing to do
        assert_eq!(remove_kit(&kit, &[]), 0);
        // A folder of the user's inside it stays
        touch(&kit.join("cmake-3.31.9/bin/cmake.exe"));
        touch(&kit.join("mine/game.zip"));
        assert_eq!(remove_kit(&kit, &[kit.join("mine/game.zip")]), 0);
        assert!(kit.join("mine/game.zip").is_file() && !kit.join("cmake-3.31.9").exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn finds_only_the_updaters_folders() {
        let dir = temp("updater");
        for name in ["NicoLauncher-0.4.12-updater-AbC123", "nicolauncher-0.4.13-updater-x"] {
            touch(&dir.join(name).join("NicoLauncher-0.4.13-installer.exe"));
        }
        touch(&dir.join("NicoLauncher-notes/x"));
        touch(&dir.join("Other-0.1-updater-x/x"));
        touch(&dir.join("NicoLauncher-0.4.1-updater-file"));
        assert_eq!(updater_leftovers(&dir, "NicoLauncher").len(), 2);
        remove_updater_leftovers(&dir, "NicoLauncher");
        assert!(updater_leftovers(&dir, "NicoLauncher").is_empty());
        assert!(dir.join("NicoLauncher-notes/x").is_file() && dir.join("Other-0.1-updater-x/x").is_file());
        assert!(dir.join("NicoLauncher-0.4.1-updater-file").is_file());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn uninstall_keeps_games_inside_the_settings_folder() {
        let dir = temp("uninstall");
        let places = Places {
            portable: None,
            config: dir.join("Roaming/NicoLauncher/config.json"),
            kit: dir.join("Local/NicoLauncher/kit"),
            webview: None,
        };
        touch(&places.kit.join("cmake-3.31.9/bin/cmake.exe"));
        let settings = dir.join("Roaming/NicoLauncher");
        touch(&settings.join("cache.json"));
        touch(&settings.join("art/icon-x.ico"));
        touch(&settings.join("Games/lostworld/LostWorld.exe"));
        let games = settings.join("Games");
        touch(&games.join("NicoLauncher-kit/python-3/python.exe"));
        fs::write(&places.config, format!(r#"{{"install_root": {:?}}}"#, games.to_string_lossy())).unwrap();
        assert_eq!(uninstall(&places, "NicoLauncher-test-nothing"), 0);
        assert!(!games.join("NicoLauncher-kit").exists(), "the kit next to the games goes too");
        assert!(!places.kit.exists() && dir.join("Local/NicoLauncher").is_dir(), "the install folder is the uninstaller's");
        assert!(!settings.join("config.json").exists() && !settings.join("cache.json").exists() && !settings.join("art").exists());
        assert!(games.join("lostworld/LostWorld.exe").is_file());

        // Settings that cannot be read: only the launcher's own files
        fs::write(&places.config, "{ damaged").unwrap();
        touch(&settings.join("art/cover.jpg"));
        assert_eq!(uninstall(&places, "NicoLauncher-test-nothing"), 0);
        assert!(!places.config.exists() && !settings.join("art").exists() && games.join("lostworld/LostWorld.exe").is_file());

        // Games installed in the settings folder itself, or around the kit
        for (root, game) in [(settings.clone(), settings.join("segarally2")), (dir.join("Local"), dir.join("Local/virtuacop2"))] {
            touch(&game.join("save/save.bin"));
            touch(&settings.join("art/cover.jpg"));
            touch(&settings.join("cache.json"));
            touch(&places.kit.join("ninja-1.13.1/ninja.exe"));
            fs::write(&places.config, format!(r#"{{"install_root": {:?}}}"#, root.to_string_lossy())).unwrap();
            assert_eq!(uninstall(&places, "NicoLauncher-test-nothing"), 0);
            assert!(game.join("save/save.bin").is_file(), "{}", game.display());
            assert!(!places.kit.exists() && !settings.join("art").exists() && !settings.join("cache.json").exists());
        }

        // A portable copy is never touched
        let portable = Places { portable: Some(dir.clone()), ..places.clone() };
        touch(&places.config);
        assert_eq!(uninstall(&portable, "NicoLauncher-test-nothing"), 0);
        assert!(places.config.exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
