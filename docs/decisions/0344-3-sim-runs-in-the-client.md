# Decision 0344-3: The sim runs in the player's client, never on a game server

- **Status:** accepted
- **Date:** 2026-12-11
- **Issue:** #344
- **Authorised by:** owner (@SSidey), design round on #344; merging this PR authorises it
- **Supersedes:** none

## Decision
A playable build runs the sim inside the player's own process: a native binary, or WASM
in the browser for a web build. There is no game server. A web build waits for the #342
round (presentation and engine), which picks the view it would ship (#355).

## Rationale
The owner asked about a web build and assumed the sim would need a server because of
its weight. It doesn't. The sim is pure-Rust crates (hecs, serde, rayon) plus about 60 KB
of content, and these compile to WASM. A server would add hosting, cost and uptime for a
single-player game, and the site is static (GitHub Pages). Truth/belief is unaffected:
the frontend still sees only `abhelm-api`, whichever process holds the sim. Recording
this now stops #342 from assuming a server.

## Alternatives

| Option | Reason rejected |
|---|---|
| Sim on a server, thin browser client | Hosting, cost and uptime for one player; the static site can't host it |
| A web build of the glyph view now | Ties more work to the glyph frontend before #342 settles the look, the regret the owner named |

## Consequences
- A web build adds a WASM target to the playable package (Decision 0344-1). Content
  loading then needs a source other than `std::fs` (embedded or fetched).
- `rayon` runs on one thread on `wasm32-unknown-unknown`; determinism already requires
  results that don't depend on thread count.
