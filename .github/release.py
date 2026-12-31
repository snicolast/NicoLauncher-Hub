"""Build the one update feed from the three exact files that will be published."""
import base64
import datetime
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import tomllib

PACKAGES = {
    "windows-x86_64": "NicoLauncher-setup.exe",
    "windows-x86_64-portable": "NicoLauncher-portable.zip",
    "linux-x86_64": "NicoLauncher-Linux-x86_64.AppImage",
}


def version():
    cargo = tomllib.loads(Path("Cargo.toml").read_text("utf-8"))
    number = cargo["workspace"]["package"]["version"]
    if number != json.loads(Path("src-tauri/tauri.conf.json").read_text("utf-8"))["version"]:
        raise SystemExit("Cargo and Tauri versions differ")
    if os.environ["GITHUB_EVENT_NAME"] == "push" and os.environ["GITHUB_REF"] != f"refs/tags/v{number}":
        raise SystemExit(f"Expected tag v{number}")
    return number


def make_feed(folder, public_key):
    number = version()
    url = "https://github.com/" + os.environ["GITHUB_REPOSITORY"] + "/releases"
    expected = {file + suffix for file in PACKAGES.values() for suffix in ("", ".sig")}
    if {p.name for p in folder.iterdir()} != expected:
        raise SystemExit("Expected exactly the installer, portable zip, AppImage and three signatures")
    platforms = {}
    with tempfile.TemporaryDirectory() as tmp:
        pub = Path(tmp) / "public.key"
        pub.write_bytes(base64.b64decode(public_key.strip(), validate=True))
        for platform, name in PACKAGES.items():
            binary = folder / name
            with binary.open("rb") as stream:
                header = stream.read(20)
            if platform == "linux-x86_64":
                if header[:5] != b"\x7fELF\x02" or header[8:11] != b"AI\x02" or header[18:20] != b"\x3e\x00":
                    raise SystemExit("Expected an x86_64 AppImage")
            elif not header.startswith(b"PK" if name.endswith(".zip") else b"MZ"):
                raise SystemExit(f"Invalid Windows package {name}")
            signature = (folder / (name + ".sig")).read_text("utf-8").strip()
            sig = Path(tmp) / "signature"
            sig.write_bytes(base64.b64decode(signature, validate=True))
            subprocess.run(["minisign", "-Vm", binary, "-p", pub, "-x", sig], check=True)
            platforms[platform] = {
                "signature": signature,
                "url": f"{url}/download/v{number}/{name}",
            }
    return {
        "version": number,
        "notes": f"See {url}/tag/v{number}",
        "pub_date": datetime.datetime.now(datetime.UTC).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "platforms": platforms,
    }


if __name__ == "__main__":
    if sys.argv[1:] == ["version"]:
        print(version())
    elif sys.argv[1:] == ["feed"]:
        if os.environ["GITHUB_EVENT_NAME"] == "pull_request":
            key = (Path(os.environ["RUNNER_TEMP"]) / "test.key.pub").read_text("utf-8")
        else:
            key = json.loads(Path("src-tauri/tauri.conf.json").read_text("utf-8"))["plugins"]["updater"]["pubkey"]
        assets = Path("packages")
        manifest = make_feed(assets, key)
        (assets / "latest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
        print(f"Verified {manifest['version']} for {', '.join(manifest['platforms'])}")
    else:
        raise SystemExit("Use version or feed")
