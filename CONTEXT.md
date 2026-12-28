# Context

The current truth about this project. Under 100 lines. Edit in place, never append a log.

- **Goal:** a cute study timer that keeps someone focused whatever they try, and is fun to come back to.
- **Users:** one student on Windows 10 or 11.
- **Out of scope:** accounts, syncing, other systems, starting with Windows, a second process that guards the first.
- **Run / test / check:** `cargo test`, `cargo clippy --all-targets` and
  `cargo clippy --all-targets --target x86_64-pc-windows-msvc` anywhere. The app is built and used in
  `.github/workflows/ci.yml`; its artifact `seen` holds screenshots of it. A tag `v*` makes a release.

## Where things are

| Path | What |
| --- | --- |
| `src/session.rs` | Rounds and breaks, without a clock of their own |
| `src/rules.rs` | Whether a window is fine, minimised or covered |
| `src/store.rs` | `loaf.json`, and what settings may be |
| `src/loaf.rs` | The state the watcher and the windows share |
| `src/game.rs` | Coins, and what they buy |
| `src/watch.rs` | Four times a second: the time, the windows, the cover, the counting |
| `src/desk.rs` | Every call to Windows; `desk_stub.rs` stands in elsewhere |
| `src/ui/` | The widget, the room, the drawers beside it, the cover |
| `src/art.rs`, `src/theme.rs` | Sprites from `assets/`; colours, fonts and buttons |
| `tests/app.rs` | Uses the built app like a person: Notepad, Edge, killing it, waiting out a session |

## State

- **Works:** the screens, seen on Linux. Blocking, covering and resuming are checked by CI on Windows.
- **Not tried:** more than one screen, scaling other than 100%, apps that run as administrator, the hold to give up
  and clicking through the room on a real Windows.
- **Next:** what comes back from using it.

## Decisions

| Date | Decision | Why |
| --- | --- | --- |
| 2026-12-28 | Blocked apps are minimised, not closed | Nobody loses work |
| 2026-12-28 | A blocked site in front is covered, not minimised | A minimised browser could not be opened again to leave the tab |
| 2026-12-28 | The only way out is holding a button for 30 seconds | Long enough to think, short enough for an emergency |
| 2026-12-28 | The time asleep does not count | Closing the lid is not studying |
| 2026-12-28 | Rust only, windows drawn by egui with wgpu | No web view or script; wgpu works without OpenGL |
| 2026-12-28 | All art comes from downloaded packs; none is drawn here | Asked for |
| 2026-12-28 | The art is committed to this public repository | The owner says they have permission |
| 2026-12-28 | A coin per minute of a finished round, none for a round given up | A reason to finish |

## Terms and traps

- **Stray:** a blocked window that turns up during focus. What was open before focus began is not one.
- The cover must never take the focus: the browser under it would no longer be in front and would be minimised.
- The watcher asks for Loaf's own windows only without the lock, because that waits for the window thread.
