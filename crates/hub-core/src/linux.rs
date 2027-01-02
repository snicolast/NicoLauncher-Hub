//! Linux install, update and build path for supported games.
mod cross;
mod gog;
pub mod host;
pub mod proton;
use crate::{
    build, config, err, project::State, registry::Registry, runner::Cancel, source, Result,
};
pub use cross::{build_game, update_game};
use rustix::fs::{renameat_with, RenameFlags, CWD};
use std::fs;
use std::os::unix::fs::{symlink, MetadataExt};
use std::path::{Path, PathBuf};

// Keep executable names and Proton identities independent of the online catalogue.
// Keep each existing marker, kit path, GAMEID and prefix across preview upgrades.
struct Game {
    id: &'static str,
    exe: &'static str,
    game_id: &'static str,
}

const GAMES: &[Game] = &[
    Game {
        id: "segarally2",
        exe: "SegaRally2.exe",
        game_id: "umu-nico-sr2",
    },
    Game {
        id: "lostworld",
        exe: "LostWorld.exe",
        game_id: "umu-nico-tlw",
    },
    Game {
        id: "swtrilogy",
        exe: "StarWarsTrilogy.exe",
        game_id: "umu-nico-swt",
    },
    Game {
        id: "virtuacop2",
        exe: "VirtuaCop2.exe",
        game_id: "umu-nico-vc2",
    },
    Game {
        id: gog::ID,
        exe: gog::EXE,
        game_id: "umu-nico-sb",
    },
];

fn game(id: &str) -> Result<&'static Game> {
    GAMES
        .iter()
        .find(|g| g.id == id)
        .ok_or_else(|| "Game unavailable in this Linux beta.".into())
}

pub fn supported(id: &str) -> bool {
    game(id).is_ok()
}

impl Game {
    fn manifest(&self, dir: &Path) -> Result<crate::manifest::Manifest> {
        let m = build::manifest_in(dir)?.ok_or("Missing hub.toml.")?;
        if m.exe != self.exe || !m.input.as_ref().is_some_and(|i| !i.done_when.is_empty()) {
            return Err(format!("Invalid game manifest for {}.", self.id));
        }
        Ok(m)
    }
}

const MARKER: &str = ".nico-linux-source";

// A user's game folder may contain links to other volumes. Updates only
// write regular files inside the managed tree, never through those links.
fn check_path(root: &Path, relative: &Path) -> Result<()> {
    let mut path = root.to_owned();
    for part in relative.components() {
        let std::path::Component::Normal(name) = part else {
            return Err("Invalid game update path.".into());
        };
        path.push(name);
        if path.is_symlink() {
            return Err(format!(
                "Cannot update through a symbolic link: {}",
                path.display()
            ));
        }
    }
    Ok(())
}

pub(crate) fn check_update<'a>(
    project: &crate::registry::Project,
    dir: &Path,
    src: &Path,
    files: impl IntoIterator<Item = &'a (String, String)>,
) -> Result<()> {
    let g = game(&project.id)?;
    if !prepared(g.id, dir) || dir.join(".git").exists() {
        return Err("Choose a managed game installation.".into());
    }
    g.manifest(src)?;
    let state = project
        .update_state
        .as_deref()
        .ok_or("Missing update record path.")?;
    for (name, _) in files {
        let path = Path::new(name);
        if [
            MARKER,
            ".nico-proton",
            ".git",
            "game.path",
            g.exe,
            state,
            "out/update_backup",
        ]
        .iter()
        .any(|item| path.starts_with(item))
        {
            return Err(format!("Unexpected game update file: {name}"));
        }
        check_path(dir, path)?;
    }
    check_path(dir, Path::new("out/update_backup"))
}

pub fn writable_root(dir: &Path) -> Result<PathBuf> {
    if !dir.is_absolute() || !dir.is_dir() {
        return Err("Choose an existing games folder.".into());
    }
    let root = dir
        .canonicalize()
        .map_err(err("Cannot open the games folder"))?;
    if let Some(problem) = config::folder_problem(&root) {
        return Err(problem);
    }
    tempfile::Builder::new()
        .prefix(".nico-write-")
        .tempdir_in(&root)
        .map_err(err("Cannot write to the games folder"))?;
    Ok(root)
}

