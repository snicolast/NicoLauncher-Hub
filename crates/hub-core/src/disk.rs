//! How much room the games take: what a folder holds now, and how much is
//! free on the drive it is (or will be) on. Shown on a game's page before it
//! is installed and after, and in Settings.

use std::fs;
use std::path::{Path, PathBuf};
#[cfg(not(target_os = "linux"))]
use std::path::{Component, Prefix};

/// What the files under `dir` add up to, in bytes. Links and junctions are
/// not followed (what they point at is not this folder's), and what cannot
/// be read is left out rather than stopping the count.
pub fn folder_size(dir: &Path) -> u64 {
    let mut total = 0u64;
    let mut todo: Vec<PathBuf> = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        let Ok(entries) = fs::read_dir(&d) else { continue };
        for entry in entries.flatten() {
            let Ok(meta) = fs::symlink_metadata(entry.path()) else { continue };
            let kind = meta.file_type();
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                todo.push(entry.path());
            } else {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

/// The drive a path is on, as Windows names it: `D:`, or `\\server\share`
/// for a network folder. None elsewhere.
#[cfg(not(target_os = "linux"))]
pub fn drive_of(path: &Path) -> Option<String> {
    match path.components().next()? {
        Component::Prefix(p) => Some(match p.kind() {
            Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => format!("{}:", (letter as char).to_ascii_uppercase()),
            Prefix::UNC(server, share) | Prefix::VerbatimUNC(server, share) => {
                format!(r"\\{}\{}", server.to_string_lossy(), share.to_string_lossy())
            }
            _ => p.as_os_str().to_string_lossy().into_owned(),
        }),
        _ => None,
    }
}

/// The nearest folder of `path` that exists: a game not installed yet has
/// no folder, but the drive it will go on does.
fn existing(path: &Path) -> Option<&Path> {
    path.ancestors().find(|p| !p.as_os_str().is_empty() && p.is_dir())
}

/// Bytes this user can still write on the drive of `path` (quotas counted).
#[cfg(windows)]
pub fn free_space(path: &Path) -> Option<u64> {
    use windows::core::HSTRING;
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let dir = existing(path)?;
    let mut free = 0u64;
    unsafe { GetDiskFreeSpaceExW(&HSTRING::from(dir), Some(&mut free), None, None) }.ok()?;
    Some(free)
}

#[cfg(target_os = "linux")]
pub fn free_space(path: &Path) -> Option<u64> {
    let stats = rustix::fs::statvfs(existing(path)?).ok()?;
    stats.f_bavail.checked_mul(stats.f_frsize)
}

/// Report the mount point, including when the game directory doesn't exist yet.
#[cfg(target_os = "linux")]
pub fn drive_of(path: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let dir = existing(path)?.canonicalize().ok()?;
    let dev = fs::metadata(&dir).ok()?.dev();
    let mut mount = dir.as_path();
    while let Some(parent) = mount.parent() {
        if fs::metadata(parent).ok()?.dev() != dev {
            break;
        }
        mount = parent;
    }
    Some(mount.display().to_string())
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn free_space(path: &Path) -> Option<u64> {
    // The launcher installs on Windows only; elsewhere the count is skipped
    let _ = existing(path)?;
    None
}

/// Two paths on the same drive share its free space.
pub fn same_drive(a: &Path, b: &Path) -> bool {
    match (drive_of(a), drive_of(b)) {
        #[cfg(target_os = "linux")]
        (Some(x), Some(y)) => x == y,
        #[cfg(not(target_os = "linux"))]
        (Some(x), Some(y)) => x.eq_ignore_ascii_case(&y),
        // Without drive letters (tests, other systems): one disk
        (None, None) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_up_every_file_below() {
        let dir = std::env::temp_dir().join(format!("nl-disk-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("a/b")).unwrap();
        fs::write(dir.join("one.bin"), vec![0u8; 1000]).unwrap();
        fs::write(dir.join("a/two.bin"), vec![0u8; 200]).unwrap();
        fs::write(dir.join("a/b/three.bin"), vec![0u8; 30]).unwrap();
        assert_eq!(folder_size(&dir), 1230);
        assert_eq!(folder_size(&dir.join("missing")), 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_folder_still_to_come_is_measured_where_it_will_be() {
        let base = std::env::temp_dir();
        assert_eq!(existing(&base.join("nl-not-there/game")), Some(base.as_path()));
    }

    #[cfg(windows)]
    #[test]
    fn names_the_drive() {
        assert_eq!(drive_of(Path::new(r"d:\Games\Nico SWT")).as_deref(), Some("D:"));
        assert_eq!(drive_of(Path::new(r"\\nas\games\swt")).as_deref(), Some(r"\\nas\games"));
        assert!(same_drive(Path::new(r"C:\a"), Path::new(r"c:\b")));
        assert!(!same_drive(Path::new(r"C:\a"), Path::new(r"D:\a")));
        assert!(free_space(Path::new(r"C:\surely\not\there")).is_some());
    }
}
