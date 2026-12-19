//! Experimental Linux install and build path for Nico SR2.
mod cross;
pub mod proton;
use crate::{
    build, config, err, project::State, registry::Registry, runner::Cancel, source, Result,
};
pub use cross::build_sr2;
use rustix::fs::{renameat_with, RenameFlags, CWD};
use std::fs;
use std::os::unix::fs::{symlink, MetadataExt};
use std::path::{Path, PathBuf};

pub const PILOT: &str = "segarally2";
const MARKER: &str = ".nico-linux-source";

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

pub fn prepared(dir: &Path) -> bool {
    !dir.is_symlink() && dir.join(MARKER).is_file() && dir.join(crate::manifest::FILE).is_file()
}

pub fn state(id: &str, dir: Option<&Path>, input: Option<&Path>) -> State {
    if id != PILOT || !dir.is_some_and(prepared) {
        State::NotInstalled
    } else if dir.is_some_and(proton::ready) {
        State::Ready
    } else if input.is_some_and(Path::is_file) {
        State::NeedsBuild
    } else {
        State::NeedsInput
    }
}

/// Validate the container only. Never extract, upload or copy a ROM.
pub fn check_input(id: &str, dir: &Path, path: &Path) -> Result<()> {
    if id != PILOT || !prepared(dir) {
        return Err("Download the Nico SR2 source first.".into());
    }
    if !path.is_absolute()
        || !path.is_file()
        || !path
            .extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("zip"))
    {
        return Err("Choose your own srally2.zip file.".into());
    }
    let file = fs::File::open(path).map_err(err("Cannot read the selected file"))?;
    let zip = zip::ZipArchive::new(file).map_err(err("Cannot read this ZIP archive"))?;
    if zip.is_empty() {
        return Err("The ZIP archive is empty.".into());
    }
    Ok(())
}

