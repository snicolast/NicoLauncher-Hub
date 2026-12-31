"""Embedded by hub-core. All archives are verified by build::fetch before use."""
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import zipfile


def run(*args):
    subprocess.run(args, check=True)


def unpack():
    for tool in ("llvm", "cmake", "zig"):
        archive = next(Path().glob(tool + ".tar.*"))
        with tarfile.open(archive) as f:
            f.extractall("unpack", filter="data")
        (folder,) = Path("unpack").iterdir()
        folder.rename(tool)
        Path("unpack").rmdir()
    with zipfile.ZipFile("ninja.zip") as z:
        Path("ninja").write_bytes(z.read("ninja"))
    Path("ninja").chmod(0o755)
    for tool in ("ninja", "cmake/bin/cmake", "zig/zig",
                 "llvm/bin/x86_64-w64-mingw32-clang",
                 "llvm/bin/x86_64-w64-mingw32-clang++",
                 "llvm/bin/x86_64-w64-mingw32-windres"):
        if not os.access(tool, os.X_OK):
            raise PermissionError(f"Not executable: {tool}")
        if not tool.endswith("windres"):
            run(Path.cwd() / tool, "version" if tool == "zig/zig" else "--version")


def cross_source(source, shadow, pc=False):
    # Substitute only the targets that run on the build machine.
    shadow.mkdir(parents=True, exist_ok=True)
    folders = ["third_party", "src", "cmake", "res", "textures"]
    if pc:
        # Speed Busters declares its tests unconditionally at configure time.
        folders.append("tests")
    for name in folders:
        target = source / name
        if name == "textures":
            target.mkdir(exist_ok=True)
        link = shadow / name
        if not link.is_symlink():
            link.symlink_to(target, target_is_directory=True)
        if link.resolve(strict=True) != target:
            raise ValueError(f"Unexpected source link: {link}")
    project = (source / "CMakeLists.txt").read_text()
    for target, first, last in (
        ("glslang-standalone", "add_subdirectory(third_party/glslang ", "\n"),
        ("m68kmake", "add_executable(m68kmake ", "add_custom_command(OUTPUT ${MUSASHI_GEN}"),
    ):
        if pc and target == "m68kmake":
            continue
        start = project.index(first)
        end = project.index(last, start)
        exe = "glslang" if target == "glslang-standalone" else target
        project = (project[:start] + f"add_executable({target} IMPORTED)\n"
                   + f'set_property(TARGET {target} PROPERTY IMPORTED_LOCATION '
                     f'"${{HOST_TOOLS}}/{exe}")\n' + project[end:])
    (shadow / "CMakeLists.txt").write_text(project)


def vc2_sound_tools(zig, host, target):
    # VC2's Windows configure already extracted the game's pinned NicoEngine.
    # Its sound recompiler needs all three Linux programs even on a machine
    # without a system compiler. Keep the host opcode table separate.
    engine = target / "_deps/nicoengine-src"
    musashi = engine / "third_party/musashi"
    tools = engine / "tools/model2"
    table = host / "musashi"
    table.mkdir(exist_ok=True)
    cc = [zig, "cc", "-target", "x86_64-linux-musl", "-O0"]
    run(*cc, musashi / "m68kmake.c", "-o", host / "m68kmake")
    run(host / "m68kmake", table, musashi / "m68k_in.c")
    run(*cc, "-I", musashi, tools / "m68k_dasm.c", musashi / "m68kdasm.c",
        "-lm", "-o", host / "m68k_dasm")
    run(*cc, "-I", musashi, "-I", table, tools / "m68k_ops.c",
        musashi / "m68kcpu.c", musashi / "softfloat/softfloat.c",
        "-lm", "-o", host / "m68k_ops")