pub fn prepared(id: &str, dir: &Path) -> bool {
    supported(id)
        && dir.ends_with(id)
        && !dir.is_symlink()
        && !dir.join(MARKER).is_symlink()
        && fs::read_to_string(dir.join(MARKER)).is_ok_and(|s| s.trim() == id)
        && dir.join(crate::manifest::FILE).is_file()
}

pub fn state(id: &str, dir: Option<&Path>, input: Option<&Path>) -> State {
    let Some(dir) = dir.filter(|d| prepared(id, d)) else {
        return State::NotInstalled;
    };
    if id == gog::ID {
        let Some(folder) = input.and_then(|p| gog::folder(dir, p).ok()) else {
            return State::NeedsInput;
        };
        // A changed installation must be checked and rebuilt before Play.
        if gog::installed(dir).ok().as_ref() != Some(&folder) {
            return State::NeedsBuild;
        }
    }
    if game(id).is_ok_and(|g| proton::ready(g, dir)) {
        State::Ready
    } else if input.is_some_and(Path::is_file) {
        State::NeedsBuild
    } else {
        State::NeedsInput
    }
}

/// Check the selected input locally before the build starts.
pub fn check_input(id: &str, dir: &Path, path: &Path) -> Result<()> {
    if !prepared(id, dir) {
        return Err("Download the game source first.".into());
    }
    if id == gog::ID {
        return gog::folder(dir, path).map(|_| ());
    }
    if !path.is_absolute()
        || !path.is_file()
        || !path
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("zip"))
    {
        return Err("Choose your own game ZIP file.".into());
    }
    let file = fs::File::open(path).map_err(err("Cannot read the selected file"))?;
    let zip = zip::ZipArchive::new(file).map_err(err("Cannot read this ZIP archive"))?;
    if zip.is_empty() {
        return Err("The ZIP archive is empty.".into());
    }
    Ok(())
}

pub fn install(id: &str, dest: &Path, cancel: &Cancel, log: &mut dyn FnMut(&str)) -> Result<()> {
    let g = game(id)?;
    if !dest.ends_with(id) {
        return Err("Wrong destination for this game.".into());
    }
    let root = writable_root(dest.parent().ok_or("Missing games folder.")?)?;
    if dest != root.join(id) || dest.is_symlink() {
        return Err("Choose the games folder again. The path has changed.".into());
    }
    if prepared(id, dest) {
        return Ok(());
    }
    if dest
        .try_exists()
        .map_err(err("Cannot check the destination"))?
    {
        return Err(format!(
            "{} already exists. Choose another games folder.",
            dest.display()
        ));
    }
    // A refresh of the online catalogue cannot redirect these downloads.
    let registry = Registry::bundled();
    let project = registry.find(id).ok_or("Missing game catalogue entry.")?;
    if cancel.was_asked() {
        return Err("Cancelled.".into());
    }
    // Temporary files live on the destination filesystem in a private directory.
    let work = tempfile::Builder::new()
        .prefix(".nico-source-")
        .tempdir_in(&root)
        .map_err(err("Cannot create the source workspace"))?;
    let stage = work.path().join(id);
    source::install(project, &stage, cancel, log)?;
    let manifest = g.manifest(&stage)?;
    if Some(&manifest.exe) != project.exe.as_ref() {
        return Err("The downloaded manifest does not match the catalogue.".into());
    }
    fs::write(stage.join(MARKER), format!("{id}\n"))
        .map_err(err("Cannot mark the source folder"))?;
    if cancel.was_asked() {
        return Err("Cancelled.".into());
    }
    // Never replace an existing folder, even when two launchers install concurrently.
    renameat_with(CWD, &stage, CWD, dest, RenameFlags::NOREPLACE).map_err(err(
        "Cannot place the downloaded source in the games folder",
    ))?;
    log(&format!("Source ready in {}", dest.display()));
    Ok(())
}

