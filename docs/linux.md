# NicoLauncher for Linux (beta)

The launcher runs natively on x86_64 Linux. It builds the Windows games locally and runs them with Proton through [umu-launcher](https://github.com/Open-Wine-Components/umu-launcher). You can do the whole setup on Linux.

## First run

1. Use a GPU and driver with Vulkan 1.3 support. Allow several GB of free space, an internet connection and a writable games folder on a drive that allows executables. On Steam Deck, start in Desktop Mode.
2. Install umu-launcher for your distribution. Check that `umu-run` is on your PATH or in `~/.local/bin`.
3. Download [NicoLauncher-Linux-x86_64.AppImage](https://github.com/snicolast/NicoLauncher-Hub/releases/latest/download/NicoLauncher-Linux-x86_64.AppImage) to a writable folder. Allow it to run as a program in its file properties, or run `chmod +x NicoLauncher-Linux-x86_64.AppImage` there. Double-click the file.
4. Choose a game and press **Download source**. Select a games folder when prompted. Keep it separate from any Windows library and from your GOG installation.
5. Choose your own file below, then press **Build**. The first build downloads about 209 MiB of shared tools plus game dependencies. No ROMs or game data are included.
6. Press **Play**. The first launch can take several minutes while umu downloads Proton and the Steam runtime. Each game gets its own Proton prefix.

In Steam's Game Mode (SteamOS, Bazzite) the launcher opens full screen, at the resolution set for it in Steam's properties.

| Game | Your file |
| --- | --- |
| Nico SR2 | `srally2.zip` |
| Nico TLW | `lostwsga.zip` |
| Nico SWT | `swtrilgy.zip` (Rev. A) |
| Nico VC2 | `vcop2.zip` |
| Nico SB | The original `SpeedBusters.exe` next to `DataBin` in an installed [GOG copy](https://www.gog.com/en/game/speed_busters). The setup program won't work. Keep that installation available when playing. |

## Updates

Coming from a Linux alpha? Close NicoLauncher and replace the AppImage manually once. Keep your games folder and settings. The beta reuses the existing profile under `$XDG_CONFIG_HOME/NicoLauncher-linux-preview` (normally `~/.config/NicoLauncher-linux-preview`), tools and Proton prefixes.

Starting with the beta, **Updates** offers signed AppImage updates alongside game updates. Close the game first. Keep your ZIP or GOG installation available for rebuilds. If it moved, select the new path in the game's settings. If a build was interrupted after updating the source, press **Update** again to finish it.

The Linux desktop shortcut opens the game's folder. Removing games through the launcher is still disabled. The separate [native Linux build of SWT](https://github.com/snicolast/StarWarsTrilogyNative/blob/main/docs/LINUX.md) remains available.

## Feedback

Please [report issues](https://github.com/snicolast/NicoLauncher-Hub/issues) with the launcher version, distro or SteamOS version, GPU, driver and input device. Tell us which step failed and include the relevant error lines. For Proton issues check `.nico-proton/last-run.log` in the game's folder. Remove personal details and keep ROMs, executables and game files private.
