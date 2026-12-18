#!/usr/bin/env bash
# Run under xvfb-run, without mounting FUSE or changing a real user's settings.
set -euo pipefail
export XDG_CONFIG_HOME="$(mktemp -d)"
export GDK_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1
profile="$XDG_CONFIG_HOME/NicoLauncher-linux-preview"
mkdir -p smoke
if [[ "${2:-}" == first ]]; then
  "$1" --appimage-extract-and-run >smoke/first-start.log 2>&1 &
  pid=$!
  trap 'kill "$pid" 2>/dev/null || true; cat smoke/first-start.log' EXIT
  for attempt in {1..12}; do
    sleep 2
    kill -0 "$pid"
    import -window root smoke/license.png
    convert smoke/license.png -resize 160% -colorspace Gray -negate png:- | tesseract stdin stdout --psm 11 > smoke/license.txt
    if grep -Eiq 'License agreement|Scroll to the end' smoke/license.txt; then
      cat smoke/license.txt
      exit 0
    fi
  done
  cat smoke/license.txt
  exit 1
fi

mkdir -p "$profile"
# Synthetic returning user. No games, credentials or installer paths.
version=$(jq -r .version src-tauri/tauri.conf.json)
jq --arg v "$version" '{license_accepted:2,last_version:$v,language:"en",
  seen_announcements:[.. | objects | .id? // empty]}' announcements.json > "$profile/config.json"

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
# An announcement may have been posted since checkout.
window=$(xdotool search --onlyvisible --name 'NicoLauncher' | head -n1 || true)
if [[ -n "$window" ]]; then
  timeout 5 xdotool windowfocus "$window" key Escape || true
  sleep 1
fi
import -window root smoke/library.png
# An empty window or a license prompt is not a successful catalogue launch.
convert smoke/library.png -resize 175% -colorspace Gray -negate smoke/ocr.png
tesseract smoke/ocr.png stdout --psm 11 | tee smoke/library.txt
grep -Eiq 'Linux preview|Browse games' smoke/library.txt
grep -Eiq 'Library|Biblioteca|Browse games|Not installed' smoke/library.txt
jq -e '(.launcher_news | length) > 0 and (.news.segarally2 | length) > 0' "$profile/cache.json"
jq '{launcher: (.launcher_news|length), games: (.news|map_values(length))}' "$profile/cache.json"
