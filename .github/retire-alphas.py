"""One-time migration after the first shared release. Never delete git refs."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

REPO = "snicolast/NicoLauncher-Hub"
TAG = "v0.4.32"
# Release and asset IDs pin this to the original six uploads only.
ALPHAS = {
    "linux-alpha-1": (501351837, 960396633),
    "linux-alpha-2": (501430581, 960711880),
    "linux-alpha-3": (504806984, 975429322),
    "linux-alpha-4": (504968146, 976240715),
    "linux-alpha-5": (505081444, 976793869),
    "linux-alpha-6": (505253442, 977564002),
}


def gh(*args):
    return subprocess.check_output(["gh", "api", *args])


def retire():
    if (os.environ.get("GITHUB_EVENT_NAME"), os.environ.get("GITHUB_REPOSITORY"),
            os.environ.get("GITHUB_REF")) != ("push", REPO, "refs/tags/" + TAG):
        raise SystemExit("Only the first shared release can retire the alphas")
    releases = f"repos/{REPO}/releases"
    latest = json.loads(gh(releases + "/latest"))
    if latest["tag_name"] != TAG or latest["prerelease"] or latest["draft"]:
        raise SystemExit("The first shared release is not the current public release")
    # Check every public download against the signed files from this run.
    # If GitHub has not propagated them yet, keep every alpha available.
    with tempfile.TemporaryDirectory() as tmp:
        for asset in Path("packages").iterdir():
            url = f"https://github.com/{REPO}/releases/latest/download/{asset.name}"
            copy = Path(tmp) / asset.name
            subprocess.run(["curl", "-fsSL", "--retry", "4", "--retry-all-errors",
                            "--max-time", "120", "-o", copy, url], check=True)
            if copy.read_bytes() != asset.read_bytes():
                raise SystemExit(f"The public download differs for {asset.name}")
    if len(list(Path("packages").iterdir())) != 7:
        raise SystemExit("Missing release assets")
    pending = []
    for tag, (release_id, asset_id) in ALPHAS.items():
        release = json.loads(gh(f"{releases}/{release_id}"))
        if (release["tag_name"] != tag or not release["prerelease"] or release["draft"]
                or [a["id"] for a in release["assets"]] != [asset_id]):
            raise SystemExit(f"Unexpected release or attachments for {tag}")
        pending.append((tag, release_id))
    for tag, release_id in pending:
        print(f"Retiring {tag}, keeping the tag")
        gh("--method", "DELETE", f"{releases}/{release_id}")


if __name__ == "__main__":
    retire()