def compile_game(kit, executable):
    game = Path(executable).stem
    root = Path.cwd()
    work = root / "build/linux"
    host = work / "host"
    shadow = work / "source"
    target = work / "win64"
    vc2 = game == "VirtuaCop2"
    pc = game == "SpeedBusters"
    # VC2 accepts a native build tree as HOST_TOOLS. Model 3 uses our
    # staging tree with imported targets for the two host programs.
    host_tools = host if vc2 else host / "bin"
    shader_bin = host / "third_party/glslang/StandAlone" if vc2 else host_tools
    llvm = kit / "llvm/bin"
    zig = kit / "zig/zig"
    cmake = kit / "cmake/bin/cmake"
    os.environ["PATH"] = os.pathsep.join(map(str, [kit, kit / "python/bin", llvm, "/usr/bin", "/bin"]))
    os.environ["ZIG_GLOBAL_CACHE_DIR"] = str(kit / "zig-cache")
    jobs = str(min(4, len(os.sched_getaffinity(0))))
    common = ["-G", "Ninja", f"-DCMAKE_MAKE_PROGRAM={kit}/ninja",
              "-DCMAKE_BUILD_TYPE=Release", f"-DCMAKE_AR={llvm}/llvm-ar",
              f"-DCMAKE_RANLIB={llvm}/llvm-ranlib"]
    print("Building Linux shader compiler" if pc else "Building Linux shader and opcode tools")
    run(cmake, "-S", "third_party/glslang", "-B", host, *common,
        f"-DPython3_EXECUTABLE={sys.executable}",
        f"-DCMAKE_C_COMPILER={zig};cc;-target;x86_64-linux-musl",
        f"-DCMAKE_CXX_COMPILER={zig};c++;-target;x86_64-linux-musl",
        # Zig's driver cannot pass CMake's --dependency-file to the linker.
        # Only the host generator needs this. Keep Ninja header depfiles.
        "-DCMAKE_LINK_DEPENDS_USE_LINKER=OFF", "-DCMAKE_CXX_LINKER_DEPFILE_SUPPORTED=FALSE",
        "-DCMAKE_CXX_FLAGS_RELEASE=-O0 -DNDEBUG", "-DENABLE_PCH=OFF",
        "-DENABLE_OPT=OFF", "-DENABLE_HLSL=OFF", "-DGLSLANG_TESTS=OFF",
        "-DGLSLANG_ENABLE_INSTALL=OFF", f"-DCMAKE_RUNTIME_OUTPUT_DIRECTORY={shader_bin}")
    run(cmake, "--build", host, "--parallel", jobs, "--target", "glslang-standalone")
    if vc2:
        source = root
        tests = "-DVC2_TESTS=OFF"
    elif pc:
        # Without the generated modules the project builds only a skeleton.
        for suffix in ("", "_menu", "_renderd3d5", "_wavx2bvr", "_apmp5bvr"):
            if not (shadow / "build/gen" / f"recomp{suffix}_files.cmake").is_file():
                raise ValueError(f"Missing generated Speed Busters module: recomp{suffix}")
        cross_source(root, shadow, pc=True)
        source = shadow
        tests = "-DCMAKE_CXX_SCAN_FOR_MODULES=OFF"
    else:
        run(zig, "cc", "-target", "x86_64-linux-musl", "-O0", "third_party/musashi/m68kmake.c",
            "-o", host_tools / "m68kmake")
        cross_source(root, shadow)
        source = shadow
        tests = "-DSWT_TESTS=OFF" if game == "StarWarsTrilogy" else "-DLW_TESTS=OFF"
    print("Configuring Windows x64")
    prefix = llvm / "x86_64-w64-mingw32"
    run(cmake, "-S", source, "-B", target, *common, "-DCMAKE_SYSTEM_NAME=Windows",
        "-DCMAKE_SYSTEM_PROCESSOR=x86_64", f"-DCMAKE_C_COMPILER={prefix}-clang",
        f"-DCMAKE_CXX_COMPILER={prefix}-clang++", f"-DCMAKE_RC_COMPILER={prefix}-windres",
        f"-DHOST_TOOLS={host_tools}", f"-DPython3_EXECUTABLE={sys.executable}", tests)
    if vc2:
        vc2_sound_tools(zig, host, target)
    print(f"Compiling {executable}")
    run(cmake, "--build", target, "--parallel", jobs, "--target", game)
    exe = target / executable
    verify_executable(exe)


def verify_executable(exe):
    with exe.open("rb") as f:
        if f.read(2) != b"MZ":
            raise ValueError("Missing executable header")
        f.seek(60)
        f.seek(int.from_bytes(f.read(4), "little"))
        if f.read(6) != b"PE\0\0\x64\x86":
            raise ValueError("Expected Windows x86-64")
    print(f"Verified PE x86-64 ({exe.stat().st_size} bytes)")


if __name__ == "__main__":
    if sys.argv[1] == "unpack":
        unpack()
    else:
        compile_game(Path(sys.argv[1]), sys.argv[2])
