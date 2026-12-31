<p align="center">
  <img src="docs/img/banner.png" alt="Nico Launcher: a game preservation project" width="820">
</p>

<h3 align="center">Classic 3D games, kept alive.</h3>

<p align="center">
  Arcade and PC 3D classics: the original code, recompiled into native programs<br>
  and rebuilt for today's screens and controllers.<br>
  You bring your own copy; the launcher builds the game on your PC.
</p>

<p align="center">
  <a href="https://github.com/snicolast/NicoLauncher-Hub/releases/latest"><b>⬇️ Download for Windows</b></a> · <a href="docs/linux.md"><b>Linux beta</b></a>
</p>

<p align="center">
  <img src="docs/img/home.jpg" alt="Nico Launcher's Home: the latest video, Nico Engine, the collection by machine and the latest news, with your games on the left and updates at the top" width="900">
</p>

## The mission

Classic 3D games are disappearing with the machines they ran on. Arcade boards wear out and are hard to find, and old PC games stop working on new versions of Windows. Nico keeps them playable on today's PCs, as native programs, without emulation.

- **Preserve the original.** Each game's own code, recompiled to run directly on PC, so it plays the way it did. For the arcade games, Arcade Original keeps them exactly as they ran in the arcade.
- **Rebuild it for today.** PC Edition adds true widescreen, high resolutions, DLAA, DLSS and ray tracing, and support for wheels, light guns and flight sticks.
- **Never ship the game.** 0 bytes of game data come with Nico. You bring your own copy, and the launcher builds the game on your PC.
- **One engine for all of them, next.** Today each recomp runs on a core of its own. **Nico Engine**, still in development, will bring them under one engine, game by game, so every improvement reaches every game at once: a level editor, mods, shared upgrades and, someday, new games in the same spirit. No dates promised.

## How to play

On Linux or Steam Deck, follow the [Linux beta guide](docs/linux.md) for the AppImage, local builds and Proton.

### Windows

1. **Download** `NicoLauncher-setup.exe` from the [latest release](https://github.com/snicolast/NicoLauncher-Hub/releases/latest) and run it.
   Windows says *"Windows protected your PC"*? Click **More info**, then **Run anyway**.
   Browser says *"Virus detected"*? False alarm: the launcher is open source but not code-signed. Use the installer, not the portable zip.
2. The first time, **accept the license** and **choose a folder** for your games.
3. **Pick a game** and press **Install**.
4. **Choose your own copy** when it asks: the ROM file for an arcade game, the game's exe for a PC game.
5. **Wait** a few minutes while it builds the game on your PC.
6. Press **Play**.

Updates are one click: when a game or the launcher has a new version, **Updates** shows up at the top of the window. Read what is new and update, one at a time or all at once.

Pin the games you play to the sidebar with the pin beside a game's gear, and drag them into your own order.

## The collection

Grouped by the machine each game first ran on.

| Game | Original | Stage |
| --- | --- | --- |
| **Sega Model 3** | | |
| [Nico SWT](https://github.com/snicolast/StarWarsTrilogyNative) | Star Wars Trilogy Arcade (1998) | Polished |
| [Nico TLW](https://github.com/snicolast/LostWorldNative) | The Lost World: Jurassic Park (1997) | Polished |
| [Nico SR2](https://github.com/snicolast/SegaRally2Native) | Sega Rally 2 (1998) | Polished |
| Nico LAM | L.A. Machineguns (1998) | In development, not out yet |
| **Sega Model 2** | | |
| [Nico VC2](https://github.com/snicolast/nicovc2) | Virtua Cop 2 (1995) | Polished |
| **PC** | | |
| [Nico SB](https://github.com/snicolast/nicosb) | Speed Busters: American Highways (1998) | Polished |

Every game is an unofficial recomp. Follow the ones still to come on the launcher's **Roadmap**.

<table>
  <tr>
    <td width="50%"><img src="docs/img/game.jpg" alt="A game's page: About the game, screenshots, What's new and Preservation"></td>
    <td width="50%"><img src="docs/img/roadmap.jpg" alt="The Roadmap: the games to come and their stage"></td>
  </tr>
  <tr>
    <td align="center">Each game's page: what it was, its screenshots, its news and its preservation record</td>
    <td align="center">The Roadmap: what is on the way, and how far along it is</td>
  </tr>
</table>

## You need

- Windows 10 or 11 (64-bit) or [x86_64 Linux with umu-launcher](docs/linux.md), internet and several GB free.
- **Your own copy of each game**: the ROM file for the arcade games, and the GOG edition for Nico SB. Not included, and we can't tell you where to get a ROM.

The launcher downloads its own build tools, including Python.

## Good to know

- **0 bytes of game data shipped.** Each game is built on your PC from its source code and your own copy. Built games can't be shared.
- **Free, forever.** There is an optional **Buy me a coffee** button in the sidebar; it gets you nothing extra.
- **Unofficial fan projects**, not affiliated with the owners of the original games, with no obligation of support.

## For rights holders and partners

**Bring your 3D classics back, officially.**

The same pipeline that runs these fan recomps can produce official, native and modern PC versions of classic 3D games from their original code, with the original publisher in charge. If you own a catalogue worth preserving, we would love to talk: write from **Feedback** in the launcher, which only snicolast reads, or reach [snicolast on GitHub](https://github.com/snicolast).

Nico has no official partners yet. Everything here is an unofficial fan project, not affiliated with or endorsed by any game company, and any request from a rights holder is honoured.

<details>
<summary><b>Something went wrong?</b></summary>

- Most of the time, pressing **Install** again is enough (after an internet cut, for example).
- Still failing? Press **Show log**, then **Copy log**, and open an issue in that game's repository with the log pasted in.
- Problems with the launcher itself go to [Issues](https://github.com/snicolast/NicoLauncher-Hub/issues) here.
- To remove a game, open it and press **Uninstall**. Only the game's folder is deleted.
- Want everything in one folder? Use `NicoLauncher-portable.zip` instead: see [docs/portable.md](docs/portable.md).
  Windows Defender may flag the zip by mistake. To keep it: Windows Security > Protection history > the detection > Actions > **Allow on device**. Don't turn Defender off.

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
| `kit.json` | The build tools the launcher downloads, each pinned by SHA-256 |
| `docs/manifest.md` | The `hub.toml` format a project uses to say how it is built |
| `docs/portable.md` | Portable mode: where the launcher keeps its files, relative paths |
| `docs/local-registry.md` | Trying a project on one PC before it is in `registry.json` |

To build it you need [Rust](https://rustup.rs) and Node.js, on Windows:

```
cargo test -p hub-core
npx @tauri-apps/cli@2 build --no-bundle
```

The exe is `target\release\nicolauncher.exe`. `npx @tauri-apps/cli@2 dev` runs it while you work on it. Releases are described in [docs/releasing.md](docs/releasing.md).

</details>

## License

MIT with additional terms: see [LICENSE](LICENSE). In short: keep the credit to snicolast, do not sell it, and do not change it to share built games or ROM data.
