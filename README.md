# Omega Strikers · Club Manager

For a new development session, use the [project handoff and restart prompt](START-HERE.md).

A single-player coaching roguelite for Windows. Draft three strikers, build their personal decks and coach each point from the sideline. The first team to three goals wins a match. See the [build guide](docs/BUILDS.md) for opening picks and move combinations.

The preview includes 21 draftable strikers, 63 build paths and four courts. All 21 use the supplied portrait and animation files. The full arena lineup is still in development.

Open the [illustrated playbook](docs/PLAYBOOK.html) to search 274 plays offline. Pending illustrations use the existing icons. Select a move to see its model sheet, color reference and acting direction. Keep the docs folder beside assets.

## Play a season

Start **os_client.exe** with the **assets** folder beside it. Choose **Start Career** (or **New Season** if a save exists), pick a division and contract, then choose **Draft Squad**. A new draft replaces an active run only after you confirm.

1. Select a role on the left, a portrait below the lineup and a signature on the right. Repeat for goalie, midfielder and forward. Selecting a teammate swaps roles. Each starter adds two copies of a signature move and selects a preferred path. You can mix paths later.
2. Take up to five club turns each week. Pick an activity, choose who participates and resolve the event. An incomplete story can return in later weeks. Spend credits on coach cards, relics, upgrades and basic card cuts.
3. Check the bracket for previous scores, venues and the upcoming opponent. Match Day lets you set individual focus orders. Kicking off early forfeits unused club turns.
4. During the huddle, choose a coach tactic and a target if required. Press **Space** to start the point. Your strikers draw and play cards automatically. Break both enemy goal locks, then put the Core through the gate. Watch for live coach cards coming off cooldown.
5. After each match, pick rewards or skip. The first card favors the selected path while it has an eligible move. Higher-tier signatures open at levels 2 and 3. Check the footer before drafting to see which basic a move will replace or whether the copy will go into reserve. In **Decks**, select another path to change future offers. Click a signature to bench it and use **View Reserve** to bring it back. Upgrades travel with each copy. A plus sign marks an upgraded copy. Its displayed stamina cost already includes the two-point discount. Active decks hold 5–14 cards and at most four copies of a move.
6. Five wins in eight weeks qualify you for three knockout rounds with three club turns each. Six or more wins earn a 40 CR bonus. A title unlocks the next division, up to five. Each step adds four points to each opposing stat.

Double Shift unlocks when you complete your first season. Film Room unlocks when you win your first title. Career records persist across runs. Each season starts with a new squad draft, economy and schedule.

## Court guide

| Court | Read the floor |
| --- | --- |
| Ahten | Standard surface. Use the wings for bank shots. |
| Breakwater | Two teal pools curve the moving Core inward. A shot through the middle of a pool stays straight. |
| Summit | The icy wings preserve Core speed. Expect quicker returns from the rails. |
| Afterdark | The center stripe accelerates a moving Core. Be ready for fast counterattacks. |

## Shortcuts

| Key | Action |
| --- | --- |
| Space or K | Kick off from a huddle |
| 1–3 | Pick a coach tactic |
| Z or Backspace | Undo a queued tactic before kickoff |
| Esc or right-click | Cancel targeting |
| Tab | Show match statistics |
| 4–7 | Coach emotes |
| F10 | Return to the title screen, saving an active season |
| F6 | Cycle courts during an exhibition huddle |
| F1 | Toggle Move Lab |

## Saves and builds

Continue restores the last checkpoint, including a live match or pending reward. During play the game checkpoints at phase changes, during decisions and at ten-second intervals. If saving fails, the game stays open and shows the affected folder. Resolve the write error and press **F10** to retry. The save is in `%LOCALAPPDATA%\OmegaClubManager\career-v1.json` with a previous checkpoint in `career-v1.bak`. Exhibition and Move Lab use separate session state. Move Lab edits to game data apply to the installation.

Run `./package.ps1 -Preview` in PowerShell for a local test build under `dist`. A final `./package.ps1` requires the two reviews described in [the director protocol](docs/DIRECTOR.md).

Developers can run `cargo run --release -p os_client --bin os_client` from the workspace. Set `OS_SAVE_DIR` to isolate a playtest. Set `OS_WINDOW_SIZE=1280x720` for a smaller window. For verification, run `cargo test --locked -p os_client --bin os_client` and `cargo test --locked -p os_core --lib --test match_tests --test kit_play --test tour`. To check cast counts for each build and mirrored results on every court, run `cargo test --locked -p os_core --test path_coverage -- --nocapture`.

The 21-striker roster plays on Ahten and three original courts named Breakwater, Summit and Afterdark. The preview does not include the remaining Omega Strikers venues.