pub fn install(id: &str, dest: &Path, cancel: &Cancel, log: &mut dyn FnMut(&str)) -> Result<()> {
    if id != PILOT || !dest.ends_with(PILOT) {
        return Err("Only Nico SR2 source download is available on Linux.".into());
    }
    let root = writable_root(dest.parent().ok_or("Missing games folder.")?)?;
    if dest != root.join(PILOT) || dest.is_symlink() {
        return Err("Choose the games folder again. The path has changed.".into());
    }
    if prepared(dest) {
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
    // A refresh of the online catalogue cannot redirect the pilot download.
    let registry = Registry::bundled();
    let project = registry.find(PILOT).ok_or("Missing SR2 catalogue entry.")?;
    if cancel.was_asked() {
        return Err("Cancelled.".into());
    }
    // Temporary files live on the destination filesystem in a private directory.
    let work = tempfile::Builder::new()
        .prefix(".nico-sr2-")
        .tempdir_in(&root)
        .map_err(err("Cannot create the source workspace"))?;
    let stage = work.path().join(PILOT);
    source::install(project, &stage, cancel, log)?;
    let manifest = build::manifest_in(&stage)?.ok_or("Missing hub.toml in the download.")?;
    if Some(&manifest.exe) != project.exe.as_ref() || manifest.input.is_none() {
        return Err("The downloaded manifest does not match Nico SR2.".into());
    }
    fs::write(stage.join(MARKER), b"segarally2\n").map_err(err("Cannot mark the source folder"))?;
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
pub fn shortcut(dir: &Path, desktop: &Path) -> Result<()> {
    if !prepared(dir) || !desktop.is_dir() {
        return Err("The source folder or desktop is unavailable.".into());
    }
    let link = desktop.join("Nico SR2 (Linux)");
    if fs::read_link(&link).as_deref().ok() == Some(dir) {
        return Ok(());
    }
    symlink(dir, link).map_err(err("Cannot create the desktop shortcut"))
}

/// Compare executable file identity, not the command line or a game name.
/// An umu process is tracked by its locked log, not the Wine loader name.
pub fn running(exe: &Path) -> bool {
    if exe.ends_with(proton::EXE) && exe.parent().is_some_and(proton::active) {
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

    #[test]
    fn protected_destinations_and_cancel_leave_existing_files_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let dest = root.join(PILOT);
        assert!(writable_root(Path::new("relative")).is_err());
        assert!(writable_root(Path::new("/proc")).is_err());
        let cancel = Cancel::new();
        assert!(install("lostworld", &dest, &cancel, &mut |_| {}).is_err());
        cancel.cancel();
        assert!(install(PILOT, &dest, &cancel, &mut |_| {}).is_err());
        assert!(!dest.exists());
        symlink(&root, &dest).unwrap();
        assert!(install(PILOT, &dest, &Cancel::new(), &mut |_| {}).is_err());
        fs::remove_file(&dest).unwrap();
        fs::create_dir(&dest).unwrap();
        fs::write(dest.join("user"), "keep").unwrap();
        assert!(install(PILOT, &dest, &Cancel::new(), &mut |_| {}).is_err());
        assert_eq!(fs::read_to_string(dest.join("user")).unwrap(), "keep");
        assert_eq!(state(PILOT, Some(&dest), None), State::NotInstalled);
    }

    #[test]
    fn native_process_detection_is_specific_to_the_installed_copy() {
        let tmp = tempfile::tempdir().unwrap();
        let exe = tmp.path().join("program");
        fs::copy("/bin/sleep", &exe).unwrap();
        let mut child = std::process::Command::new(&exe).arg("20").spawn().unwrap();
        let detected = running(&exe);
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(detected);
        assert!(!running(&exe));
    }

    #[test]
    fn cancelled_build_leaves_the_previous_executable_and_zip_intact() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join(PILOT);
        let kit = tmp.path().join("kit");
        fs::create_dir(&dir).unwrap();
        for file in [MARKER, crate::manifest::FILE, "SegaRally2.exe"] {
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
        let result = build_sr2(&dir, &input, &kit, &cancel, &mut |_| {
            panic!("unexpected work")
        });
        assert_eq!(result.unwrap_err(), "Cancelled.");
        assert_eq!(fs::read(&input).unwrap(), bytes);
        assert_eq!(fs::read(dir.join("SegaRally2.exe")).unwrap(), b"keep");
        assert!(!kit.exists());
    }

    #[test]
    #[ignore = "downloads public SR2 source, build tools and dependencies, then tests the link with no ROM"]
    fn source_to_rom_and_restart() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().join("Nico Games Ã¡");
        fs::create_dir(&root).unwrap();
        let root = writable_root(&root).unwrap();
        let dir = root.join(PILOT);
        assert!(disk::free_space(&dir).unwrap() > 0);
        assert!(disk::same_drive(&root, &dir));
        assert!(disk::drive_of(&dir).is_some());
        install(PILOT, &dir, &Cancel::new(), &mut |line| println!("{line}")).unwrap();
        assert_eq!(state(PILOT, Some(&dir), None), State::NeedsInput);
        assert!(dir.join("save/update/version.txt").is_file());
        assert!(!dir.join("SegaRally2.exe").exists());
        assert!(!dir.join("build").exists());
        assert!(disk::folder_size(&dir) > 0);
        install(PILOT, &dir, &Cancel::new(), &mut |_| {
            panic!("download repeated")
        })
        .unwrap();
        shortcut(&dir, &root).unwrap();
        shortcut(&dir, &root).unwrap();
        assert_eq!(fs::read_link(root.join("Nico SR2 (Linux)")).unwrap(), dir);
        let input = root.join("fixture.zip");
        fs::write(&input, "invalid").unwrap();
        assert!(check_input(PILOT, &dir, &input).is_err());
        let mut zip = zip::ZipWriter::new(fs::File::create(&input).unwrap());
        zip.start_file("test.txt", zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(b"launcher test only").unwrap();
        zip.finish().unwrap();
        check_input(PILOT, &dir, &input).unwrap();
        let before = fs::read(&input).unwrap();
        let settings = root.join("config.json");
        let mut config = Config {
            base: root.clone(),
            install_root: Some(root.clone()),
            language: Some("es".into()),
            pinned: Some(vec![PILOT.into()]),
            ..Config::default()
        };
        let file = art::save(
            &config.art_dir(),
            PILOT,
            art::Kind::Cover,
            include_bytes!("../../../src-tauri/icons/128x128.png"),
        )
        .unwrap();
        let pc = config.projects.entry(PILOT.into()).or_default();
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
                PILOT,
                loaded.project_dir(PILOT).as_deref(),
                loaded.input(PILOT).as_deref(),
            )
        };
        assert_eq!(current(), State::NeedsBuild);
        assert_eq!(before, fs::read(&input).unwrap());
        cross::smoke(&dir, &input, dir.parent().unwrap());
        assert_eq!(before, fs::read(&input).unwrap());
        fs::remove_file(input).unwrap();
        assert_eq!(current(), State::NeedsInput);
    }
}
