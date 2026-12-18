#!/usr/bin/env bash
# Run under xvfb-run, without mounting FUSE or changing a real user's settings.
set -euo pipefail
export XDG_CONFIG_HOME="$(mktemp -d)"
export GDK_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1
profile="$XDG_CONFIG_HOME/NicoLauncher-linux-preview"
mkdir -p "$profile" smoke
# Synthetic returning user. No games, credentials or installer paths.
version=$(jq -r .version src-tauri/tauri.conf.json)
jq -n --arg v "$version" '{license_accepted:2,last_version:$v,language:"en"}' > "$profile/config.json"

"$1" --appimage-extract-and-run >smoke/startup.log 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; cat smoke/startup.log' EXIT
for i in $(seq 1 45); do
  kill -0 "$pid"
  if [[ -s "$profile/cache.json" ]]; then break; fi
  sleep 1
done
sleep 3
kill -0 "$pid"
import -window root smoke/library.png
# An empty window or a license prompt is not a successful catalogue launch.
tesseract smoke/library.png stdout --psm 11 | tee smoke/library.txt
grep -Eiq 'Linux preview|Browse games' smoke/library.txt
grep -Eiq 'Library|Biblioteca' smoke/library.txt
jq -e '(.launcher_news | length) > 0 and (.news.segarally2 | length) > 0' "$profile/cache.json"
jq '{launcher: (.launcher_news|length), games: (.news|map_values(length))}' "$profile/cache.json"
