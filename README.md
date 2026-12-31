<p align="center">
  <img src="docs/img/banner.png" alt="Nico Launcher: a game preservation project" width="820">
</p>

<h3 align="center">Classic 3D games, kept alive.</h3>

<p align="center">
  Arcade and PC classics, recompiled into native programs. No emulation.<br>
  You bring your own copy; the launcher builds the game on your PC.
</p>

<p align="center">
  <a href="https://github.com/snicolast/NicoLauncher-Hub/releases/latest/download/NicoLauncher-setup.exe"><img src="docs/img/get-windows.png" alt="Download for Windows: installer" width="256"></a>
  <a href="https://github.com/snicolast/NicoLauncher-Hub/releases/latest/download/NicoLauncher-portable.zip"><img src="docs/img/get-windows-portable.png" alt="Download for Windows: portable zip" width="256"></a>
  <a href="https://github.com/snicolast/NicoLauncher-Hub/releases/latest/download/NicoLauncher-Linux-x86_64.AppImage"><img src="docs/img/get-linux.png" alt="Download for Linux and Steam Deck: AppImage, beta" width="256"></a>
</p>

<p align="center">
  <img src="docs/img/library.jpg" alt="Nico Launcher's Library, with the covers of its six games" width="900">
</p>

- **Better than you remember:** true widescreen, high resolutions, DLSS, ray tracing, and support for wheels, light guns and flight sticks.
- **Or exactly as it was:** Arcade Original keeps the arcade games as they ran in the cabinet.
- **Next, Nico Engine:** one engine for every game, so each improvement reaches them all. Nico TLW already uses its renderer.

<details>
<summary><b>Games:</b> Nico SWT, TLW, SR2, VC2, SB and more to come</summary>

| Game | Original | Machine |
| --- | --- | --- |
| [Nico SWT](https://github.com/snicolast/StarWarsTrilogyNative) | Star Wars Trilogy Arcade (1998) | Sega Model 3 |
| [Nico TLW](https://github.com/snicolast/LostWorldNative) | The Lost World: Jurassic Park (1997) | Sega Model 3 |
| [Nico SR2](https://github.com/snicolast/SegaRally2Native) | Sega Rally 2 (1998) | Sega Model 3 |
| [Nico VC2](https://github.com/snicolast/nicovc2) | Virtua Cop 2 (1995) | Sega Model 2 |
| [Nico SB](https://github.com/snicolast/nicosb) | Speed Busters: American Highways (1998) | PC |
| Nico LAM, *in development* | L.A. Machineguns (1998) | Sega Model 3 |

</details>

## How to play

You need **your own copy of each game**: the ROM file for the arcade games, the GOG edition for Nico SB. They are not included, and we can't tell you where to get a ROM.

**Windows 10 or 11**

1. Run [NicoLauncher-setup.exe](https://github.com/snicolast/NicoLauncher-Hub/releases/latest/download/NicoLauncher-setup.exe). If Windows stops it, click **More info**, then **Run anyway**.
2. Pick a game, press **Install** and choose your copy.
3. Wait a few minutes while it builds, then press **Play**.

**Linux and Steam Deck (beta)**

1. Install [umu-launcher](https://github.com/Open-Wine-Components/umu-launcher), which runs the games with Proton.
2. Download the [AppImage](https://github.com/snicolast/NicoLauncher-Hub/releases/latest/download/NicoLauncher-Linux-x86_64.AppImage), allow it to run as a program and open it.
3. Pick a game, press **Download source**, choose your copy and press **Build**. Then press **Play**.

On Steam Deck, do this in Desktop Mode. Requirements and details: [Linux guide](docs/linux.md).

Updates are one click, for the games and for the launcher.

<table>
  <tr>
    <td width="50%"><img src="docs/img/home.jpg" alt="Home: the latest video, the news and the collection by machine"></td>
    <td width="50%"><img src="docs/img/game.jpg" alt="A game's page: Play, Update, screenshots and the story of the original"></td>
  </tr>
</table>

## Good to know

- **0 bytes of game data.** Each game is built on your PC from its source code and your own copy. Built games can't be shared.
- **Free, forever.** Buying me a coffee is optional and gets you nothing extra.
- **Unofficial fan projects**, not affiliated with or endorsed by the owners of the original games, with no obligation of support.
- **Do you own a classic?** The same work can bring it back officially, with you in charge. Write from **Feedback** in the launcher or to [snicolast](https://github.com/snicolast). Any request from a rights holder is honoured.

<details>
<summary><b>Something went wrong?</b></summary>

- Press **Install** (or **Build** on Linux) again. That is often enough, for example after an internet cut.
- Still failing? Press **Show log**, then **Copy log**, and paste it into an issue in that game's repository.
- Problems with the launcher itself, or with Linux, go to [Issues](https://github.com/snicolast/NicoLauncher-Hub/issues) here.
- The browser says *"Virus detected"*? It is a false alarm: the launcher is open source but not code-signed. It happens more with the portable zip, so try the installer, or [keep the zip](docs/portable.md).

</details>

<details>
<summary><b>For developers</b></summary>

A Rust engine and a [Tauri 2](https://tauri.app) app with a plain HTML, CSS and JavaScript interface.

| Path | What |
| --- | --- |
| `crates/hub-core` | The engine, no interface: registry, source download, build kit, build steps, updates, news, settings |
| `src-tauri` | The app: the commands the interface calls, window, icons |
| `ui` | The interface. No build step |
| `registry.json` | The projects the launcher offers, their machines and stages, and the games to come. Read from `main`, so adding one needs no release. Format: `docs/registry.md` |
| `news.txt` | The launcher's own news |
| `announcements.json` | Notes from the author, shown in a window. Format: `docs/announcements.md` |
| `art/` | Logos, icons and pictures the registry and the announcements point to |
| `kit.json`, `kit-linux.json` | The build tools the launcher downloads, each pinned by SHA-256 |
| `docs/linux.md` | The Linux beta: setup, updates and feedback |
| `docs/manifest.md` | The `hub.toml` format a project uses to say how it is built |
| `docs/portable.md` | Portable mode: where the launcher keeps its files, relative paths |
| `docs/local-registry.md` | Trying a project on one PC before it is in `registry.json` |

To build it on Windows you need [Rust](https://rustup.rs) and Node.js:

```
cargo test -p hub-core
npx @tauri-apps/cli@2 build --no-bundle
```

The exe is `target\release\nicolauncher.exe`. `npx @tauri-apps/cli@2 dev` runs it while you work on it. On Linux, the packages and commands are in [the release workflow](.github/workflows/release.yml). Releases are described in [docs/releasing.md](docs/releasing.md).

</details>

## License

MIT with additional terms: see [LICENSE](LICENSE). In short: keep the credit to snicolast, do not sell it, and do not change it to share built games or ROM data.