/// A folder shortcut remains useful before there is a playable build.
pub fn shortcut(id: &str, dir: &Path, desktop: &Path) -> Result<()> {
    if !prepared(id, dir) || !desktop.is_dir() {
        return Err("The source folder or desktop is unavailable.".into());
    }
    let registry = Registry::bundled();
    let project = registry.find(id).ok_or("Missing game catalogue entry.")?;
    let link = desktop.join(format!("{} (Linux)", project.name));
    if fs::read_link(&link).as_deref().ok() == Some(dir) {
        return Ok(());
    }
    symlink(dir, link).map_err(err("Cannot create the desktop shortcut"))
}

/// Compare executable file identity, not the command line or a game name.
/// An umu process is tracked by its locked log, not the Wine loader name.
pub fn running(exe: &Path) -> bool {
    if GAMES.iter().any(|g| exe.ends_with(g.exe)) && exe.parent().is_some_and(proton::active) {
        return true;
    }
    let Ok(target) = exe.metadata() else {
        return false;
    };
    let Ok(procs) = fs::read_dir("/proc") else {
        return false;
    };
    procs
        .flatten()
        .filter(|p| {
            p.file_name()
                .as_encoded_bytes()
                .iter()
                .all(u8::is_ascii_digit)
        })
        .any(|p| {
            fs::metadata(p.path().join("exe"))
                .is_ok_and(|f| (f.dev(), f.ino()) == (target.dev(), target.ino()))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{art, config::Config, disk};
    use std::io::Write;
    const SR2: &str = "segarally2";

    #[test]
    fn protected_destinations_and_cancel_leave_existing_files_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let dest = root.join(SR2);
        assert!(writable_root(Path::new("relative")).is_err());
        assert!(writable_root(Path::new("/proc")).is_err());
        let cancel = Cancel::new();
        assert!(install("lostworld", &dest, &cancel, &mut |_| {}).is_err());
        cancel.cancel();
        assert!(install(SR2, &dest, &cancel, &mut |_| {}).is_err());
        assert!(!dest.exists());
        symlink(&root, &dest).unwrap();
        assert!(install(SR2, &dest, &Cancel::new(), &mut |_| {}).is_err());
        fs::remove_file(&dest).unwrap();
        fs::create_dir(&dest).unwrap();
        fs::write(dest.join("user"), "keep").unwrap();
        assert!(install(SR2, &dest, &Cancel::new(), &mut |_| {}).is_err());
        assert_eq!(fs::read_to_string(dest.join("user")).unwrap(), "keep");
        assert_eq!(state(SR2, Some(&dest), None), State::NotInstalled);
    }

    #[test]
    fn native_process_detection_is_specific_to_the_installed_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let exe = tmp.path().join("program");
        fs::copy("/bin/sleep", &exe).unwrap();
        // Busy while a process that a parallel test is starting still holds the
        // copy open for writing
        let mut child = loop {
            match std::process::Command::new(&exe).arg("20").spawn() {
                Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy => std::thread::yield_now(),
                other => break other.unwrap(),
            }
        };
        let detected = running(&exe);
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(detected);
        assert!(!running(&exe));
    }

    #[test]
    fn cancelled_build_leaves_the_previous_executable_and_zip_intact() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join(SR2);
        let kit = tmp.path().join("kit");
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join(MARKER), "segarally2\n").unwrap();
        for file in [crate::manifest::FILE, "SegaRally2.exe"] {
            fs::write(dir.join(file), "keep").unwrap();
        }
        let input = tmp.path().join("fixture.zip");
        let mut zip = zip::ZipWriter::new(fs::File::create(&input).unwrap());
        zip.start_file("test", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.finish().unwrap();
        let bytes = fs::read(&input).unwrap();
        let cancel = Cancel::new();
        cancel.cancel();
        let result = build_game(SR2, &dir, &input, &kit, &cancel, &mut |_| {
            panic!("unexpected work")
        });
        assert_eq!(result.unwrap_err(), "Cancelled.");
        assert_eq!(fs::read(&input).unwrap(), bytes);
        assert_eq!(fs::read(dir.join("SegaRally2.exe")).unwrap(), b"keep");
        assert!(!kit.exists());
    }

    #[test]
    #[ignore = "downloads public game sources, build tools and dependencies, then tests the link with no ROM"]
    fn source_to_rom_and_restart() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("Nico Games Ã¡");
        fs::create_dir(&root).unwrap();
        let root = writable_root(&root).unwrap();
        // Exercise the newest addition first, before repeating the older builds.
        for g in GAMES.iter().rev() {
            check_project(g, root.clone());
        }
    }

    fn check_project(g: &Game, root: PathBuf) {
        let id = g.id;
        println!("Testing {id}");
        let dir = root.join(id);
        assert!(disk::free_space(&dir).unwrap() > 0);
        assert!(disk::same_drive(&root, &dir));
        assert!(disk::drive_of(&dir).is_some());
        install(id, &dir, &Cancel::new(), &mut |line| println!("{line}")).unwrap();
        assert_eq!(state(id, Some(&dir), None), State::NeedsInput);
        let registry = Registry::bundled();
        let project = registry.find(id).unwrap();
        let update = dir.join(project.update_state.as_ref().unwrap());
        assert!(update.join("version.txt").is_file());
        assert!(update.join("manifest.txt").is_file());
        assert!(!dir.join(g.exe).exists());
        assert!(!dir.join("build").exists());
        assert!(disk::folder_size(&dir) > 0);
        install(id, &dir, &Cancel::new(), &mut |_| {
            panic!("download repeated")
        })
        .unwrap();
        shortcut(id, &dir, &root).unwrap();
        shortcut(id, &dir, &root).unwrap();
        assert_eq!(
            fs::read_link(root.join(format!("{} (Linux)", project.name))).unwrap(),
            dir
        );
        let input = if id == gog::ID {
            gog::fixture(&root.join("GOG Games/Speed Busters"))
        } else {
            let input = root.join("fixture.zip");
            fs::write(&input, "invalid").unwrap();
            assert!(check_input(id, &dir, &input).is_err());
            let mut zip = zip::ZipWriter::new(fs::File::create(&input).unwrap());
            zip.start_file("test.txt", zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(b"launcher test only").unwrap();
            zip.finish().unwrap();
            input
        };
        check_input(id, &dir, &input).unwrap();
        let before = fs::read(&input).unwrap();
        let settings = root.join("config.json");
        let mut config = Config {
            base: root.clone(),
            install_root: Some(root.clone()),
            language: Some("es".into()),
            pinned: Some(vec![id.into()]),
            ..Config::default()
        };
        let file = art::save(
            &config.art_dir(),
            id,
            art::Kind::Cover,
            include_bytes!("../../../src-tauri/icons/128x128.png"),
        )
        .unwrap();
        let pc = config.projects.entry(id.into()).or_default();
        pc.input = Some(input.clone());
        pc.cover = Some(art::Art {
            file: file.clone(),
            focus: [50, 50],
            clear: false,
        });
        config.save(&settings).unwrap();
        let mut loaded = Config::load(&settings).unwrap();
        loaded.base = root;
        assert_eq!(loaded, config);
        assert!(loaded.art_dir().join(file).is_file());
        let current = || {
            state(
                id,
                loaded.project_dir(id).as_deref(),
                loaded.input(id).as_deref(),
            )
        };
        assert_eq!(current(), State::NeedsBuild);
        assert_eq!(before, fs::read(&input).unwrap());
        cross::smoke(g, &dir, &input, dir.parent().unwrap());
        assert_eq!(before, fs::read(&input).unwrap());
        fs::remove_file(input).unwrap();
        assert_eq!(current(), State::NeedsInput);
    }
}
