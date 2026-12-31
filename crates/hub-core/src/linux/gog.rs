//! The GOG installation stays external. Python reads it on Linux while the
//! port needs a Windows path to the same data on every launch.
use super::*;
use std::io::Write;

pub(super) const ID: &str = "speedbusters";
pub(super) const EXE: &str = "SpeedBusters.exe";
pub(super) const MODULES: &[&str] = &[
    EXE,
    "CPA/DLL/menu.dll",
    "RenderD3D5.dll",
    "CPA/DLL/WAVx2BVR.dll",
    "CPA/DLL/APMP5BVR.dll",
];
const POINTER: &str = "game.path";

// GOG installations extracted on Linux can differ in case. Prefer exact
// matches, and don't pick a random file when two names differ only by case.
fn locate(root: &Path, name: &str) -> Result<PathBuf> {
    let mut path = root.to_owned();
    for part in name.split('/') {
        let exact = path.join(part);
        if exact.exists() {
            path = exact;
            continue;
        }
        let mut matches = fs::read_dir(&path)
            .map_err(err("Cannot read the GOG installation"))?
            .flatten()
            .filter(|e| {
                e.file_name()
                    .eq_ignore_ascii_case(std::ffi::OsStr::new(part))
            });
        path = matches
            .next()
            .ok_or_else(|| format!("Missing {name} in the GOG installation."))?
            .path();
        if matches.next().is_some() {
            return Err(format!(
                "Ambiguous file name in the GOG installation: {name}"
            ));
        }
    }
    Ok(path)
}

fn validate(dir: &Path, root: &Path) -> Result<()> {
    if !root.is_absolute()
        || root.starts_with(dir)
        || dir.starts_with(root)
        || !root
            .to_str()
            .is_some_and(|s| !s.contains([':', '\\', '\n', '\r', '"']))
    {
        return Err("Choose a separate GOG installation in a folder accessible to Proton.".into());
    }
    if !locate(root, "DataBin")?.is_dir() {
        return Err("The GOG installation needs its DataBin folder.".into());
    }
    for name in MODULES {
        if !locate(root, name)?.is_file() {
            return Err(format!("Missing {name} in the GOG installation."));
        }
    }
    Ok(())
}

pub(super) fn folder(dir: &Path, input: &Path) -> Result<PathBuf> {
    if !input.is_absolute()
        || !input.is_file()
        || !input
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case(std::ffi::OsStr::new(EXE)))
    {
        return Err("Choose SpeedBusters.exe from your installed GOG edition.".into());
    }
    let root = input
        .parent()
        .unwrap()
        .canonicalize()
        .map_err(err("Cannot open the GOG folder"))?;
    validate(dir, &root)?;
    if locate(&root, EXE)?.canonicalize().ok() != input.canonicalize().ok() {
        return Err("Choose the original SpeedBusters.exe in the GOG folder.".into());
    }
    Ok(root)
}

#[cfg(test)]
pub(super) fn fixture(root: &Path) -> PathBuf {
    // A single RET in a minimal x86 image. Exercise all five translations
    // and the full link in CI without game code, assets or a runnable game.
    let mut image = [0u8; 1024];
    image[..2].copy_from_slice(b"MZ");
    image[60] = 64;
    image[64..72].copy_from_slice(b"PE\0\0\x4c\x01\x01\0");
    image[84] = 224;
    image[88..90].copy_from_slice(&0x10bu16.to_le_bytes());
    image[104..108].copy_from_slice(&0x1000u32.to_le_bytes());
    image[116..120].copy_from_slice(&0x400000u32.to_le_bytes());
    image[312..317].copy_from_slice(b".text");
    for (i, value) in [1u32, 0x1000, 512, 512].iter().enumerate() {
        image[320 + 4 * i..324 + 4 * i].copy_from_slice(&value.to_le_bytes());
    }
    image[512] = 0xc3;
    fs::create_dir_all(root.join("databin")).unwrap();
    fs::create_dir_all(root.join("cpa/dll")).unwrap();
    for name in MODULES {
        fs::write(root.join(name.to_lowercase()), image).unwrap();
    }
    root.join(EXE.to_lowercase())
}

// Give the unmodified tools their expected spelling without copying game
// files or renaming anything in the player's installation.
pub(super) fn tool_view(root: &Path) -> Result<tempfile::TempDir> {
    let view = tempfile::tempdir().map_err(err("Cannot stage GOG paths"))?;
    for &name in MODULES.iter().chain(["DataBin", "video/Video.dll"].iter()) {
        let path = match locate(root, name) {
            Ok(p) => p,
            Err(_) if name == "video/Video.dll" => continue, // optional in tools/game.py
            Err(e) => return Err(e),
        };
        let link = view.path().join(name);
        fs::create_dir_all(link.parent().unwrap()).map_err(err("Cannot stage GOG paths"))?;
        symlink(path, link).map_err(err("Cannot link GOG files for the build"))?;
    }
    Ok(view)
}

pub(super) fn installed(dir: &Path) -> Result<PathBuf> {
    let pointer = dir.join(POINTER);
    if pointer.is_symlink() || !pointer.is_file() {
        return Err("Select the GOG edition and build Nico SB first.".into());
    }
    let text = fs::read_to_string(pointer).map_err(err("Cannot read game.path"))?;
    let path = text
        .trim_end_matches(['\r', '\n'])
        .strip_prefix("Z:")
        .ok_or("Rebuild Nico SB with your GOG installation.")?;
    let root = PathBuf::from(path.replace('\\', "/"));
    validate(dir, &root)?;
    Ok(root)
}

// Only commit the new pointer after a successful build. If replacing the
// executable fails, keep the previous installation usable.
pub(super) fn place(dir: &Path, exe: &Path, root: &Path) -> Result<()> {
    validate(dir, root)?;
    let pointer = dir.join(POINTER);
    let mut next = tempfile::NamedTempFile::new_in(dir).map_err(err("Cannot stage game.path"))?;
    writeln!(next, "Z:{}", root.to_string_lossy().replace('/', "\\"))
        .map_err(err("Cannot write game.path"))?;
    let previous = if pointer
        .try_exists()
        .map_err(err("Cannot check game.path"))?
    {
        if pointer.is_symlink() || !pointer.is_file() {
            return Err("Unexpected game.path in the launcher folder.".into());
        }
        Some(fs::read(&pointer).map_err(err("Cannot back up game.path"))?)
    } else {
        None
    };
    next.persist(&pointer)
        .map_err(err("Cannot replace game.path"))?;
    if let Err(e) = fs::rename(exe, dir.join(EXE)) {
        match previous {
            Some(data) => fs::write(pointer, data),
            None => fs::remove_file(pointer),
        }
        .map_err(err("Could not restore game.path"))?;
        return Err(format!("Cannot place SpeedBusters.exe: {e}"));
    }
    Ok(())
}
