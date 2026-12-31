# Portable mode

A launcher with a `portable.txt` (or a `config.json`) next to its exe runs
portable: it keeps all its own files in that folder and writes nothing to
AppData.

| What | Installed | Portable |
| --- | --- | --- |
| Settings | `%APPDATA%\NicoLauncher\config.json` | `config.json` |
| Last news read (shown at start) | `%APPDATA%\NicoLauncher\cache.json` | `cache.json` |
| Build kit | `NicoLauncher-kit\` in the games folder | `kit\` |
| Window data (WebView2) | `%LOCALAPPDATA%\io.github.snicolast.nicolauncher` | `webview\` |
| Updates | `NicoLauncher-setup.exe` | `NicoLauncher-portable.zip` |

Each release publishes `NicoLauncher-portable.zip`: the same exe and a
[`portable.txt`](portable.txt). Both kinds can live on the same PC: each has
its own settings, kit and data.

Windows Defender may flag the zip by mistake. To keep it: Windows Security >
Protection history > the detection > Actions > **Allow on device**. Don't turn
Defender off.

## Relative paths

In `config.json`, `install_root` and each project's `dir` and `input` can be
relative. They start from the folder of `config.json`, in both modes:

```json
{
  "install_root": ".\\Games",
  "projects": {
    "segarally2": { "input": ".\\ROMs\\game.zip" }
  }
}
```

A portable launcher saves the folders and files picked inside its own folder
this way, so they keep working when the folder is moved or the drive gets
another letter. Anything outside it is saved as a full path.

## Updates

The updater reads the same `latest.json`. A portable launcher asks for its
`windows-x86_64-portable` entry: the zip, signed with the same key as the
installer. It downloads it, checks the signature, takes `NicoLauncher.exe` out
of it and swaps it for the running exe, which Windows allows to be renamed:
the old one becomes `NicoLauncher.exe.old` and is deleted on the next start.

## What it needs

- WebView2, which Windows 10 and 11 already have. The installer would install
  it when missing; the portable zip cannot. Without it the launcher says so and
  offers Microsoft's Evergreen Bootstrapper, which installs it.
- A folder the user can write to, without `[` `]` or `;` in its path (the
  build tools cannot work from one).
- No Start menu entry or uninstaller: deleting the folder removes it.

## Uninstalling

The installed launcher's uninstaller removes everything the launcher made:
the build kit, the settings and pictures in `%APPDATA%\NicoLauncher`, the
window data, and the installers its self-updates left in `%TEMP%`. The games,
their saves and the user's own files stay. A newer setup that removes the old
copy before installing itself ("Uninstall before installing") keeps the
settings and the kit.

Up to version 0.4.13 the installed launcher kept the build kit in
`%LOCALAPPDATA%\NicoLauncher\kit`. A newer one moves it next to the games when
it starts (or deletes it, if the games are on another drive, and downloads it
again for the next build).

## Older portable copies

Up to version 0.3.11 a portable launcher still kept its window data in
`%LOCALAPPDATA%\io.github.snicolast.nicolauncher`. From the next version it
uses its own `webview\` folder. That old folder can be deleted, unless an
installed launcher on the same PC is using it.
