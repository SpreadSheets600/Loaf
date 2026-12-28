# Loaf

A cozy study timer for Windows with a pixel cat. Start a session and the lamps go out, the cat curls up in its bed,
and the apps and sites you picked stay shut until the break. Finished rounds earn coins for its room.

![A cat sits over a YouTube tab that Loaf has covered](docs/covered.png)

**[Download Loaf.exe](https://github.com/SpreadSheets600/Loaf/releases/latest)**. It is one file and needs no
installing. It is not signed, so Windows asks the first time: choose **More info**, then **Run anyway**.

## What it does

- **Times rounds of focus and breaks.** 50 and 10 minutes to begin with, both yours to change.
- **Sits on top of everything.** Drag the widget where you like. Double-click it, or press the paw, to open the room.
- **Sends blocked apps away.** They are minimised the moment they open, every time, so nothing unsaved is lost.
- **Covers blocked sites.** The page disappears behind the cat. The tabs stay in reach, so you can go back to work.
- **Holds you to it.** A session cannot be paused, quit or edited. The one way out is a button you hold for 30 seconds.
- **Keeps count.** Focus per day and subject, the apps in front, and how often you strayed.
- **Pays you in coins.** A coin for every minute of a finished round. Buy beds, windows, cat towers, plants and more.
- **Keeps you company.** A ginger Mochi to begin with; a white one and a black one can be bought. Click the cat and
  it hops into its box.

![The room with some furniture bought, before a session](docs/room.png)

## What it cannot do

- Ending Loaf in Task Manager stops it. Open it again within three hours and the session goes on where it was.
- Sites are recognised by the title of the tab, in browsers Loaf knows. A video that already plays can still be heard.
- An app that runs as administrator refuses to be minimised by Loaf, so Loaf covers it.

Everything Loaf knows is in `%APPDATA%\io.github.spreadsheets600.loaf\loaf.json`. Loaf itself never goes online.

## Building

With Rust and the Windows build tools:

```sh
cargo build --release
```

The result is `target/release/Loaf.exe`. `tests/app.rs` uses the real app, and only runs in CI because it closes Edge
and Notepad. On Linux the windows and the tests run too, but nothing is watched or blocked.

The code is GPL-3.0-or-later. The art and fonts are not: see [assets](assets/README.md).
