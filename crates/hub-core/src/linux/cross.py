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


def cross_source(source, shadow):
    # Only substitute the two targets that run on the build machine.
    shadow.mkdir(parents=True, exist_ok=True)
    for name in ("third_party", "src", "cmake", "res", "textures"):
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
        start = project.index(first)
        end = project.index(last, start)
        exe = "glslang" if target == "glslang-standalone" else target
        project = (project[:start] + f"add_executable({target} IMPORTED)\n"
                   + f'set_property(TARGET {target} PROPERTY IMPORTED_LOCATION '
                     f'"${{HOST_TOOLS}}/{exe}")\n' + project[end:])
    (shadow / "CMakeLists.txt").write_text(project)


def compile_game(kit, executable):
    game = Path(executable).stem
    root = Path.cwd()
    work = root / "build/linux"
    host = work / "host"
    shadow = work / "source"
    target = work / "win64"
    llvm = kit / "llvm/bin"
    zig = kit / "zig/zig"
    cmake = kit / "cmake/bin/cmake"
    os.environ["PATH"] = os.pathsep.join(map(str, [kit, kit / "python/bin", llvm, "/usr/bin", "/bin"]))
    os.environ["ZIG_GLOBAL_CACHE_DIR"] = str(kit / "zig-cache")
    jobs = str(min(4, len(os.sched_getaffinity(0))))
    common = ["-G", "Ninja", f"-DCMAKE_MAKE_PROGRAM={kit}/ninja",
              "-DCMAKE_BUILD_TYPE=Release", f"-DCMAKE_AR={llvm}/llvm-ar",
              f"-DCMAKE_RANLIB={llvm}/llvm-ranlib"]
    print("Building Linux shader and opcode tools")
    run(cmake, "-S", "third_party/glslang", "-B", host, *common,
        f"-DPython3_EXECUTABLE={sys.executable}",
        f"-DCMAKE_C_COMPILER={zig};cc;-target;x86_64-linux-musl",
        f"-DCMAKE_CXX_COMPILER={zig};c++;-target;x86_64-linux-musl",
        # Zig's driver cannot pass CMake's --dependency-file to the linker.
        # Only the host generator needs this. Keep Ninja header depfiles.
        "-DCMAKE_LINK_DEPENDS_USE_LINKER=OFF", "-DCMAKE_CXX_LINKER_DEPFILE_SUPPORTED=FALSE",
        "-DCMAKE_CXX_FLAGS_RELEASE=-O0 -DNDEBUG", "-DENABLE_PCH=OFF",
        "-DENABLE_OPT=OFF", "-DENABLE_HLSL=OFF", "-DGLSLANG_TESTS=OFF",
        "-DGLSLANG_ENABLE_INSTALL=OFF", f"-DCMAKE_RUNTIME_OUTPUT_DIRECTORY={host}/bin")
    run(cmake, "--build", host, "--parallel", jobs, "--target", "glslang-standalone")
    run(zig, "cc", "-target", "x86_64-linux-musl", "-O0", "third_party/musashi/m68kmake.c",
        "-o", host / "bin/m68kmake")
    cross_source(root, shadow)
    print("Configuring Windows x64")
    prefix = llvm / "x86_64-w64-mingw32"
    # The staging tree only contains files needed to build the game.
    # Leave out each project's own unit tests and their test-only sources.
    # Both SR2 and TLW call their option LW_TESTS.
    tests = "-DSWT_TESTS=OFF" if game == "StarWarsTrilogy" else "-DLW_TESTS=OFF"
    run(cmake, "-S", shadow, "-B", target, *common, "-DCMAKE_SYSTEM_NAME=Windows",
        "-DCMAKE_SYSTEM_PROCESSOR=x86_64", f"-DCMAKE_C_COMPILER={prefix}-clang",
        f"-DCMAKE_CXX_COMPILER={prefix}-clang++", f"-DCMAKE_RC_COMPILER={prefix}-windres",
        f"-DHOST_TOOLS={host}/bin", tests)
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
