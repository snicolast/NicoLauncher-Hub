# The collection, the roadmap and "About the game"

`registry.json` lists the projects. Besides what each one needs to be
installed, it says what the launcher shows about it: the machine it first ran
on, where it is on the roadmap, and what the game is. Every key below is
optional; launchers older than 0.4.0 skip them.

## Machines

The top-level `hardware` list is the machines games first ran on. Home has a
tile for each, in this order, which opens a window with the machine's facts
(`years`, `cpu`, `graphics`, `blurb`) and its games. The sidebar groups the
games the same way. With no machines named at all, Home lists the games.

```json
"hardware": [
  {
    "id": "model3",
    "name": "Sega Model 3",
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
| `recompiling` | `coming_soon` | Recompiling |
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
them.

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
  "facts": [{ "label": "Controls", "value": "Wheel, pad, keyboard" }]
}
```

- `plays`: how it plays, as cards (four read best).
- `adds`: what the recomp adds to the original (three or six read best). Their
  titles are also the "Rebuilt for today" list of the Preservation tab.
- `facts`: more lines for "At a glance".

The year on Home comes from `released` (or a year among the `tags`), the kind
of game from `genre`.
