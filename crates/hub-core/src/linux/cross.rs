//! Linux host tools, Windows x64 target. Only synthetic game inputs in CI.
use super::*;
use crate::{manifest::Fetch, runner, update};
use std::process::Command;

const KIT: &str = include_str!("../../../../kit-linux.json");
const DRIVER: &str = include_str!("cross.py");
const PYTHON: &str = "python/bin/python3";
const STAGED_GEN: &str = "build/linux/source/build/gen";
const VC2_GEN: &str = "build/gen";

struct Job<'a> {
    cancel: &'a Cancel,
    log: &'a mut dyn FnMut(&str),
}

// -E and -s only protect the initial interpreter. CMake and Ninja invoke
// Python again without those flags and inherit the driver's environment.
fn isolate_python(cmd: &mut Command) {
    cmd.env_remove("PYTHONHOME")
        .env_remove("PYTHONPATH")
        .env_remove("NICOENGINE_DIR")
        .env_remove("SPB_GAME_DIR")
        .env_remove("LIBCAPSTONE_PATH")
        .env("PYTHONNOUSERSITE", "1");
}

impl Job<'_> {
    fn run(&mut self, cwd: &Path, kit: &Path, args: &[&std::ffi::OsStr]) -> Result<()> {
        self.python(cwd, kit, args, None)
    }

    fn python(
        &mut self,
        cwd: &Path,
        kit: &Path,
        args: &[&std::ffi::OsStr],
        gog: Option<&Path>,
    ) -> Result<()> {
        if self.cancel.was_asked() {
            return Err("Cancelled.".into());
        }
        let mut cmd = Command::new(kit.join(PYTHON));
        // Do not pass the AppImage's library search path to the compilers.
        cmd.current_dir(cwd)
            .args(["-E", "-s", "-B", "-u"])
            .args(args)
            .env_remove("LD_LIBRARY_PATH")
            .env_remove("LD_PRELOAD")
            .env("PATH", "/usr/bin:/bin");
        isolate_python(&mut cmd);
        if let Some(path) = gog {
            cmd.env("SPB_GAME_DIR", path);
        }
        let code = runner::run(cmd, self.cancel, self.log).map_err(err(
            "Cannot run Linux build tools. Check execute permissions",
        ))?;
        if code == 0 && !self.cancel.was_asked() {
            Ok(())
        } else {
            Err(format!(
                "Linux build stopped (exit {code}). See the log above."
            ))
        }
    }

    fn kit(&mut self, root: &Path) -> Result<PathBuf> {
        if !cfg!(target_arch = "x86_64") {
            return Err("This beta requires x86-64 Linux.".into());
        }
        let tools: Vec<Fetch> = serde_json::from_str(KIT).map_err(err("Invalid Linux kit"))?;
        let dest = root.join(format!(
            "linux-{}",
            &build::sha256_of_bytes(KIT.as_bytes())[..16]
        ));
        if !dest.is_symlink()
            && fs::read_to_string(dest.join(".complete")).as_deref().ok() == Some(KIT)
        {
            return Ok(dest);
        }
        fs::create_dir_all(root).map_err(err("Cannot create the Linux kit folder"))?;
        let tmp = tempfile::Builder::new()
            .prefix(".nico-kit-")
            .tempdir_in(root)
            .map_err(err("Cannot stage the Linux kit"))?;
        let stage = tmp.path();
        for tool in &tools {
            build::fetch(tool, stage, self.cancel, self.log)?;
        }
        (self.log)("Extracting verified Linux build tools");
        let archive =
            fs::File::open(stage.join("python.tar.gz")).map_err(err("Cannot read Python"))?;
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(std::io::BufReader::new(
            archive,
        )));
        tar.unpack(stage).map_err(err("Cannot extract Python"))?;
        self.run(
            stage,
            stage,
            &[
                "-I".as_ref(),
                "-c".as_ref(),
                DRIVER.as_ref(),
                "unpack".as_ref(),
            ],
        )?;
        for tool in &tools {
            fs::remove_file(stage.join(&tool.to)).map_err(err("Cannot remove tool archive"))?;
        }
        fs::write(stage.join(".complete"), KIT).map_err(err("Cannot mark the Linux kit"))?;
        renameat_with(CWD, stage, CWD, &dest, RenameFlags::NOREPLACE)
            .map_err(err("Cannot install the Linux kit"))?;
        Ok(dest)
    }

    fn translate_sb(&mut self, dir: &Path, kit: &Path, view: &Path) -> Result<()> {
        // The translator runs on Linux even though the game targets Windows.
        // Keep this wheel local to SB so the arcade kit cache stays valid.
        let wheel = Fetch {
            name: "Capstone 5.0.9 for Linux".into(),
            url: "https://files.pythonhosted.org/packages/d1/39/17747862222bb062e86b501f1f148d5ff589b77908b080d30f7f085cbfb7/capstone-5.0.9-py3-none-manylinux_2_17_x86_64.manylinux2014_x86_64.whl".into(),
            sha256: "273fd8d747d2e35c88f91450be51a603ecfaafb00d96d9f315dcb8689c86193e".into(),
            to: "third_party/downloads/capstone-5.0.9-linux-x86_64.whl".into(),
        };
        build::fetch(&wheel, dir, self.cancel, self.log)?;
        self.run(
            dir,
            kit,
            &["-I", "-m", "zipfile", "-e", &wheel.to, "build/pylib"].map(std::ffi::OsStr::new),
        )?;
        for &module in gog::MODULES {
            (self.log)(&format!("Translating {module}"));
            let mut args = vec!["tools/x86recomp.py", STAGED_GEN, "all", "--split"];
            if module != gog::EXE {
                args.extend(["--module", module]);
            }
            self.python(
                dir,
                kit,
                &args
                    .into_iter()
                    .map(std::ffi::OsStr::new)
                    .collect::<Vec<_>>(),
                Some(view),
            )?;
        }
        Ok(())
    }

    fn compile(&mut self, g: &Game, dir: &Path, kit: &Path) -> Result<PathBuf> {
        self.run(
            dir,
            kit,
            &[
                "-I".as_ref(),
                "-c".as_ref(),
                DRIVER.as_ref(),
                kit.as_os_str(),
                g.exe.as_ref(),
            ],
        )?;
        Ok(dir.join("build/linux/win64").join(g.exe))
    }
}

