# Decision index

One line per Decision. Read the index, then only the Decisions you need.
Generated and checked by `cargo xtask decisions` (spec 0003 step 4): don't edit it by hand;
run the task and copy the index it prints.

| Decision | Title | Status |
|---|---|---|
| [0002-1](0002-1-engine-deferred.md) | Engine choice deferred; glyph frontend first | accepted |
| [0002-2](0002-2-kit-as-reference.md) | The AI-First Development Kit is a reference, not vendored | accepted |
| [0002-3](0002-3-merge-policy.md) | Agents open PRs; the owner merges | accepted |
| [0002-4](0002-4-issues-for-work.md) | Upcoming work and open questions are GitHub issues | superseded |
| [0002-5](0002-5-decisions-as-files.md) | Decisions are append-only files linked to issues | accepted |
| [0002-6](0002-6-issue-numbering.md) | Decisions and specs take their issue's number | accepted |
| [0002-7](0002-7-specs-synced-to-issues.md) | Specs are files; their steps are synced to issues | accepted |
| [0002-8](0002-8-changelog-generated.md) | The changelog is generated from Conventional Commits | accepted |
| [0002-9](0002-9-gate1-in-ci.md) | Gate 1 metrics are computed in CI and posted on the PR | accepted |
| [0002-10](0002-10-gate2-review-and-showcase.md) | Gate 2 is the owner's review, made with the per-PR showcase | accepted |
| [0002-11](0002-11-glyph-showcase.md) | Before an engine, the showcase is glyph replays | accepted |
| [0002-12](0002-12-thresholds.md) | Kit thresholds are enforced on the sim crates only | superseded |
| [0002-13](0002-13-port-from-breach.md) | Breach's agent tooling is ported at bootstrap | accepted |
| [0002-14](0002-14-core-tech-in-design-round-1.md) | Core tech is decided in design round 1 | accepted |
| [0002-15](0002-15-devlog.md) | A devlog skill plus a scheduled draft | superseded |
| [0002-16](0002-16-ai-review-both.md) | AI review runs both in session and in CI | accepted |
| [0002-17](0002-17-architecture-pattern-required.md) | Every step and PR names its architectural pattern | accepted |
| [0002-18](0002-18-related-repos.md) | Related repositories are read-only references | accepted |
| [0002-19](0002-19-workflow.md) | The workflow: triage, slices, cascade and auto mode | accepted |
| [0002-20](0002-20-data-only-bot-prs.md) | Data-only bot PRs may merge themselves | accepted |
| [0004-1](0004-1-storage-behind-facade.md) | World storage is hecs behind the abhelm-storage facade | accepted |
| [0004-2](0004-2-gather-then-apply.md) | Simultaneous resolution: parallel gather, ordered apply | accepted |
| [0004-3](0004-3-tick-one-millisecond.md) | A tick is 1 ms; content durations are authored in seconds | accepted |
| [0004-4](0004-4-quantities-f64-newtypes.md) | Physical quantities are f64 newtypes; time is integer ticks | accepted |
| [0004-5](0004-5-sim-entry-contract.md) | The sim entry contract: seed in state, advance in place | accepted |
| [0004-6](0004-6-keyed-random-draws.md) | Random numbers are keyed draws, not stateful streams | accepted |
| [0004-7](0004-7-content-json-schema-templates-traits.md) | Content is strict JSON with a generated schema, templates and traits | superseded |
| [0004-8](0004-8-event-log-and-snapshots.md) | A typed event log and versioned JSON snapshots | accepted |
| [0009-1](0009-1-project-glossary.md) | A shared project glossary governs names | accepted |
| [0009-2](0009-2-units-in-types.md) | Physical quantities are types, not suffixed floats | accepted |
| [0009-3](0009-3-lint-policy.md) | Lint policy: unsafe forbidden, clippy pedantic, no panics in the sim | accepted |
| [0009-4](0009-4-extra-checks.md) | Docs, hygiene, property tests and mutation testing | accepted |
| [0009-5](0009-5-local-checks.md) | Local checks: pre-commit and an agent Stop hook | accepted |
| [0026-1](0026-1-launcher-composition-root.md) | A launcher crate is the composition root; only a frontend's binary names it | accepted |
| [0039-1](0039-1-hexagonal-port.md) | The api is the port; perception is its adapter | accepted |
| [0044-1](0044-1-spawning-with-expanded-traits.md) | Trait types live in a shared crate; a spawn caches the expanded set and logs it | accepted |
| [0057-1](0057-1-review-followups-at-merge.md) | One merge-time job raises nits and doubts as follow-up issues | accepted |
| [0057-2](0057-2-open-findings-and-the-reply-table.md) | Which findings are open at merge, recorded by a reply table | superseded |
| [0071-1](0071-1-pr-filing.md) | Every PR is filed: labels and a milestone, inherited from its issues | accepted |
| [0075-1](0075-1-binary-store.md) | Built binaries are reused from a release store, keyed by every build input | accepted |
| [0075-2](0075-2-showcase-by-spec-milestone.md) | Showcases are grouped by spec milestone and filtered by area and type | accepted |
| [0076-1](0076-1-spec-milestones-close-and-open-a-playtest.md) | A spec's milestone closes with its last issue and opens its playtest | superseded |
| [0076-2](0076-2-releases-apart-from-spec-milestones.md) | Releases are cut by version, never by a spec's milestone | superseded |
| [0078-1](0078-1-content-composes-by-reference.md) | Content composes by reference, with no template inheritance | accepted |
| [0078-2](0078-2-traits-on-any-holder.md) | Traits are listed on any holder, expanded at spawn, and queried both ways | accepted |
| [0078-3](0078-3-body-plans-copied-forms-derived.md) | A body plan is a starting graph; forms are derived, not stored | accepted |
| [0088-1](0088-1-entries-identified-by-uuid.md) | Content entries are identified by a minted UUID and named by a namespaced key | accepted |
| [0088-2](0088-2-packages-and-overrides.md) | Packages declare dependencies; overrides replace whole entries of a dependency | accepted |
| [0088-3](0088-3-display-names-in-locale-files.md) | Display names live in locale files keyed by namespaced key | accepted |
| [0093-1](0093-1-thresholds-include-storage.md) | Kit thresholds are enforced on the sim crates, storage included | accepted |
| [0105-1](0105-1-schema-describes-valid-shape.md) | The content schema describes the valid authored shape, held to the loader by an agreement test | superseded |
| [0105-2](0105-2-schema-names-from-glossary.md) | Schema definitions are named by glossary terms, not Rust type names | accepted |
| [0105-3](0105-3-schemas-at-root-mapped-by-editor.md) | Schemas live in `schema/` at the root, one per file kind, mapped to files by editor settings | accepted |
| [0105-4](0105-4-schema-drops-null-per-field.md) | The schema drops `null` per field, and durations are read without `serde(default)` | accepted |
| [0106-1](0106-1-checked-sim-arithmetic.md) | Sim arithmetic is checked: unchecked operators are denied | accepted |
| [0137-1](0137-1-h1-thin-slices.md) | H1 is built as thin vertical slices, starting with "Know your enemy, seen" | accepted |
| [0137-2](0137-2-recognition-by-best-overlap.md) | Recognition matches what is perceived against held subjects, by best overlap | accepted |
| [0137-3](0137-3-percepts-in-the-perceived-view.md) | The perceived view holds percepts named by percept ids, never entity ids | accepted |
| [0137-4](0137-4-detail-map-tile-grid.md) | A detail map is a tile grid behind a space module; sight is a range | accepted |
| [0137-5](0137-5-seeded-knowledge-and-trusts.md) | The scenario seeds the character's knowledge; the slice shows four trusts | accepted |
| [0192-1](0192-1-devlog-entry-a-short-record.md) | A devlog entry is a short record of design thinking, lessons and visible progress | accepted |
| [0192-2](0192-2-devlog-drafted-in-an-interview.md) | An entry is drafted in an interview with the owner | accepted |
| [0192-3](0192-3-nightly-devlog-nudge.md) | A nightly nudge when material progress has landed, not a nightly draft | accepted |
| [0221-1](0221-1-stateless-cascade-coordinator.md) | A stateless cascade coordinator, run by a fired task | superseded |
| [0221-2](0221-2-cascade-paces-on-usage-limit.md) | A cascade paces itself on the usage limit instead of a cap | accepted |
| [0221-3](0221-3-free-stacking-merged-bottom-up.md) | Free stacking, updated by merge and merged bottom-up | accepted |
| [0222-1](0222-1-bare-fixed-closes-a-finding.md) | A bare `Fixed` reply closes a review finding | accepted |
| [0266-1](0266-1-agents-close-confirmed-nits.md) | Agents close owner-confirmed nit follow-ups; the owner closes every other issue | accepted |
| [0275-1](0275-1-behaviours-declared-and-checked.md) | A spec declares the behaviours it adds; the capture checks and names them | accepted |
| [0275-2](0275-2-what-a-showcase-captures.md) | The showcase captures scenarios that show behaviours, with named stills | accepted |
| [0275-3](0275-3-truth-sidecar.md) | Truth is captured beside the showcase, never in a frontend | accepted |
| [0275-4](0275-4-milestone-captures.md) | Milestone captures show by default; the rest fold away | accepted |
| [0275-5](0275-5-perceived-element-marks.md) | Seen-but-not-known elements show; `?` means seen but not understood | accepted |
| [0278-1](0278-1-slice-review.md) | A finished slice is reviewed with the owner, then its findings are triaged | accepted |
| [0297-1](0297-1-carried-facts-keep-how-held.md) | A fact keeps how it is held; the identification is shown apart | accepted |
| [0297-2](0297-2-percept-description-is-data.md) | A percept carries a description as data; a frontend only phrases it | accepted |
| [0313-1](0313-1-coordinator-is-the-starting-session.md) | The cascade coordinator is the session that started it, woken by step messages | superseded |
| [0313-2](0313-2-cascade-plan-and-deviation.md) | A cascade is planned at the start; a report without deviation takes the fast path | accepted |
| [0341-1](0341-1-belief-side-play-crate.md) | The play loop lives in a belief-side crate, driven step by step | accepted |
| [0341-2](0341-2-a-step-is-a-timed-move.md) | A step is a timed move in eight directions, never refused | accepted |
| [0341-3](0341-3-every-perceived-thing-is-a-target.md) | Everything perceived on a tile is a target, cycled as a stack | accepted |
| [0341-4](0341-4-ground-perceived-by-its-traits.md) | A ground is perceived by its visible traits and recognised like a creature | accepted |
| [0341-5](0341-5-slay-stub-and-death.md) | A slay stub kills what is in reach; death is a state, seen as lying still | accepted |
| [0342-1](0342-1-space-3d-view-2d.md) | The sim's space is headed for 3D; the view is a 2D projection of belief | accepted |
| [0342-2](0342-2-a-view-draws-only-belief.md) | A view draws only what the perceived view carries | accepted |
| [0342-3](0342-3-tier-as-form-distinctness-as-clarity.md) | Tier shows as form, distinctness as clarity; a percept carries a spread | superseded |
| [0342-4](0342-4-frontend-look-as-data.md) | A frontend's look is data: a theme | accepted |
| [0342-5](0342-5-the-h1-look.md) | The H1 look: soft tiles, figures as glyphs, nothing faded | accepted |
| [0342-6](0342-6-distance-limits-detail.md) | Distinctness limits what is made out, not how clearly it is drawn | accepted |
| [0342-7](0342-7-made-out-by-scale.md) | What is made out is set by scale class against the sense's resolution | accepted |
| [0342-8](0342-8-classification-ladder-and-form-chain.md) | Classifications form a ladder by their requirements; a percept carries a form chain | accepted |
| [0344-1](0344-1-playable-package.md) | A playable package is built from the binary store for Windows and Linux | accepted |
| [0344-2](0344-2-where-playable-builds-are-published.md) | PR builds go beside the showcase; each slice gets a lasting build | accepted |
| [0344-3](0344-3-sim-runs-in-the-client.md) | The sim runs in the player's client, never on a game server | accepted |
| [0344-4](0344-4-semantic-versions.md) | Builds carry a semantic version; a release tags it and carries its builds | accepted |
| [0364-1](0364-1-one-recognition-shape-for-everything-inspectable.md) | One recognition shape (`Recognised`) for every inspectable thing: percepts, grounds and later things | accepted |
| [0410-1](0410-1-github-reports-step-merges.md) | GitHub reports a step's merge; the step declares its deviation when its PR is ready | accepted |
| [0410-2](0410-2-github-wakes-the-coordinator.md) | GitHub wakes the coordinator, by the carrier a spike picks | accepted |
