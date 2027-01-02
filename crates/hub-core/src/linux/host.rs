//! Opens links and folders with the desktop's own programs.
//!
//! The AppImage sets LD_LIBRARY_PATH, PYTHONHOME and many more to its own
//! files, for itself. A browser started with them loads the AppImage's
//! libraries instead of the system's and may close without a word, so the
//! programs of the system are started without them.
use crate::{err, Result};
use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Set by the AppImage, or by Steam for the programs it starts, with values
/// that do not always name the AppImage's folder
const DROPPED: &[&str] = &[
    "APPDIR", "APPIMAGE", "APPIMAGE_GTK_THEME", "ARGV0", "OWD", "GTK_THEME", "LD_LIBRARY_PATH", "LD_PRELOAD",
    "PYTHONDONTWRITEBYTECODE", "GST_REGISTRY_REUSE_PLUGIN_SCANNER",
];

/// What to change in `env` for a program of the system: None removes a
/// variable. Nothing outside an AppImage.
fn changes(appdir: Option<&OsStr>, env: impl Iterator<Item = (OsString, OsString)>) -> Vec<(OsString, Option<OsString>)> {
    let Some(appdir) = appdir.filter(|d| !d.is_empty()).map(Path::new) else { return Vec::new() };
    let mut out = Vec::new();
    for (key, value) in env {
        if DROPPED.iter().any(|d| key == *d) {
            out.push((key, None));
            continue;
        }
        let parts: Vec<_> = std::env::split_paths(&value).collect();
        if !parts.iter().any(|p| p.starts_with(appdir)) {
            continue;
        }
        // A list (PATH, XDG_DATA_DIRS) keeps what the system had in it
        let rest: Vec<_> = parts.into_iter().filter(|p| !p.as_os_str().is_empty() && !p.starts_with(appdir)).collect();
        let rest = if rest.is_empty() { None } else { std::env::join_paths(rest).ok() };
        out.push((key, rest));
    }
    out
}

fn command(program: &OsStr) -> Command {
    let mut cmd = Command::new(program);
    for (key, value) in changes(std::env::var_os("APPDIR").as_deref(), std::env::vars_os()) {
        match value {
            Some(v) => cmd.env(key, v),
            None => cmd.env_remove(key),
        };
    }
    // The AppImage starts in its own folder, which goes away with it
    cmd.current_dir("/").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    cmd
}

/// Opens a web page or a folder with the program the desktop has for it
pub fn open(target: impl AsRef<OsStr>) -> Result<()> {
    run(command(OsStr::new("xdg-open")).arg(target), Duration::from_secs(3))
}

/// Starts `cmd` and waits a little for it to fail. Some desktops keep
/// xdg-open running for as long as the browser is: that is no failure
fn run(cmd: &mut Command, patience: Duration) -> Result<()> {
    let mut child = cmd.spawn().map_err(err("Cannot start xdg-open"))?;
    let start = Instant::now();
    while start.elapsed() < patience {
        match child.try_wait().map_err(err("Cannot follow xdg-open"))? {
            Some(status) if status.success() => return Ok(()),
            Some(status) => return Err(format!("xdg-open: {status}")),
            None => std::thread::sleep(Duration::from_millis(50)),
        }
    }
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(appdir: Option<&str>, env: &[(&str, &str)]) -> Vec<(String, Option<String>)> {
        changes(appdir.map(OsStr::new), env.iter().map(|(k, v)| (k.into(), v.into())))
            .into_iter()
            .map(|(k, v)| (k.into_string().unwrap(), v.map(|v| v.into_string().unwrap())))
            .collect()
    }

    #[test]
    fn the_system_programs_do_not_get_the_appimage_files() {
        let env = [
            ("PATH", "/tmp/.mount_x/usr/bin/:/usr/local/bin:/usr/bin"),
            ("XDG_DATA_DIRS", "/tmp/.mount_x//usr/share:/usr/share"),
            ("PYTHONHOME", "/tmp/.mount_x/usr/"),
            ("PYTHONPATH", "/tmp/.mount_x/usr/share/pyshared/:"),
            ("LD_LIBRARY_PATH", "/home/me/.steam/runtime/lib"),
            ("GTK_THEME", "Adwaita:dark"),
            ("HOME", "/home/me"),
            ("XDG_CURRENT_DESKTOP", "gamescope"),
            ("WAYLAND_DISPLAY", "wayland-0"),
        ];
        let some = |k: &str, v: &str| (k.to_string(), Some(v.to_string()));
        let none = |k: &str| (k.to_string(), None);
        assert_eq!(
            of(Some("/tmp/.mount_x"), &env),
            [
                some("PATH", "/usr/local/bin:/usr/bin"),
                some("XDG_DATA_DIRS", "/usr/share"),
                none("PYTHONHOME"),
                none("PYTHONPATH"),
                none("LD_LIBRARY_PATH"),
                none("GTK_THEME"),
            ]
        );
        assert!(of(None, &env).is_empty());
    }

    #[test]
    fn a_failed_opener_is_told_and_a_slow_one_is_not_waited_for() {
        let sh = |script: &str| run(Command::new("sh").args(["-c", script]), Duration::from_millis(500));
        assert!(sh("exit 0").is_ok());
        assert!(sh("exit 3").unwrap_err().contains('3'));
        assert!(sh("sleep 2").is_ok());
        assert!(run(&mut Command::new("/no/such/opener"), Duration::from_millis(100)).is_err());
    }
}
