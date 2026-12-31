#!/usr/bin/env bash
# Run under xvfb-run, without mounting FUSE or changing a real user's settings.
set -euo pipefail
export XDG_CONFIG_HOME="${3:-$(mktemp -d)}"
mode="${2:-library}"
export GDK_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 WEBKIT_DISABLE_DMABUF_RENDERER=1
profile="$XDG_CONFIG_HOME/NicoLauncher-linux-preview"
mkdir -p smoke
if [[ "$mode" == pilot || "$mode" == restart || "$mode" == play ]]; then
  # The actual desktop shortcut in the GTK sidebar provides a stable way
  # to pick an existing directory, even with a path containing spaces.
  export HOME="$XDG_CONFIG_HOME/Nico Games"
  mkdir -p "$HOME"
  if [[ "$mode" != play ]]; then openbox --sm-disable >"smoke/wm-$mode.log" 2>&1 & fi
  sleep 1
fi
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
if [[ "$mode" != restart && "$mode" != play ]]; then
  # Synthetic returning user. No games, credentials or installer paths.
  version=$(jq -r .version src-tauri/tauri.conf.json)
  mkdir -p "$profile/art"
  cp src-tauri/icons/128x128.png "$profile/art/segarally2-cover-1-0.png"
  jq --arg v "$version" '{license_accepted:2,last_version:$v,language:"en",
    order:["segarally2","lostworld","swtrilogy","virtuacop2","speedbusters"],pinned:["segarally2"],projects:{segarally2:{cover:{file:"segarally2-cover-1-0.png"}}},
    seen_announcements:[.. | objects | .id? // empty]}' announcements.json > "$profile/config.json"
fi

# Reproduce a missing YouTube feed on a profile without a cached video.
# Simulate an unreachable network for the final process only.
if [[ "$mode" == play ]]; then
  jq '.latest_video = null' "$profile/cache.json" > "$profile/offline.json"
  mv "$profile/offline.json" "$profile/cache.json"
  # Compare the same audio pipeline outside and inside the AppImage.
  GST_REGISTRY="$HOME/host-registry.bin" /usr/bin/gst-launch-1.0 -q \
    audiotestsrc num-buffers=12 ! audioconvert ! audioresample ! fakesink
  echo "GStreamer host OK"
  export PATH="$HOME/.local/bin:$PATH"
  export ALL_PROXY=http://127.0.0.1:1
fi
"$1" --appimage-extract-and-run > "smoke/$mode.log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true; cat "smoke/$mode.log"' EXIT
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
# Open a game through the same search field and primary action as a player.
open_game() {
  [[ -n "$window" ]] || { echo 'Missing launcher window'; return 1; }
  xdotool windowfocus "$window" key ctrl+k
  sleep .5
  xdotool key ctrl+a
  xdotool type --delay 100 "${1:-sr2}"
  sleep .5
  xdotool key Return
  sleep 2
}
capture() {
  import -window root "smoke/$1.png"
  convert "smoke/$1.png" -resize 200% -colorspace Gray -negate png:- |
    tesseract stdin stdout --psm 11 tsv > "smoke/$1.tsv"
  awk -F '\t' '$1==5 {print $12}' "smoke/$1.tsv" | paste -sd' ' - | tee "smoke/$1.txt"
}
if [[ "$mode" == play ]]; then
  capture featured
  grep -Eiq 'Featured video|2.player|split screen|59 updates' smoke/featured.txt
  jq -e '.latest_video == null' "$profile/cache.json"
  open_game
  capture proton
  grep -Eiq 'umu-run|first launch|Steam runtime|Proton' smoke/proton.txt
  test ! -e "$HOME/segarally2/.nico-proton"
  # OCR often reads only the help text. Find a solid blue row inside the
  # Play button in the left half of the banner, away from its white label.
  read -r x y < <(python3 - <<'PY'
import subprocess
img = 'smoke/proton.png'
w, h = map(int, subprocess.check_output(['identify', '-format', '%w %h', img]).split())
pixels = subprocess.check_output(['convert', img, '-depth', '8', 'rgb:-'])
best = (0, 0, 0)
for y in range(h // 5, 2 * h // 3):
    length = 0
    for x in range(w // 6, w // 2):
        i = (w * y + x) * 3
        r, g, b = pixels[i:i+3]
        length = length + 1 if 38 <= r <= 78 and 90 <= g <= 140 and b >= 226 else 0
        best = max(best, (length, x - length // 2, y))
assert best[0] >= 65, best
print(*best[1:])
PY
)
  echo "Clicking Play at $x $y"
  xdotool mousemove "$x" "$y" sleep .2 click 1
  log="$HOME/segarally2/.nico-proton/last-run.log"
  for attempt in {1..30}; do
    if grep -q '^GStreamer child OK$' "$log" 2>/dev/null; then break; fi
    sleep .5
  done
  cat "$log"
  grep -q '^GStreamer child OK$' "$log"
  if grep -Eiq 'symbol lookup error|external plugin loader failed' "$log"; then exit 1; fi
  sha256sum -c "$XDG_CONFIG_HOME/fixture.sha256"
  exit 0
fi
if [[ "$mode" == restart ]]; then
  for game in sb tlw swt vc2; do
    open_game "$game"
    capture "$game"
    grep -Eiq 'Download source|Build runs locally|umu-run' "smoke/$game.txt"
    if [[ "$game" == sb ]]; then
      grep -Eiq 'Speed Busters|Nico SB|SpeedBusters.exe' smoke/sb.txt
    fi
  done
  open_game sr2
  capture restart
  # The status sits on the game's artwork and is unreliable to OCR. This
  # build-specific note is only shown after the user has selected a ZIP.
  grep -Eiq 'Build downloads the tools|extracts your ZIP locally' smoke/restart.txt
  sha256sum -c "$XDG_CONFIG_HOME/fixture.sha256"
  test ! -e "$HOME/segarally2/SegaRally2.exe"
  test ! -e "$HOME/segarally2/build"
  jq -e --arg path "$HOME/fixture.zip" '
      .projects.segarally2.input == $path and .language == "en"
      and .pinned == ["segarally2"]
      and .projects.segarally2.cover.file == "segarally2-cover-1-0.png"' "$profile/config.json"
  cmp src-tauri/icons/128x128.png "$profile/art/segarally2-cover-1-0.png"
  # A minimal header in this temporary profile lets the real AppImage show
  # Play without packaging a game or starting a Proton download.
  xdotool windowactivate --sync "$window" key alt+F4
  sleep 2
  kill "$pid" 2>/dev/null || true
  wait "$pid" || true
  trap - EXIT
  mkdir -p "$HOME/segarally2/data" "$HOME/.local/bin"
  touch "$HOME/segarally2/data/"{crom,drive_program}.bin
  # Exercise the packaged launcher and the host GStreamer scanner, without
  # downloading Proton, opening an audio device or executing a game.
  cat > "$HOME/.local/bin/umu-run" <<'SH'
#!/bin/bash
set -eu
test "$1" = "$PWD/SegaRally2.exe"
test "$WINEPREFIX" = "$PWD/.nico-proton/prefix"
for key in GST_PLUGIN_SCANNER_1_0 GST_PTP_HELPER_1_0 GST_PLUGIN_PATH_1_0 \
           GST_PLUGIN_SYSTEM_PATH_1_0 GST_REGISTRY_REUSE_PLUGIN_SCANNER \
           GST_PLUGIN_SCANNER GST_PTP_HELPER GST_PLUGIN_PATH GST_PLUGIN_SYSTEM_PATH \
           GST_REGISTRY GST_REGISTRY_1_0; do
  if [[ -v $key ]]; then echo "Inherited $key"; exit 1; fi
done
export GST_REGISTRY="$PWD/.nico-proton/test-registry.bin"
export GST_DEBUG=2 GST_DEBUG_NO_COLOR=1
/usr/bin/gst-launch-1.0 -q audiotestsrc num-buffers=12 ! audioconvert ! audioresample ! fakesink
echo "GStreamer child OK"
SH
  chmod +x "$HOME/.local/bin/umu-run"
  python3 - "$HOME/segarally2/SegaRally2.exe" <<'PY'
import pathlib, sys
pathlib.Path(sys.argv[1]).write_bytes(b"MZ" + bytes(58) + (64).to_bytes(4,"little") + b"PE\0\0\x64\x86")
PY
  bash "$0" "$1" play "$XDG_CONFIG_HOME"
  exit 0
fi
import -window root smoke/library.png
# An empty window or a license prompt is not a successful catalogue launch.
convert smoke/library.png -resize 175% -colorspace Gray -negate smoke/ocr.png
tesseract smoke/ocr.png stdout --psm 11 | tee smoke/library.txt
grep -Eiq 'Linux preview|Browse games' smoke/library.txt
grep -Eiq 'Library|Biblioteca|Browse games|Not installed' smoke/library.txt
jq -e '(.launcher_news | length) > 0 and (.news.segarally2 | length) > 0' "$profile/cache.json"
jq '{launcher: (.launcher_news|length), games: (.news|map_values(length))}' "$profile/cache.json"

if [[ "$mode" != pilot ]]; then exit 0; fi

# Focus the native GTK dialog and confirm the selection with the mouse.
choose_path() {
  local dialog="" id
  for i in {1..20}; do
    for id in $(xdotool search --onlyvisible --name '.*' || true); do
      if xprop -id "$id" _NET_WM_WINDOW_TYPE 2>/dev/null | grep -q '_DIALOG'; then
        dialog="$id"
        break 2
      fi
    done
    sleep .3
  done
  import -window root "smoke/$2.png"
  if [[ -z "$dialog" ]]; then
    echo "Missing $2 dialog"
    xwininfo -root -tree
    return 1
  fi
  sleep 1
  echo "Selecting $1"
  xdotool windowactivate --sync "$dialog" key --clearmodifiers alt+Home
  sleep 1
  if [[ -f "$1" ]]; then
    # The only visible file in this private home directory is the test ZIP.
    # Use a clipboard paste so completion cannot eat any part of the path.
    printf %s "$1" | xclip -selection clipboard
    xdotool key --clearmodifiers ctrl+l
    sleep .4
    xdotool key ctrl+a ctrl+v
    sleep .8
  fi
  capture "$2-path"
  for action in confirm enter confirm; do
    if ! xdotool search --onlyvisible --name '.*' | grep -qx "$dialog"; then return 0; fi
    if [[ "$action" == confirm ]]; then
      local width height
      width=$(xdotool getwindowgeometry --shell "$dialog" | sed -n 's/^WIDTH=//p')
      height=$(xdotool getwindowgeometry --shell "$dialog" | sed -n 's/^HEIGHT=//p')
      echo "Confirming $2 in GTK dialog $width x $height"
      xdotool mousemove --window "$dialog" "$((width-48))" "$((height-24))" sleep .2 click 1
    else
      if [[ -d "$1" ]]; then
        xdotool key --clearmodifiers alt+Home
        sleep 1
      fi
      xdotool key --clearmodifiers Return
    fi
    sleep 2
  done
  if xdotool search --onlyvisible --name '.*' | grep -qx "$dialog"; then
    capture "$2-error"
    xwininfo -id "$dialog"
    return 1
  fi
}
games="$HOME"
fixture="$HOME/fixture.zip"
python3 -m zipfile -c "$fixture" .github/linux-smoke.sh
sha256sum "$fixture" > "$XDG_CONFIG_HOME/fixture.sha256"
# Use the library button on a solid background. The project banner varies
# with the current artwork. Reuse the validated library image at 175% scale.
tesseract smoke/ocr.png stdout --psm 11 tsv > smoke/library.tsv
read -r x y < <(awk -F '\t' '$12 ~ /Download$/ {x=int(($7+$9/2)/1.75); y=int(($8+$10/2)/1.75); next}
  x && tolower($12)=="source" {print x,y; exit} $1==5 {x=0}' smoke/library.tsv)
echo "Clicking Download source at $x $y"
xdotool mousemove "$x" "$y" sleep .3 click 1
choose_path "$games" folder
sleep 2
jq '{install_root}' "$profile/config.json"
jq -e --arg dir "$games" '.install_root == $dir' "$profile/config.json"
for attempt in {1..90}; do
  [[ -f "$games/segarally2/.nico-linux-source" ]] && break
  sleep 1
done
sleep 2
capture prompt
test -s "$games/segarally2/hub.toml"
grep -Eiq 'own file|path is saved|your own|choose the file|come back later' smoke/prompt.txt
xdotool windowactivate --sync "$window" key Return
choose_path "$fixture" zip
sleep 2
capture selected
jq -e --arg path "$fixture" '.projects.segarally2.input == $path' "$profile/config.json"
sha256sum -c "$XDG_CONFIG_HOME/fixture.sha256"
test ! -e "$games/segarally2/SegaRally2.exe"