pub fn build_game(
    id: &str,
    dir: &Path,
    input: &Path,
    root: &Path,
    cancel: &Cancel,
    log: &mut dyn FnMut(&str),
) -> Result<()> {
    run_build(game(id)?, dir, input, root, cancel, log, false)
}

/// Keep the same exclusive guard from the source check to the final rename.
/// A failed rebuild leaves the last executable in place and can be retried.
pub fn update_game(
    id: &str,
    dir: &Path,
    input: &Path,
    root: &Path,
    cancel: &Cancel,
    log: &mut dyn FnMut(&str),
) -> Result<()> {
    run_build(game(id)?, dir, input, root, cancel, log, true)
}

fn run_build(
    g: &Game,
    dir: &Path,
    input: &Path,
    root: &Path,
    cancel: &Cancel,
    log: &mut dyn FnMut(&str),
    refresh: bool,
) -> Result<()> {
    let id = g.id;
    check_input(id, dir, input)?;
    if cancel.was_asked() {
        return Err("Cancelled.".into());
    }
    if dir.canonicalize().as_deref().ok() != Some(dir) {
        return Err("Choose the original game folder.".into());
    }
    let _guard = super::proton::exclusive(g, dir)?;
    let registry = Registry::bundled();
    let project = registry.find(id).ok_or("Missing game catalogue entry.")?;
    if dir.join(".git").exists() || project.exe.as_deref() != Some(g.exe) {
        return Err("Choose a managed game installation.".into());
    }
    let state = project
        .update_state
        .as_deref()
        .ok_or("Missing update record path.")?;
    for name in ["version.txt", "built.txt", "manifest.txt"] {
        check_path(dir, &Path::new(state).join(name))?;
    }
    if refresh {
        let outcome = update::update(project, dir, false, cancel, log)?;
        if cancel.was_asked() {
            return Err("Cancelled.".into());
        }
        if matches!(outcome, update::Outcome::UpToDate { .. })
            && super::proton::ready(g, dir)
            && !update::rebuild_pending(project, dir)
        {
            return Ok(());
        }
        log("Rebuilding...");
    }
    let manifest = g.manifest(dir)?;
    let req = &manifest.requires;
    if req.msvc
        || req
            .kit
            .iter()
            .any(|k| !matches!(k.as_str(), "llvm-mingw" | "cmake" | "ninja" | "python"))
        || req
            .python
            .as_ref()
            .is_some_and(|v| !crate::requirements::at_least("3.12.16", v))
        || req
            .cmake
            .as_ref()
            .is_some_and(|v| !crate::requirements::at_least("3.31.9", v))
    {
        return Err("This game needs tools not available in the Linux kit.".into());
    }
    let mut job = Job { cancel, log };
    let kit = job.kit(root)?;
    let original = (id == gog::ID)
        .then(|| gog::folder(dir, input))
        .transpose()?;
    // Shared tools run directly from the pinned NicoEngine archive.
    // Resolve the game's own verified dependencies before any Python step.
    for dep in &manifest.fetches {
        if original.is_some() && dep.name == "capstone" {
            if !dep.to.ends_with("/capstone-5.0.9-py3-none-win_amd64.whl") {
                return Err(
                    "This Speed Busters version needs a different Capstone package.".into(),
                );
            }
            continue;
        }
        build::fetch(dep, dir, job.cancel, job.log)?;
    }
    if let Some(folder) = original.as_deref() {
        (job.log)("Checking the installed GOG edition of Speed Busters");
        let view = gog::tool_view(folder)?;
        // --set would overwrite a working game.path before validating the EXE.
        job.run(
            dir,
            &kit,
            &[
                "tools/game.py".as_ref(),
                "--check".as_ref(),
                "--game-dir".as_ref(),
                view.path().as_os_str(),
            ],
        )?;
        job.translate_sb(dir, &kit, view.path())?;
    } else {
        (job.log)("Extracting the ROM");
        job.run(
            dir,
            &kit,
            &[
                "tools/romtool.py".as_ref(),
                input.as_os_str(),
                "data".as_ref(),
            ],
        )?;
        for (name, args) in generators(g) {
            (job.log)(name);
            job.run(dir, &kit, &args.map(std::ffi::OsStr::new))?;
        }
    }
    let exe = job.compile(g, dir, &kit)?;
    if job.cancel.was_asked() {
        return Err("Cancelled.".into());
    }
    if let Some(folder) = original {
        gog::place(dir, &exe, &folder)?;
    } else {
        fs::rename(exe, dir.join(g.exe)).map_err(err("Cannot place the game executable"))?;
    }
    if let Err(e) = update::record_built(project, dir) {
        (job.log)(&format!("Warning: {e}"));
    }
    (job.log)(&format!("{} built. Use Play to start with umu-run.", g.exe));
    Ok(())
}

