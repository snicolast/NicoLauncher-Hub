# The collection, the roadmap and "About the game"

`registry.json` lists the projects. Besides what each one needs to be
installed, it says what the launcher shows about it: the machine it first ran
on, where it is on the roadmap, and what the game is. Every key below is
optional; launchers older than 0.4.0 skip them.

## Machines

The top-level `hardware` list is the machines games first ran on. Home has a
tile for each, in this order, which opens a window with the machine's facts
(`years`, `cpu`, `graphics`, `blurb`) and its games. The tile shows the
machine's name, how many games it has and a monogram in outline: `short` if
it has one (up to 3 characters), otherwise made from the name ("Sega Model 3"
is M3, "PC" is PC, other names give their initials). The sidebar groups the
games the same way. A machine with no games yet has a grey tile, on Home
only (from 0.4.31; older launchers leave it out). With no machines named at all, Home lists the games.

```json
"hardware": [
  {
    "id": "model3",
    "name": "Sega Model 3",
    "short": "M3",
    "years": "1996–1999",
    "cpu": "PowerPC 603e",
    "graphics": "Real3D Pro-1000",
    "blurb": "One line about it."
  }
]
```

A project names its machine with `"hardware": "model3"`. One whose id is not
in the list still gets a tile of its own, named by the id.

## The roadmap

Each project and each `coming_soon` entry has a `stage`:

| Stage | For | Roadmap column |
| --- | --- | --- |
| `radar` | `coming_soon` | On the radar: being looked at, nothing started. Shown on the Roadmap only |
| `research` | `coming_soon` (the default) | Research |
| `recompiling` | `coming_soon` | In development |
| `preview` | `projects` | Preview |
| `playable` | `projects` (the default) | Not on the Roadmap: it is in the Library |
| `polished` | `projects` | Not on the Roadmap: it is in the Library |

A `coming_soon` entry can also have:

- `note`: one line on where it stands ("Boots to the menu").
- `progress`: 0 to 100, as a bar on its card.
- `updated`: the date it last moved ("2026-12-02").

Players can follow a game still to come. When its `stage` changes, the
launcher tells them once.

A project with `"nico_engine": true` runs on Nico Engine; About Nico counts
them. From 0.4.5 it also gets an orange Nico Engine plate on its page, a band
under its picture, a chip and an orange edge on its Library card, a mark in
the sidebar and its name under the engine's tags on Home. `engine` (optional,
with `nico_engine`) says how far onto the engine it is:

```json
"nico_engine": true,
"engine": { "parts": ["renderer"], "first": true }
```

- `parts`: the parts of the engine it already uses. The launcher names
  `renderer`; any other is shown as written. Left out: all of the engine.
- `first`: the first game on the engine. Its band reads "First on Nico
  Engine" instead of "On Nico Engine".

Launchers older than 0.4.5 skip `engine`.

## Space on disk

`size_mb` is about how many MB a game's folder takes once it is installed and
built: its source, the user's own file and everything the build makes. Measure
it on a fresh install, after a full build: the game's page says it under
Details, as "Size on disk".

```json
"size_mb": 2400
```

Before a game is installed, its page tells this with the build kit's size (once
for every game, from `kit.json`, while the kit is not there yet) and the space
free on the drive it will go on, and Install asks first when that is not
enough. Left out, the page tells only the kit and the free space. Launchers
older than 0.4.13 skip it.

## About the game

`about` says what the original game is. A game page without it shows the
project's `description`.

```json
"about": {
  "original": "Sega Rally 2",
  "released": "1998 · Arcade",
  "genre": "Rally racing",
  "hook": "One or two sentences under the logo.",
  "story": ["The first paragraph, shown larger.", "More paragraphs."],
  "plays": [{ "title": "Four stages", "text": "One line on it." }],
  "adds": [{ "title": "True widescreen", "text": "What the recomp adds." }],
  "facts": [{ "label": "Controls", "value": "Wheel, pad, keyboard" }],
  "pc_edition": ["Steering wheel support"],
  "store": { "name": "GOG", "url": "https://www.gog.com/en/game/..." }
}
```

- `plays`: how it plays, as cards. Launchers from 0.4.2 no longer show them.
- `adds`: what the recomp adds to the original. Their titles are the "Rebuilt
  for today" list of the Preservation tab (launchers before 0.4.2 also show
  them as cards).
- `facts`: more lines for "At a glance".
- `pc_edition`: for a game from an arcade, what its PC Edition adds of its own
  in the "Experience" box, after the lines every game has (true widescreen;
  DLAA, DLSS and ray tracing) and before "And more…". The box shows on every
  game whose `hardware` is not `pc`.
- `store`: for a PC game, the shop that sells the original: "Get the game"
  with a button to its page (only `https://` is opened). Arcade games have
  none.

The year on Home comes from `released` (or a year among the `tags`), the kind
of game from `genre`.

## Seasonal decorations

`season` (launcher 0.4.21 or newer) dresses the launcher for a while:

```json
"season": {
  "theme": "christmas",
  "from": "2026-12-01",
  "until": "2027-01-06",
  "feature": {
    "project": "virtuacop2",
    "title": "Christmas Rush",
    "text": "New in Nico VC2: hit Santa's sleigh for gifts and beat the clock.",
    "tag": "XMAS"
  }
}
```

- `theme`: `christmas` is the only one so far: a string of lights under the
  title bar that changes pattern every few seconds, a Santa hat on the logo,
  falling snow, snow on the collection's tiles, and a greeting over the news.
- `from` and `until`: the first and last day, YYYY-MM-DD, in each user's own
  time. Outside them nothing shows, so the entry can stay until it is
  replaced next year.
- `feature` (optional): a game brought forward on Home, in place of the
  Nico Engine row, with its Play button; `tag` (optional) goes next to the
  game in the sidebar. It shows only while the game is listed and not hidden.
- Settings has an on/off switch while the season lasts. Turning it off is
  kept for that season only (`theme` and `from`): the next one shows again.
- The snow stops while a game is open, and with the other animations when the
  window is behind another one.
- A season this launcher can't use (another theme, days that are not dates
  or not in order) is skipped; the rest of the list loads as usual. Older
  launchers skip `season` altogether.
