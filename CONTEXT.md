# Context

The current truth about this project. Under 100 lines. Edit in place, never append a log.

- **Goal:** a cute study timer that keeps someone focused whatever they try.
- **Users:** one student on Windows 10 or 11.
- **Out of scope:** accounts, syncing, other systems, starting with Windows, a second process that guards the first.
- **Run / test / check:** `bun run check` and `rustfmt --check src-tauri/src/main.rs` anywhere. Everything else runs in
  `.github/workflows/ci.yml`; its artifact `seen` holds screenshots of the real app. A tag `v*` makes a release.

## Where things are

| Path | What |
| --- | --- |
| `src-tauri/src/session.rs` | Rounds and breaks, without a clock of their own |
| `src-tauri/src/rules.rs` | Whether a window is fine, minimised or covered |
| `src-tauri/src/store.rs` | `loaf.json`, and what settings may be |
| `src-tauri/src/watch.rs` | Four times a second: the time, the windows, the cover, the counting |
| `src-tauri/src/desk.rs` | Every call to Windows |
| `src-tauri/src/main.rs` | Windows, commands, events |
| `ui/api.ts` | The contract between both halves |
| `ui/sill.ts`, `ui/home.ts`, `ui/cover.ts` | The widget, the room, the cover |
| `ui/scene.ts`, `ui/cat.ts`, `ui/tree.ts`, `ui/pixels.ts` | The drawing, all of it code |
| `tests/app.ts` | Uses the built app like a person: Notepad, Edge, killing it, giving up |

## State

- **Works:** everything in the README, checked in CI on Windows Server 2025.
- **Not tried:** more than one screen, scaling other than 100%, apps that run as administrator.
- **Next:** what comes back from using it.

## Decisions

| Date | Decision | Why |
| --- | --- | --- |
| 2026-12-28 | Blocked apps are minimised, not closed | Nobody loses work |
| 2026-12-28 | A blocked site in front is covered, not minimised | A minimised browser could not be opened again to leave the tab |
| 2026-12-28 | The only way out is holding a button for 30 seconds | Long enough to think, short enough for an emergency |
| 2026-12-28 | The time asleep does not count | Closing the lid is not studying |
| 2026-12-28 | Tauri with plain TypeScript | One small file, as Windows already has the web view |

## Terms and traps

- **Stray:** a blocked window that turns up during focus. What was open before focus began is not one.
- The web view of an elevated app ignores `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`. CI sets the policy instead.
- The fonts are inlined in the CSS, so the CSP allows `data:` for them.
- A hidden window still reports `document.visibilityState` as visible. Ask Tauri.