// Only run the known generators, never arbitrary commands from a manifest.
fn generators(g: &Game) -> &'static [(&'static str, [&'static str; 3])] {
    if g.id == "virtuacop2" {
        &[
            (
                "Recompiling the geometry program",
                ["tools/recomp_tgp.py", "data/program.bin", "build/gen_tgp"],
            ),
            (
                "Recompiling the i960 code",
                ["tools/recomp.py", "data/program.bin", VC2_GEN],
            ),
        ]
    } else {
        &[(
            "Recompiling the PowerPC code",
            ["tools/recomp.py", "data/crom.bin", STAGED_GEN],
        )]
    }
}

#[cfg(test)]
pub(super) fn smoke(g: &Game, dir: &Path, input: &Path, root: &Path) {
    let cancel = Cancel::new();
    let mut log = |line: &str| println!("{line}");
    let kit_root = root.join("Linux kit");
    let mut job = Job {
        cancel: &cancel,
        log: &mut log,
    };
    let kit = job.kit(&kit_root).unwrap();
    assert_eq!(job.kit(&kit_root).unwrap(), kit);
    // Exercise the same FindPython3 probe as glslang with a broken Python
    // environment. Keep these settings local to the child, even in tests.
    let probe = root.join("find-python.cmake");
    fs::write(
        &probe,
        r#"if(DEFINED ENV{PYTHONPATH} OR NOT "$ENV{PYTHONNOUSERSITE}" STREQUAL "1")
    message(FATAL_ERROR "Host Python paths leaked into the build")
endif()
find_package(Python3 REQUIRED COMPONENTS Interpreter)
"#,
    )
    .unwrap();
    let mut cmake = Command::new(kit.join("cmake/bin/cmake"));
    cmake
        .current_dir(root)
        .env("PYTHONHOME", root.join("invalid-home"))
        .env("PYTHONPATH", root.join("invalid-path"))
        .env("PYTHONNOUSERSITE", "")
        .arg(format!(
            "-DPython3_EXECUTABLE={}",
            kit.join(PYTHON).display()
        ))
        .arg("-P")
        .arg(&probe);
    isolate_python(&mut cmake);
    assert!(cmake.status().unwrap().success());

    // The real validators must reject synthetic input. Only this test builds
    // with the placeholders, inside a temporary directory.
    let error = build_game(g.id, dir, input, &kit_root, &cancel, &mut log).unwrap_err();
    assert!(error.contains("exit 1"), "{error}");
    if matches!(g.id, "lostworld" | "swtrilogy" | "virtuacop2") {
        assert!(g
            .manifest(dir)
            .unwrap()
            .fetches
            .iter()
            .any(|d| d.name == "NicoEngine" && dir.join(&d.to).is_file()));
    }
    assert!(!dir.join(g.exe).exists());
    if g.id == gog::ID {
        assert!(!dir.join("game.path").exists());
        let view = gog::tool_view(input.parent().unwrap()).unwrap();
        let mut job = Job {
            cancel: &cancel,
            log: &mut log,
        };
        job.translate_sb(dir, &kit, view.path()).unwrap();
    } else if g.id == "virtuacop2" {
        let generated = dir.join(VC2_GEN);
        fs::create_dir_all(&generated).unwrap();
        fs::copy(
            dir.join("tests/no_rom/files.cmake"),
            generated.join("files.cmake"),
        )
        .unwrap();
    } else {
        model3_fixture(dir);
    }
    let exe = Job {
        cancel: &cancel,
        log: &mut log,
    }
    .compile(g, dir, &kit)
    .unwrap();
    assert!(exe.is_file());
    assert!(!dir.join(g.exe).exists());
}

#[cfg(test)]
fn model3_fixture(dir: &Path) {
    let generated = dir.join(STAGED_GEN);
    fs::create_dir_all(&generated).unwrap();
    fs::write(
        generated.join("files.cmake"),
        "set(GEN_SOURCES ${GEN_DIR}/table.cpp)\n",
    )
    .unwrap();
    fs::write(
        generated.join("fns.h"),
        r#"#pragma once
#include "ppc_rt.h"
#include "game_hooks.h"
void fn_FFF00100(Ctx&);
struct FnEntry { uint32_t addr; void (*fn)(Ctx&); };
extern const FnEntry g_fn_table[];
extern const int g_fn_count;
"#,
    )
    .unwrap();
    fs::write(
        generated.join("table.cpp"),
        r#"#include "fns.h"
void fn_FFF00100(Ctx&) {}
const FnEntry g_fn_table[] = {{0xfff00100u, fn_FFF00100}};
const int g_fn_count = 1;
"#,
    )
    .unwrap();
}
